"""Write python/pyrmathgeotech/functions.py from capi/include/ricemath_geotech.h.

Usage: gen_python.py [--check]   (--check fails when the committed file differs)

A function is wrapped when all its inputs are plain numbers (`double`). A function with a
text, an enum, an array or a struct input is written by hand in python/pyrmathgeotech/manual.py.
The facts of the wrappers come from the header, spec/functions/*.yaml, spec/calibrations/shipped.tsv
and the first usable row of tests/data/*.tsv (the example of a docstring).
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_geotech.h"
OUT = ROOT / "python" / "pyrmathgeotech" / "functions.py"
SKIP_SUFFIX = ("_batch", "_u", "_propagate", "_with")


def parse_header(text):
    structs = {}
    for m in re.finditer(r"typedef struct \{(.*?)\} (rm_geotech_\w+);", text, re.DOTALL):
        fields = re.findall(r"\s*(double|int32_t|uint32_t)\s+(\w+);", m.group(1))
        if "[" not in m.group(1):
            structs[m.group(2)] = [(n, t) for t, n in fields]
    funcs = {}
    for m in re.finditer(r"(?:/\* (.*?) \*/\n)?int32_t (rm_geotech_\w+)\((.*?)\);", text):
        params = [p.strip() for p in m.group(3).split(",")]
        funcs[m.group(2)[len("rm_geotech_"):]] = (m.group(1) or "", params)
    return structs, funcs


def pname(p):
    return p.replace("*", " ").split()[-1]


def yaml_fields(name):
    path = ROOT / "spec" / "functions" / f"{name}.yaml"
    out = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r'(\w+): "?(.*?)"?$', line)
            if m:
                out[m.group(1)] = m.group(2)
    return out


def examples():
    found = {}
    for path in sorted((ROOT / "tests" / "data").glob("*.tsv")):
        for row in path.read_text(encoding="utf-8").splitlines():
            cols = row.split("\t")
            if len(cols) < 3 or cols[0] in found:
                continue
            try:
                args = [float(x) for x in cols[1].split(";")]
                value = float(cols[2])
            except ValueError:
                continue
            found[cols[0]] = (args, value)
    return found


def calibrations():
    seen = {}
    lines = (ROOT / "spec" / "calibrations" / "shipped.tsv").read_text(encoding="utf-8").splitlines()
    for row in lines[1:]:
        cols = row.split("\t")
        if len(cols) >= 6 and cols[0] not in seen:
            seen[cols[0]] = cols[5]
    return seen


def build():
    structs, funcs = parse_header(HEADER.read_text(encoding="utf-8"))
    ex = examples()
    bases, skipped = [], []
    for sym, (_, params) in funcs.items():
        if sym.startswith("settings_") or sym.endswith(SKIP_SUFFIX):
            continue
        ins = params[:-2]
        if not all(p.startswith("double ") for p in ins) or not params[-2].endswith("* out"):
            skipped.append(sym)
            continue
        bases.append(sym)
    forms, shapes, body = {}, {}, []
    for base in bases:
        doc, params = funcs[base]
        names = [pname(p) for p in params[:-2]]
        out_t = params[-2][:-len("* out")].strip()
        if out_t != "double":
            shapes[out_t] = structs[out_t]
        u = funcs.get(base + "_u") or funcs.get(base + "_with_u")
        u_with = base + "_with_u" if base + "_with_u" in funcs else (base + "_u" if u and u[1][0] == "const void* settings" else None)
        prop = funcs.get(base + "_propagate")
        n_prop = 0
        if prop:
            mm = re.search(r"(\d+) inputs", prop[0])
            n_prop = int(mm.group(1)) if mm else 0
        forms[base] = {
            "args": names, "out": out_t,
            "with": base + "_with" if base + "_with" in funcs else None,
            "u": base + "_u" if base + "_u" in funcs else None,
            "u_with": u_with if u_with != base + "_u" or (u and u[1][0] == "const void* settings") else None,
            "propagate": base + "_propagate" if prop and n_prop == len(names) else None,
            "propagate_settings": bool(prop and prop[1][0] == "const void* settings"),
        }
        y = yaml_fields(base)
        has_u = forms[base]["u"] is not None
        sig = ", ".join(f"{n}: float{' | Uncertain' if has_u else ''}" for n in names)
        ret = ("float" if out_t == "double" else _cls(out_t)) if not has_u else \
            ("float | Uncertain" if out_t == "double" else f"{_cls(out_t)} | Uncertain")
        extra = ", correlation: Sequence[Sequence[float]] | None = None" if forms[base]["propagate"] else ""
        text = [f"def {base}({sig}, *, settings: Settings | None = None{extra}) -> {ret}:",
                f'    """{doc.rstrip(".")}.', ""]
        text.append(f"    Units: {y.get('units', 'SI')}. Range: {y.get('range', 'see spec')}.")
        text.append(f"    Source: {y.get('citation', 'see spec/functions')}.")
        if y.get("settings", "none") != "none":
            text.append(f"    Settings used: {y['settings']}; `settings=` replaces the module-level object for this call.")
        if has_u:
            text.append("    An uncertain argument gives an `Uncertain` result (value, std_dev, warning)"
                        + ("; `correlation=` takes the matrix." if extra else "."))
        if out_t != "double":
            text.append("    The result has one field for each number of the C struct; an uncertain call gives the first quantity.")
        text.append("")
        if base in ex and len(ex[base][0]) == len(names):
            call = ", ".join(repr(a) for a in ex[base][0])
            text += ["    Example:", f"        >>> {base}({call})", f"        {ex[base][1]!r}"]
        else:
            text.append(f"    Example:\n        >>> {base}({', '.join(names)})  # numbers in SI units")
        text.append('    """')
        text.append(f"    return _run({base!r}, ({', '.join(names)},), settings, {'correlation' if extra else 'None'})")
        body.append("\n".join(text))
    return forms, shapes, body, skipped


