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
    for m in re.finditer(r"typedef struct \{(.*?)\} (rm_geotech_\w+);", text, re.S):
        off, align, fields = 0, 1, []
        for line in m.group(1).split(";"):
            line = line.strip()
            if not line:
                continue
            fm = re.fullmatch(r"(\w+) (\w+)(?:\[(\d+)\])?", line)
            ctype, name, count = fm.groups()
            if count:
                size, al, kind, length = int(count), 1, "chars", int(count)
            else:
                size, (al, kind), length = SIZES[ctype][0], SIZES[ctype], 0
                size = al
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
        p = p.strip()
        m = re.fullmatch(r"(.+?)\s*(\w+)", p)
        out.append((m.group(1).strip(), m.group(2)))
    return out


def classify(params, fname, n_prop):
    """Give a kind for each C parameter. See wasm/js/index.mjs for the meaning."""
    kinds, prev_ptr = [], False
    for ctype, name in params:
        base = ctype.replace("const ", "").strip()
        if name == "detail":
            k = "oX"
        elif name == "settings":
            k = "S"
        elif base == "rm_geotech_measured":
            k = "m"
        elif base == "rm_geotech_measured*":
            k = "oM"
        elif base == "rm_geotech_uncertain*":
            k = "oU"
        elif name == "bad_index":
            k = "oB"
        elif fname.endswith("_propagate") and name in ("values", "std_devs"):
            k = "P"
        elif fname.endswith("_propagate") and name == "correlation":
            k = "PC"
        elif fname.endswith("_propagate") and name == "gradient":
            k = "oG"
        elif name == "set_key_len" or name == "key_len" or (name.endswith("_len") and name != "len" and prev_ptr == "text"):
            k = "TL"
        elif base == "char*" and "const" in ctype:
            k = "T"
        elif base.startswith("rm_geotech_") and base.endswith("*") and "const" in ctype:
            k = "A:" + base[len("rm_geotech_"):-1]
        elif base == "const double*" or (base == "double*" and "const" in ctype):
            k = "D"
        elif base.startswith("rm_geotech_") and base.endswith("*"):
            k = "o:" + base[len("rm_geotech_"):-1]
        elif base == "double*":
            k = "oD" if fname.endswith("_batch") else "od"
        elif base == "size_t" and name in ("len", "n") and any(x.startswith(("D", "A:")) for x in kinds):
            k = "L"
        elif base == "size_t":
            k = "i"
        elif base in ("int32_t", "uint32_t"):
            k = "i"
        elif base == "double":
            k = "d"
        else:
            raise SystemExit(f"gen_wasm_js: cannot classify {ctype} {name} of {fname}")
        prev_ptr = "text" if k == "T" else False
        kinds.append(k)
    for i in range(len(kinds) - 1):
        if kinds[i].startswith("o:") and params[i + 1][1] == "n":
            kinds[i] = "oA" + kinds[i][1:]
    return kinds


def main():
    text = HEADER.read_text()
    structs = parse_structs(text)
    errors = {int(v): n[len("RM_GEOTECH_ERR_"):] for n, v in re.findall(r"#define (RM_GEOTECH_ERR_\w+) (\d+)", text)}
    funcs = {}
    docs = {}
    for m in re.finditer(r"(?:/\* (.*?) \*/\n)?int32_t (rm_geotech_\w+)\((.*?)\);", text):
        doc, cname, args = m.groups()
        base = cname[len("rm_geotech_"):]
        if base.startswith(SKIP):
            continue
        funcs[base] = split_params(args)
        docs[base] = doc or ""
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
    table = {}
    for js, entry in names.items():
        stem = entry["stem"]
        n_prop = 0
        if "u" in entry:
            n_prop = sum(1 for t, _ in funcs[entry["u"]] if t == "rm_geotech_measured")
        elif "propagate" in entry:
            n_prop = 0
        item = {"stem": stem, "forms": {}}
        for form in ("plain", "with", "u", "propagate", "batch"):
            if form in entry:
                base = entry[form]
                params = funcs[base]
                kinds = classify(params, base, n_prop)
                item["forms"][form] = {"c": "rm_geotech_" + base,
                                       "params": [[n, k] for (_, n), k in zip(params, kinds)]}
        sib = entry.get("plain") or entry.get("with") or entry.get("batch") or entry.get("propagate") or entry.get("u")
        item["doc"] = docs.get(sib, "")
        if "propagate" in entry:
            u_name = [n for n in names if names[n]["stem"] == stem and "u" in names[n]]
            item["n"] = sum(1 for t, _ in funcs[names[u_name[0]]["u"]] if t == "rm_geotech_measured") if u_name else 0
        table[js] = item
    # js file
    dump = lambda o: json.dumps(o, sort_keys=True, separators=(",", ":"))
    lines = [f" {dump(k)}: {dump(v)}" for k, v in sorted(table.items())]
    js_text = ("// Generated by tools/gen_wasm_js.py from capi/include/ricemath_geotech.h. Do not edit.\n"
               f"export const STRUCTS = {dump(structs)};\n"
               f"export const ERRORS = {dump(errors)};\n"
               "export const FUNCTIONS = {\n" + ",\n".join(lines) + "\n};\n")
    OUT_JS_text = js_text
    dts = make_dts(structs, table)
    fn_text = ("// Generated by tools/gen_wasm_js.py from capi/include/ricemath_geotech.h. Do not edit.\n"
               'import { make } from "./core.mjs";\n'
               + "".join(f'export const {k} = make("{k}");\n' for k in sorted(table)))
    if "--check" in sys.argv:
        bad = [p.name for p, t in ((OUT_JS, OUT_JS_text), (OUT_DTS, dts), (OUT_FN, fn_text)) if not p.exists() or p.read_text() != t]
        if bad:
            sys.exit("gen_wasm_js: committed file differs: " + ", ".join(bad))
        return
    OUT_JS.write_text(OUT_JS_text)
    OUT_DTS.write_text(dts)
    OUT_FN.write_text(fn_text)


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
/** Load the file `ricemath_geotech.wasm` of the package. The package reads no file itself. */
export function init(source: WasmSource): Promise<void>;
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

