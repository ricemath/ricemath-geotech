"""Write wasm/js/generated.mjs and wasm/js/index.d.ts from capi/include/ricemath_geotech.h.

Usage: gen_wasm_js.py [--check]   (--check fails when a committed file differs)
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_geotech.h"
OUT_JS = ROOT / "wasm" / "js" / "generated.mjs"
OUT_DTS = ROOT / "wasm" / "js" / "index.d.ts"
OUT_FN = ROOT / "wasm" / "js" / "functions.mjs"
SIZES = {"double": (8, "f64"), "int32_t": (4, "i32"), "uint32_t": (4, "u32")}
SKIP = ("settings_", "info_count")


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def parse_structs(text):
    structs = {}
    for m in re.finditer(r"typedef struct \{(.*?)\} (rm_geotech_\w+);", text, re.DOTALL):
        off, align, fields = 0, 1, []
        for line in m.group(1).split(";"):
            line = line.strip()
            if not line:
                continue
            fm = re.fullmatch(r"(\w+) (\w+)(?:\[(\d+)\])?", line)
            if fm is None:
                raise SystemExit(f"gen_wasm_js: bad struct field {line}")
            ctype, name, count = fm.groups()
            if count:
                size, al, kind, length = int(count), 1, "chars", int(count)
            else:
                (size, kind), length = SIZES[ctype], 0
                al = size
            off = (off + al - 1) // al * al
            fields.append({"name": name, "kind": kind, "off": off, "len": length})
            off += size
            align = max(align, al)
        structs[m.group(2)[len("rm_geotech_"):]] = {
            "size": (off + align - 1) // align * align, "fields": fields}
    return structs


def split_params(s):
    out = []
    for p in s.split(","):
        m = re.fullmatch(r"(.+?)\s*(\w+)", p.strip())
        if m is None:
            raise SystemExit(f"gen_wasm_js: bad parameter {p}")
        out.append((m.group(1).strip(), m.group(2)))
    return out


def _kind_special(base, name):
    if name in ("detail", "settings"):
        return {"detail": "oX", "settings": "S"}[name]
    return {"rm_geotech_measured": "m", "rm_geotech_measured*": "oM",
            "rm_geotech_uncertain*": "oU"}.get(base) or ("oB" if name == "bad_index" else None)


def _kind_named(name, fname, prev_text):
    if fname.endswith("_propagate"):
        found = {"values": "P", "std_devs": "P", "correlation": "PC", "gradient": "oG"}.get(name)
        if found:
            return found
    if name in ("set_key_len", "key_len") or (name.endswith("_len") and name != "len" and prev_text):
        return "TL"
    return None


def _kind_typed(ctype, base, name, fname, kinds):
    const = "const" in ctype
    is_rm_ptr = base.startswith("rm_geotech_") and base.endswith("*")
    if base == "char*" and const:
        return "T"
    if is_rm_ptr:
        return ("A:" if const else "o:") + base[len("rm_geotech_"):-1]
    if base == "const double*" or (base == "double*" and const):
        return "D"
    if base == "double*":
        return "oD" if fname.endswith("_batch") else "od"
    if base == "size_t" and name in ("len", "n") and any(x.startswith(("D", "A:")) for x in kinds):
        return "L"
    return {"size_t": "i", "int32_t": "i", "uint32_t": "i", "double": "d"}.get(base)


def classify(params, fname):
    """Give a kind for each C parameter. See wasm/js/index.mjs for the meaning."""
    kinds, prev_text = [], False
    for ctype, name in params:
        base = ctype.replace("const ", "").strip()
        k = (_kind_special(base, name) or _kind_named(name, fname, prev_text)
             or _kind_typed(ctype, base, name, fname, kinds))
        if k is None:
            raise SystemExit(f"gen_wasm_js: cannot classify {ctype} {name} of {fname}")
        prev_text = k == "T"
        kinds.append(k)
    for i in range(len(kinds) - 1):
        if kinds[i].startswith("o:") and params[i + 1][1] == "n":
            kinds[i] = "oA" + kinds[i][1:]
    return kinds


def read_funcs(text):
    funcs, docs = {}, {}
    for m in re.finditer(r"(?:/\* (.*?) \*/\n)?int32_t (rm_geotech_\w+)\((.*?)\);", text):
        doc, cname, args = m.groups()
        base = cname[len("rm_geotech_"):]
        if base.startswith(SKIP):
            continue
        funcs[base] = split_params(args)
        docs[base] = doc or ""
    return funcs, docs


def group_names(funcs):
    groups = {}
    for base in funcs:
        for suffix, form in (("_with", "with"), ("_u", "u"), ("_propagate", "propagate"), ("_batch", "batch")):
            if base.endswith(suffix):
                groups.setdefault((base[: -len(suffix)], form), base)
                break
        else:
            groups[(base, "plain")] = base
    names = {}
    for (stem, form), base in sorted(groups.items()):
        js = camel(stem) + {"propagate": "Propagate", "batch": "Batch"}.get(form, "")
        names.setdefault(js, {"stem": stem, "doc": ""})[form] = base
    return names


def build_table(funcs, docs, names):
    table = {}
    for js, entry in names.items():
        item = {"stem": entry["stem"], "forms": {}}
        for form in ("plain", "with", "u", "propagate", "batch"):
            if form in entry:
                params = funcs[entry[form]]
                kinds = classify(params, entry[form])
                item["forms"][form] = {"c": "rm_geotech_" + entry[form],
                                       "params": [[n, k] for (_, n), k in zip(params, kinds)]}
        sib = entry.get("plain") or entry.get("with") or entry.get("batch") or entry.get("propagate") or entry.get("u")
        item["doc"] = docs.get(sib, "")
        if "propagate" in entry:
            u_name = [n for n in names if names[n]["stem"] == entry["stem"] and "u" in names[n]]
            item["n"] = sum(1 for t, _ in funcs[names[u_name[0]]["u"]] if t == "rm_geotech_measured") if u_name else 0
        table[js] = item
    return table


def dump(o):
    return json.dumps(o, sort_keys=True, separators=(",", ":"))


def main():
    text = HEADER.read_text()
    structs = parse_structs(text)
    errors = {int(v): n[len("RM_GEOTECH_ERR_"):] for n, v in re.findall(r"#define (RM_GEOTECH_ERR_\w+) (\d+)", text)}
    funcs, docs = read_funcs(text)
    table = build_table(funcs, docs, group_names(funcs))
    lines = [f" {dump(k)}: {dump(v)}" for k, v in sorted(table.items())]
    js_text = ("// Generated by tools/gen_wasm_js.py from capi/include/ricemath_geotech.h. Do not edit.\n"
               f"export const STRUCTS = {dump(structs)};\n"
               f"export const ERRORS = {dump(errors)};\n"
               "export const FUNCTIONS = {\n" + ",\n".join(lines) + "\n};\n")
    dts = make_dts(structs, table)
    fn_text = ("// Generated by tools/gen_wasm_js.py from capi/include/ricemath_geotech.h. Do not edit.\n"
               'import { make } from "./core.mjs";\n'
               + "".join(f'export const {k} = make("{k}");\n' for k in sorted(table)))
    outputs = ((OUT_JS, js_text), (OUT_DTS, dts), (OUT_FN, fn_text))
    if "--check" in sys.argv:
        bad = [p.name for p, t in outputs if not p.exists() or p.read_text() != t]
        if bad:
            sys.exit("gen_wasm_js: committed file differs: " + ", ".join(bad))
        return
    for p, t in outputs:
        p.write_text(t)




STATIC_DTS = '''// Generated by tools/gen_wasm_js.py from capi/include/ricemath_geotech.h. Do not edit.

/** A measured number: a value and a standard deviation. */
export interface Measured { value: number; stdDev: number }
/** A warning of an uncertain result. */
export interface Warning { kind: "NearLimit" | "OutsideCalibration"; input: string }
/** An uncertain result. */
export interface Uncertain { value: number; stdDev: number; warning: Warning | null }
/** The result of a `...Propagate` call: the uncertain result and the gradient of each input. */
export interface Propagated extends Uncertain { gradient: number[] }

/** The source of the WebAssembly file: bytes, a compiled module or a response. */
export type WasmSource = BufferSource | WebAssembly.Module | Response | Promise<Response>;
/** Load the bundled module, or bytes, a compiled module or a response supplied by the caller. */
export function load(source?: WasmSource): Promise<void>;
/** Backwards-compatible name for load. */
export const init: typeof load;
/** The version of the package. */
export const version: string;

/** The names of the error kinds. */
export type ErrorKind = %(kinds)s;

/** An error of a call: the kind, the name of the invalid argument and the reason. */
export class GeotechError extends Error {
  readonly kind: ErrorKind;
  readonly code: number;
  readonly argument: string;
  readonly reason: string;
  /** Only for config errors (else 0). */
  readonly line: number;
  readonly start: number;
  readonly end: number;
  /** The index of the first invalid element of a batch call, else null. */
  readonly badIndex: number | null;
}

/** The constants of the argument `shape`. */
export const Shape: { readonly Continuous: 0; readonly Square: 1; readonly Circular: 2 };

/** The description and default exactness of one setting. */
export interface SettingInfo {
  key: string;
  unit: string;
  citation: string;
  locator: string;
  text: string;
  exact: boolean;
}

/** The settings of the library: a block of WebAssembly memory. Call `free()` when done. */
export class Settings {
  /** The default settings. */
  constructor();
  /** Number of entries in the settings description. */
  static infoCount(): number;
  /** Description of one entry; an invalid index throws. */
  static info(index: number): SettingInfo;
  static fromYaml(text: string): Settings;
  static fromEnvText(text: string): Settings;
  /** The value and the standard deviation of a key. */
  get(key: string): Measured;
  /** Set a key; the standard deviation is 0 when not given. Returns this. */
  set(key: string, value: number, stdDev?: number): this;
  /** Set an exact fraction; numerator magnitude and positive denominator are at most 2^53. */
  setFraction(key: string, numerator: bigint, denominator: bigint): this;
  /** Select a named calibration set for a key. Returns this. */
  setNamed(key: string, setKey: string): this;
  /** Apply the text of a .yml file; returns the count of applied keys. */
  applyYaml(text: string): number;
  /** Apply the text of a .env file; returns the count of applied keys. */
  applyEnvText(text: string): number;
  /** All settings as config text. */
  yaml(): string;
  /** The 64-bit fingerprint of the config text. */
  fingerprint(): bigint;
  /** Check that all settings are in range. */
  validate(): void;
  /** Give the memory back. Also done after a call of `free` on a garbage-collected object. */
  free(): void;
}
'''


KIND_NAMES = (
    "NULL_POINTER INTERNAL OUT_OF_RANGE NOT_FINITE BAD_STD_DEV BAD_CORRELATION UNAVAILABLE BAD_UTF8 MISALIGNED "
    "BUFFER_TOO_SMALL BAD_INDEX LENGTH CFG_UNKNOWN_KEY CFG_UNKNOWN_SET CFG_BAD_NUMBER CFG_OUT_OF_RANGE "
    "CFG_NEGATIVE_STD_DEV CFG_BAD_SYNTAX CFG_TOO_DEEP CFG_DUPLICATE_KEY CFG_DUPLICATE_SECTION CFG_NOT_SUPPORTED")
USER_KINDS = ("d", "i", "m", "T", "D", "A", "P", "PC")


def _is_user(k):
    return k in USER_KINDS or k.startswith("A:")


def _fn_decls(js, item):
    forms = item["forms"]
    form = forms.get("plain") or forms.get("with") or forms.get("u") or forms.get("propagate") or forms["batch"]
    user = [(n, k) for n, k in form["params"] if _is_user(k)]
    outkind = next((k for _, k in form["params"] if k.startswith("o") and k not in ("oX", "oB")), "od")
    only = len(forms) == 1
    if "batch" in forms and only:
        rtype = "Float64Array"
    elif "propagate" in forms and only:
        rtype = "Propagated"
    else:
        rtype = ret_type(outkind)
    takes_settings = any(k == "S" for f in forms.values() for _, k in f["params"])
    doc = item["doc"] or js
    out = [f"/** {doc.replace('*/', '').splitlines()[0]} */"]
    plain_fields = "; ".join(f"{n}{'?' if k == 'PC' else ''}: {arg_type(k)}" for n, k in user)
    so = "; settings?: Settings" if takes_settings else ""
    pos = ", ".join(f"{camel(n)}: {arg_type(k)}" for n, k in user)
    sp = (", " if pos else "") + "settings?: Settings" if takes_settings else ""
    out.append(f"export function {js}(args: {{ {plain_fields}{so} }}): {rtype};")
    out.append(f"export function {js}({pos}{sp}): {rtype};")
    if "u" in forms:
        ufor = forms["u"]["params"]
        uu = [(n, k) for n, k in ufor if k in ("d", "i", "m", "T", "D") or k.startswith("A:")]
        u_set = any(k == "S" for _, k in ufor)
        uso = "; settings?: Settings" if u_set else ""
        usp = ", settings?: Settings" if u_set else ""
        uf = "; ".join(f"{n}: {arg_type(k)}" for n, k in uu)
        upos = ", ".join(f"{camel(n)}: {arg_type(k)}" for n, k in uu)
        out.append(f"export function {js}(args: {{ {uf}{uso} }}): Uncertain;")
        out.append(f"export function {js}({upos}{usp}): Uncertain;")
    return out


def make_dts(structs, table):
    kinds = sorted({n.title().replace("_", "") for n in KIND_NAMES.split()})
    out = [STATIC_DTS % {"kinds": " | ".join(json.dumps(k) for k in kinds) + " | \"Unknown\""}]
    for name, st in sorted(structs.items()):
        if name in ("measured", "uncertain", "budget", "detail"):
            continue
        out.append(f"export interface {pascal(name)} {{")
        for f in st["fields"]:
            out.append(f"  {f['name']}: {'boolean' if is_flag(f['name']) else 'number'};")
        out.append("}")
    for js, item in sorted(table.items()):
        out.extend(_fn_decls(js, item))
    return "\n".join(out) + "\n"



def is_flag(n):
    return n.startswith("has_") or n in ("converged", "low_m_a", "outside_limits")


def pascal(n):
    return "".join(p.title() for p in n.split("_"))


def arg_type(k):
    if k == "m":
        return "number | Measured"
    if k in ("d", "i"):
        return "number"
    if k == "T":
        return "string"
    if k in ("D", "P"):
        return "ArrayLike<number>"
    if k == "PC":
        return "ArrayLike<number> | null"
    if k.startswith("A:"):
        return f"ArrayLike<{pascal(k[2:])}>"
    return "unknown"


def ret_type(k):
    if k == "od":
        return "number"
    if k.startswith("oA:"):
        return pascal(k[3:]) + "[]"
    if k.startswith("o:"):
        return pascal(k[2:])
    return "unknown"


if __name__ == "__main__":
    main()