def _cls(c_name):
    return "".join(w.capitalize() for w in c_name[len("rm_geotech_"):].split("_"))


def render():
    forms, shapes, body, skipped = build()
    out = ['"""Wrappers of the C functions. Generated by tools/gen_python.py. Do not edit."""',
           "from __future__ import annotations", "",
           "from collections.abc import Sequence", "from typing import NamedTuple", "",
           "from ._call import run as _run", "from .settings import Settings", "from .uncertain import Uncertain", "",
           "__all__ = [" + ", ".join(repr(b) for b in forms) + ", " + ", ".join(repr(_cls(s)) for s in shapes) + ", 'calibrations']", "",
           "FORMS: dict[str, dict] = {"]
    for base, f in forms.items():
        out.append(f"    {base!r}: {f!r},")
    out.append("}")
    out.append("SHAPES: dict[str, list[tuple[str, str]]] = {")
    for s, fields in shapes.items():
        out.append(f"    {s!r}: {fields!r},")
    out.append("}")
    out.append("_CALIBRATIONS: dict[str, str] = {")
    for k, v in calibrations().items():
        out.append(f"    {k!r}: {v!r},")
    out.append("}\n")
    for s, fields in shapes.items():
        out.append(f"class {_cls(s)}(NamedTuple):")
        out.append(f'    """Result of the C struct `{s}`."""')
        for n, t in fields:
            out.append(f"    {n}: {'float' if t == 'double' else 'int'}")
        out.append("")
        out.append("")
    out.append("def calibrations() -> dict[str, str]:")
    out.append('    """The keys of the calibration sets with the citation of each; choose a set by key."""')
    out.append("    return dict(_CALIBRATIONS)")
    out.append("")
    out.append("")
    out.append("\n\n\n".join(body))
    return "\n".join(out).rstrip("\n") + "\n", skipped


def main():
    text, skipped = render()
    if "--check" in sys.argv:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
            sys.exit("gen_python: python/pyrmathgeotech/functions.py differs; run tools/gen_python.py")
        print("gen_python: functions.py is current")
        return
    OUT.write_text(text, encoding="utf-8")
    print("written", OUT, "not wrapped (hand-written):", ", ".join(skipped))


main()
