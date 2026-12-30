"""Write the Swift wrappers of swift/Sources/RiceMathGeotech/ from capi/include/ricemath_geotech.h.

Usage: gen_swift.py [--check]   (--check fails when a committed file differs)
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_geotech.h"
OUT = ROOT / "swift" / "Sources" / "RiceMathGeotech"
TESTS = ROOT / "swift" / "tests" / "RiceMathGeotechTests"
PAGE = ROOT / "swift" / "README.md"
TSV = ROOT / "swift" / "not-in-this-package.tsv"
FIRST = "// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_geotech.h.\n"
START = "<!-- functions -->"
END = "<!-- /functions -->"
HAND = ("measured", "uncertain", "detail")
RENAME = {"slice": "SlipSlice"}
BOOL_NAMES = ("active", "local_shear")
BOOL_FIELDS = ("converged", "low_m_a", "outside_limits")
SWIFT_WORDS = frozenset(
    [
        "in",
        "is",
        "as",
        "default",
        "case",
        "class",
        "func",
        "let",
        "var",
        "repeat",
        "where",
        "for",
        "if",
        "else",
        "do",
        "try",
        "throw",
        "init",
        "self",
        "internal",
        "public",
        "private",
        "open",
        "static",
    ]
)
FORMS = ("batch", "u", "propagate")
FORM_LABEL = {"u": "uncertain (`U`)", "propagate": "correlation (`Propagate`)"}


def camel(name: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def pascal(name: str) -> str:
    """Return the upper camel case form of a snake case name."""
    return RENAME.get(name) or "".join(p[:1].upper() + p[1:] for p in name.split("_"))


def ident(name: str) -> str:
    """Return a Swift identifier for a C name."""
    word = camel(name)
    return f"`{word}`" if word in SWIFT_WORDS else word


def swift_doc(text: str) -> str:
    """Return a doc comment line for a header comment."""
    clean = " ".join(text.split()) if text else ""
    return f"    /// {clean}" if clean else "    /// One function of the C library."


@dataclass
class Func:
    """One function of the C header."""

    cname: str
    doc: str
    params: list[tuple[str, str]]
    inputs: int = 0

    @property
    def form(self) -> str:
        """Return batch, u, propagate or plain."""
        return next((f for f in FORMS if self.cname.endswith("_" + f)), "plain")

    @property
    def stem(self) -> str:
        """Return the name without the form suffix."""
        return self.cname[: -len(self.form) - 1] if self.form != "plain" else self.cname

    @property
    def swift_name(self) -> str:
        """Return the Swift name."""
        suffix = "" if self.form == "plain" else pascal(self.form)
        return ident(self.stem) + suffix

    @property
    def not_wrapped(self) -> str:
        """Return the reason why the function has no wrapper, or an empty text."""
        if self.cname.startswith("settings_"):
            return "the settings object is not in this package; the calls use the default settings"
        if "_with" in self.cname:
            return "takes a settings object; the call with the default settings is wrapped"
        return ""


@dataclass
class Body:
    """The pieces of one wrapper."""

    params: list[tuple[str, str]] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    cargs: list[str] = field(default_factory=list)
    arrays: list[str] = field(default_factory=list)
    result: str = "Void"
    ret: str = ""
    bad_index: bool = False


def parse_structs(text: str) -> dict[str, list[tuple[str, str, int]]]:
    """Return the structs of the header: name to (type, field, array size)."""
    out = {}
    for m in re.finditer(r"typedef struct \{(.*?)\} rm_geotech_(\w+);", text, re.DOTALL):
        rows = []
        for line in m.group(1).split(";"):
            if line.strip():
                hit = re.fullmatch(r"\s*(\w+) (\w+)(?:\[(\d+)\])?\s*", line)
                if hit is None:
                    message = f"gen_swift: cannot read struct field {line.strip()}"
                    raise SystemExit(message)
                ctype, name, count = hit.groups()
                rows.append((ctype, name, int(count or 0)))
        out[m.group(2)] = rows
    return out


def read_funcs(text: str) -> list[Func]:
    """Return the functions of the header."""
    funcs = []
    pattern = r"(?:/\* (.*?) \*/\n)?(?:int32_t|size_t) rm_geotech_(\w+)\((.*?)\);"
    for m in re.finditer(pattern, text):
        doc, name, args = m.groups()
        params = []
        for raw in args.split(","):
            hit = re.fullmatch(r"(.+?)\s*(\w+)", raw.strip())
            if hit is None:
                message = f"gen_swift: cannot read parameter {raw.strip()}"
                raise SystemExit(message)
            params.append((hit.group(1), hit.group(2)))
        funcs.append(Func(name, doc or "", params))
    by_name = {f.cname: f for f in funcs}
    for f in funcs:
        if f.form == "propagate":
            twin = by_name[f.stem + "_u"]
            f.inputs = sum(1 for t, _ in twin.params if t == "rm_geotech_measured")
    return funcs


def field_type(name: str, ctype: str) -> str:
    """Return the Swift type of a struct field."""
    if ctype == "double":
        return "Double"
    if ctype == "uint32_t":
        return "UInt32"
    return "Bool" if name in BOOL_FIELDS or name.startswith("has_") else "Int32"


def struct_file(structs: dict[str, list[tuple[str, str, int]]]) -> str:
    """Return the text of Results.swift."""
    out = [FIRST + "import CRiceMathGeotech", ""]
    for name, rows in sorted(structs.items()):
        if name in HAND or name == "settings":
            continue
        decl, init, args, back = [], [], [], []
        for ctype, fname, count in rows:
            sw = "String" if count else field_type(fname, ctype)
            decl.append(
                f"    /// The field `{fname}` of the C struct.\n    public var {camel(fname)}: {sw}"
            )
            args.append(f"{camel(fname)}: {sw}")
            from_c = f"Support.text(raw.{fname})" if count else f"raw.{fname}"
            from_c = f"{from_c} != 0" if sw == "Bool" else from_c
            init.append(f"        {camel(fname)} = {from_c}")
            if not count:
                to_c = f"{camel(fname)} ? 1 : 0" if sw == "Bool" else camel(fname)
                back.append(f"{fname}: {to_c}")
        out += [
            f"/// The result `{name}` of the library.",
            f"public struct {pascal(name)}: Sendable, Equatable {{",
        ]
        out += ["\n".join(decl), ""]
        if not any(count for _, _, count in rows):
            sets = "\n".join(f"        self.{camel(r[1])} = {camel(r[1])}" for r in rows)
            out += [
                "    /// Make the value from its fields.",
                f"    public init({', '.join(args)}) {{\n{sets}\n    }}",
                "",
            ]
            out += [
                f"    var cValue: rm_geotech_{name} {{ rm_geotech_{name}({', '.join(back)}) }}",
                "",
            ]
        out += [f"    init(_ raw: rm_geotech_{name}) {{", *init, "    }", "}", ""]
    return "\n".join(out)


def kinds_file(text: str) -> str:
    """Return the text of Kinds.swift."""
    rows = re.findall(r"#define RM_GEOTECH_ERR_(\w+) (\d+)", text)
    cases = [f"    case {ident(n.lower())} = {v}" for n, v in rows]
    return "\n".join(
        [
            FIRST + "/// The kind of an error. The names are the names of the C library.",
            "public enum GeotechErrorKind: Int32, Sendable {",
            *cases,
            "    /// A status that this package does not know.",
            "    case unknown = -1",
            "",
            "    init(status: Int32) {",
            "        self = GeotechErrorKind(rawValue: status) ?? .unknown",
            "    }",
            "}",
            "",
        ]
    )


def build(fn: Func, structs: dict[str, list[tuple[str, str, int]]]) -> Body:
    """Map the C parameters of one function."""
    b = Body()
    skip = False
    items = fn.params
    for i, (ctype, name) in enumerate(items):
        if skip:
            skip = False
            continue
        nxt = items[i + 1][1] if i + 1 < len(items) else ""
        skip = map_param(fn, b, ctype, name, nxt)
    if fn.form == "propagate":
        b.pre.insert(0, f'try Support.expectCount("values", values.count, {fn.inputs})')
        b.pre.insert(1, f'try Support.expectCount("stdDevs", stdDevs.count, {fn.inputs})')
    elif b.arrays:
        b.pre.insert(0, f"let rmLen = {b.arrays[0]}.count")
        if len(b.arrays) > 1:
            counts = ", ".join(f"{a}.count" for a in b.arrays)
            b.pre.insert(1, f'try Support.sameLength("{",".join(b.arrays)}", [{counts}])')
    del structs
    return b


def map_param(fn: Func, b: Body, ctype: str, name: str, nxt: str) -> bool:
    """Map one C parameter into the body; return True when it uses the next parameter."""
    base = ctype.replace("const ", "").strip()
    label = ident(name)
    fixed = {
        "detail": "&rmDetail",
        "settings": "DefaultSettings.shared.pointer",
        "bad_index": "&rmBad",
    }
    if name in fixed:
        b.cargs.append(fixed[name])
        b.bad_index |= name == "bad_index"
        if name == "bad_index":
            b.pre.append("var rmBad = 0")
        return False
    if name in ("out", "gradient") and "*" in ctype and not ctype.startswith("const"):
        return map_out(fn, b, base, nxt, name)
    if base == "char*":
        b.params.append((label, "String"))
        b.pre.append(f"let rm{pascal(name)} = Array({label}.utf8CString)")
        b.cargs += [f"rm{pascal(name)}", f"rm{pascal(name)}.count - 1"]
        return True
    if base == "size_t" and name in ("len", "n"):
        b.cargs.append("rmLen")
        return False
    return map_input(b, base, name, label, const=ctype.startswith("const"))


def map_input(b: Body, base: str, name: str, label: str, *, const: bool) -> bool:
    """Map a value or an array that goes into C."""
    simple = {
        "double": "Double",
        "uint32_t": "UInt32",
        "size_t": "Int",
        "rm_geotech_measured": "Measured",
    }
    if base == "double*" and const and name == "correlation":
        b.params.append((label, "[[Double]]? = nil"))
        b.pre.append("let rmCorrelation = try Support.flatten(correlation, values.count)")
        b.cargs.append("rmCorrelation")
    elif base == "double*" and const:
        b.params.append((label, "[Double]"))
        b.cargs.append(label)
        b.arrays.append(label)
    elif base.startswith("rm_geotech_") and base.endswith("*") and const:
        b.params.append((label, f"[{pascal(base[11:-1])}]"))
        b.pre.append(f"let rm{pascal(name)} = {label}.map(\\.cValue)")
        b.cargs.append(f"rm{pascal(name)}")
        b.arrays.append(label)
    elif base == "int32_t":
        is_bool = name in BOOL_NAMES
        b.params.append((label, "Bool" if is_bool else "Int32"))
        b.cargs.append(f"{label} ? 1 : 0" if is_bool else label)
    elif base in simple:
        b.params.append((label, simple[base]))
        b.cargs.append({"size_t": str(label), "rm_geotech_measured": f"{label}.c"}.get(base, label))
    else:
        message = f"gen_swift: cannot map {base} {name}"
        raise SystemExit(message)
    return False


def map_out(fn: Func, b: Body, base: str, nxt: str, name: str) -> bool:
    """Map an output parameter."""
    if name == "gradient":
        b.pre.append(f"var rmGradient = [Double](repeating: 0, count: {fn.inputs})")
        b.cargs.append("&rmGradient")
        return False
    if base == "double*" and fn.form == "batch":
        b.pre.append("var rmOut = [Double](repeating: 0, count: rmLen)")
        b.result, b.ret = "[Double]", "rmOut"
    elif base == "double*":
        b.pre.append("var rmOut = 0.0")
        b.result, b.ret = "Double", "rmOut"
    elif base == "rm_geotech_uncertain*":
        b.pre.append("var rmOut = rm_geotech_uncertain()")
        b.result, b.ret = "Uncertain", "Uncertain(rmOut)"
    elif nxt == "n":
        st = base[:-1]
        b.pre.append(f"var rmOut = [{st}](repeating: {st}(), count: n)")
        b.params.append(("n", "Int"))
        b.cargs += ["&rmOut", "n"]
        b.result, b.ret = f"[{pascal(st[11:])}]", f"rmOut.map({pascal(st[11:])}.init)"
        return True
    else:
        st = base[:-1]
        b.pre.append(f"var rmOut = {st}()")
        b.result, b.ret = pascal(st[11:]), f"{pascal(st[11:])}(rmOut)"
    b.cargs.append("&rmOut")
    return False


def render(fn: Func, b: Body) -> list[str]:
    """Return the Swift lines of one wrapper."""
    if fn.form == "propagate":
        b.result, b.ret = "Propagated", "Propagated(result: Uncertain(rmOut), gradient: rmGradient)"
    decl = ", ".join(f"{label}: {t}" for label, t in b.params)
    badge = ", badIndex: rmBad" if b.bad_index else ""
    lines = [
        swift_doc(fn.doc),
        f"    public static func {fn.swift_name}({decl}) throws -> {b.result} {{",
    ]
    lines += [f"        {p}" for p in b.pre]
    lines += ["        var rmDetail = rm_geotech_detail()"]
    lines += [f"        let rmStatus = rm_geotech_{fn.cname}({', '.join(b.cargs)})"]
    lines += [
        f"        try Support.check(rmStatus, rmDetail{badge})",
        f"        return {b.ret}",
        "    }",
        "",
    ]
    return lines


def float_form(fn: Func, b: Body) -> list[str]:
    """Return a Float overload for a plain function with only number arguments."""
    ok = {"Double", "Int32", "UInt32", "Bool"}
    if fn.form != "plain" or b.result != "Double" or any(t not in ok for _, t in b.params):
        return []
    decl = ", ".join(f"{n}: {'Float' if t == 'Double' else t}" for n, t in b.params)
    call = ", ".join(f"{n}: Double({n})" if t == "Double" else f"{n}: {n}" for n, t in b.params)
    return [
        f"    /// The `Float` form of `{fn.swift_name}`: it computes in `Double`.",
        f"    public static func {fn.swift_name}({decl}) throws -> Float {{",
        f"        Float(try {fn.swift_name}({call}))",
        "    }",
        "",
    ]


def geotech_file(
    funcs: list[Func], structs: dict[str, list[tuple[str, str, int]]]
) -> tuple[str, list[tuple[Func, Body]]]:
    """Return the text of Geotech.swift and the wrapped functions."""
    out = [
        FIRST + "import CRiceMathGeotech",
        "",
        "/// One static function for each function of the C library.",
        "public enum Geotech {",
        "    /// The shape argument: a continuous (strip) footing.",
        "    public static let shapeContinuous: Int32 = 0",
        "    /// The shape argument: a square footing.",
        "    public static let shapeSquare: Int32 = 1",
        "    /// The shape argument: a circular footing.",
        "    public static let shapeCircular: Int32 = 2",
        "",
    ]
    done = []
    for fn in funcs:
        if fn.not_wrapped:
            continue
        b = build(fn, structs)
        out += render(fn, b) + float_form(fn, b)
        done.append((fn, b))
    return "\n".join(out) + "}\n", done


def units_of(stem: str) -> str:
    """Return the units of a function from its spec file."""
    path = ROOT / "spec" / "functions" / f"{stem}.yaml"
    m = (
        re.search(r'^units: "?(.*?)"?$', path.read_text(encoding="utf-8"), re.MULTILINE)
        if path.is_file()
        else None
    )
    return m.group(1).replace("|", "/") if m else "see docs/pages/functions.md"


def form_names(names: list[str], *, has_float: bool) -> list[str]:
    """Return the words of the Forms column of one line."""
    out = ["`Double`"] if "plain" in names or "batch" in names else []
    if has_float:
        out.append("`Float`")
    out += [FORM_LABEL[f] for f in ("u", "propagate") if f in names]
    return out + (["batch call: arrays in and out"] if "batch" in names else [])


def function_table(done: list[tuple[Func, Body]]) -> str:
    """Return the table of the page: one line for each function and each batch call."""
    forms: dict[str, set[str]] = {}
    for fn, _ in done:
        forms.setdefault(fn.stem if fn.form != "batch" else fn.cname, set()).add(fn.form)
    rows = ["| Function | Inputs | Units | Result | Forms |", "| --- | --- | --- | --- | --- |"]
    for fn, b in done:
        key = fn.stem if fn.form != "batch" else fn.cname
        if fn.form not in ("plain", "batch") and "plain" in forms[key]:
            continue
        if fn.form in ("u", "propagate") and fn.form != min(forms[key] - {"plain"}):
            continue
        names = sorted(forms[key])
        inputs = ", ".join(label.strip("`") for label, _ in b.params) or "none"
        units = units_of(fn.stem)
        row_forms = ", ".join(form_names(names, has_float=bool(float_form(fn, b))))
        rows.append(f"| `{fn.swift_name}` | {inputs} | {units} | `{b.result}` | {row_forms} |")
    return "\n".join(rows)


def replay_file(done: list[tuple[Func, Body]]) -> str:
    """Return the text of the table that the replay test uses."""
    rows = []
    for fn, b in done:
        if fn.form != "plain" or b.result != "Double" or any(t != "Double" for _, t in b.params):
            continue
        n = len(b.params)
        d = ", ".join(f"{label}: v[{i}]" for i, (label, _) in enumerate(b.params))
        f = ", ".join(f"{label}: Float(v[{i}])" for i, (label, _) in enumerate(b.params))
        rows.append(
            f'    "{fn.cname}": ({n}, {{ v in try Geotech.{fn.swift_name}({d}) }}, '
            f"{{ v in Double(try Geotech.{fn.swift_name}({f})) }}),"
        )
    return "\n".join(
        [
            FIRST + "import RiceMathGeotech",
            "",
            "typealias ReplayRow = (count: Int, double: @Sendable ([Double]) throws -> Double,",
            "                       float: @Sendable ([Double]) throws -> Double)",
            "",
            "/// The functions of numbers in and one number out, by C name.",
            "let replayTable: [String: ReplayRow] = [",
            *rows,
            "]",
            "",
        ]
    )


def tsv_file(funcs: list[Func]) -> str:
    """Return the functions that have no wrapper, with the reason."""
    return "".join(f"{fn.cname}\t{fn.not_wrapped}\n" for fn in funcs if fn.not_wrapped)


def render_page(done: list[tuple[Func, Body]]) -> str | None:
    """Return the page with a new function table, or None when there is no page."""
    if not PAGE.exists():
        return None
    text = PAGE.read_text(encoding="utf-8")
    if START not in text or END not in text:
        return text
    a, b = text.index(START) + len(START), text.index(END)
    return text[:a] + "\n" + function_table(done) + "\n" + text[b:]


def main() -> None:
    """Write the files, or check them with --check."""
    text = HEADER.read_text(encoding="utf-8")
    structs = parse_structs(text)
    funcs = read_funcs(text)
    geotech, done = geotech_file(funcs, structs)
    outputs = {
        OUT / "Results.swift": struct_file(structs),
        OUT / "Kinds.swift": kinds_file(text),
        OUT / "Geotech.swift": geotech,
        TESTS / "ReplayTable.swift": replay_file(done),
        TSV: tsv_file(funcs),
    }
    page = render_page(done)
    if page is not None:
        outputs[PAGE] = page
    if "--check" in sys.argv:
        bad = [
            str(p.relative_to(ROOT))
            for p, t in outputs.items()
            if not p.exists() or p.read_text(encoding="utf-8") != t
        ]
        if bad:
            message = "gen_swift: committed file differs: " + ", ".join(bad)
            sys.exit(message)
        return
    OUT.mkdir(parents=True, exist_ok=True)
    TESTS.mkdir(parents=True, exist_ok=True)
    for path, content in outputs.items():
        path.write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