/** The settings of the library: a block of WebAssembly memory. Call `free()` when done. */
export class Settings {
  /** The default settings. */
  constructor();
  static fromYaml(text: string): Settings;
  static fromEnvText(text: string): Settings;
  /** The value and the standard deviation of a key. */
  get(key: string): Measured;
  /** Set a key; the standard deviation is 0 when not given. Returns this. */
  set(key: string, value: number, stdDev?: number): this;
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


def tsname(k):
    return k


def make_dts(structs, table):
    kinds = sorted({n.title().replace("_", "") for n in (
        "NULL_POINTER INTERNAL OUT_OF_RANGE NOT_FINITE BAD_STD_DEV BAD_CORRELATION UNAVAILABLE BAD_UTF8 MISALIGNED "
        "BUFFER_TOO_SMALL BAD_INDEX LENGTH CFG_UNKNOWN_KEY CFG_UNKNOWN_SET CFG_BAD_NUMBER CFG_OUT_OF_RANGE "
        "CFG_NEGATIVE_STD_DEV CFG_BAD_SYNTAX CFG_TOO_DEEP CFG_DUPLICATE_KEY CFG_DUPLICATE_SECTION CFG_NOT_SUPPORTED").split()})
    out = [STATIC_DTS % {"kinds": " | ".join(json.dumps(k) for k in kinds) + " | \"Unknown\""}]
    # struct interfaces (not for measured and uncertain)
    for name, st in sorted(structs.items()):
        if name in ("measured", "uncertain", "budget", "detail"):
            continue
        out.append(f"export interface {pascal(name)} {{")
        for f in st["fields"]:
            out.append(f"  {f['name']}: {'boolean' if is_flag(f['name']) else 'number'};")
        out.append("}")
    for js, item in sorted(table.items()):
        forms = item["forms"]
        form = forms.get("plain") or forms.get("with") or forms.get("u") or forms.get("propagate") or forms["batch"]
        user = [(n, k) for n, k in form["params"] if k in ("d", "i", "m", "T", "D", "A") or k.startswith("A:") or k in ("P", "PC")]
        if "batch" in forms and len(forms) == 1:
            user = [(n, k) for n, k in user]
        outkind = next((k for _, k in form["params"] if k.startswith("o") and k not in ("oX", "oB")), "od")
        is_u = "u" in forms
        if "batch" in forms and len(forms) == 1:
            rtype = "Float64Array"
        elif "propagate" in forms and len(forms) == 1:
            rtype = "Propagated"
        else:
            rtype = ret_type(outkind)
        if "u" in forms:
            ukind = next(k for _, k in forms["u"]["params"] if k.startswith("o") and k not in ("oX", "oB"))
            utype = "Uncertain"
        takes_settings = any(k == "S" for f in forms.values() for _, k in f["params"])
        doc = item["doc"] or js
        out.append(f"/** {doc.replace('*/', '').splitlines()[0] if doc else js} */")
        plain_fields = "; ".join(f"{n}{'?' if k == 'PC' else ''}: {arg_type(k, False)}" for n, k in user if k != "m" or not is_u or True)
        # object form
        so = "; settings?: Settings" if takes_settings else ""
        pos = ", ".join(f"{camel(n)}: {arg_type(k, False)}" for n, k in user)
        sp = (", " if pos else "") + "settings?: Settings" if takes_settings else ""
        out.append(f"export function {js}(args: {{ {plain_fields}{so} }}): {rtype};")
        out.append(f"export function {js}({pos}{sp}): {rtype};")
        if is_u:
            ufor = forms["u"]["params"]
            uu = [(n, k) for n, k in ufor if k in ("d", "i", "m", "T", "D") or k.startswith("A:")]
            u_set = any(k == "S" for _, k in ufor)
            uso = "; settings?: Settings" if u_set else ""
            usp = ", settings?: Settings" if u_set else ""
            uf = "; ".join(f"{n}: {arg_type(k, True)}" for n, k in uu)
            upos = ", ".join(f"{camel(n)}: {arg_type(k, True)}" for n, k in uu)
            out.append(f"export function {js}(args: {{ {uf}{uso} }}): {utype};")
            out.append(f"export function {js}({upos}{usp}): {utype};")
    return "\n".join(out) + "\n"


def is_flag(n):
    return n.startswith("has_") or n in ("converged", "low_m_a", "outside_limits")


def pascal(n):
    return "".join(p.title() for p in n.split("_"))


def arg_type(k, measured):
    if k == "m":
        return "number | Measured"
    if k in ("d", "i"):
        return "number"
    if k == "T":
        return "string"
    if k == "D" or k == "P":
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
