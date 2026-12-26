"""Write the generated part of matlab/ from capi/include/ricemath_geotech.h.

Usage: gen_matlab.py [--check]   (--check fails when a committed file differs)

Outputs: matlab/generated/table.inc (the C table of the MEX gateway) and one
matlab/+ricemath/+geotech/<name>.m for each function whose inputs are all plain numbers.
A function with an array, a text, a choice or a record is listed in RECORDS below: its C wrappers are by hand in
matlab/src/records.inc; this file writes matlab/generated/records.inc (their table and the uncertain forms),
the <name>.m files and the list of them in matlab/README.md (between <!-- records --> and <!-- /records -->).
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_geotech.h"
PKG = ROOT / "matlab" / "+ricemath" / "+geotech"
TABLE = ROOT / "matlab" / "generated" / "table.inc"
SKIP_SUFFIX = ("_batch", "_u", "_propagate", "_with")

# The functions with an array, text, choice or record. Each has: args (the names of the inputs as the user gives
# them; an array is one column), units (text for the page), result (text for the page), defaults (optional
# inputs at the end), choices (names of a text input and the numbers of the library), example (page text).
RECORDS = {
    "unit_weights": {"args": ["gs", "e", "s"], "units": "gs, e, s: 1",
                         "result": "record: dry, moist, saturated, buoyant (N/m3)"},
    "relative_density": {"args": ["e", "e_max", "e_min"], "units": "1",
                             "result": "record: value (1), outside_limits (0 or 1)"},
    "darcy_seepage": {"args": ["k", "i", "area", "porosity"], "units": "k m/s, i 1, area m2, porosity 1",
                          "result": "record: velocity (m/s), flow (m3/s), seepage_velocity (m/s)"},
    "layered_vertical_stress": {"args": ["thickness", "unit_weight", "water_depth", "z"],
                                    "units": "thickness m, unit_weight N/m3 (one array each), water_depth m, z m",
                                    "result": "record: total, pore, effective (Pa)"},
    "equivalent_permeability": {"args": ["thickness", "k"], "units": "thickness m, k m/s (one array each)",
                                    "result": "record: along, across (m/s)"},
    "rankine_coefficients": {"args": ["phi", "beta"], "units": "rad",
                                 "result": "record: ka, kp (1)"},
    "coulomb_coefficients": {"args": ["phi", "delta", "beta", "theta"], "units": "rad",
                                 "result": "record: ka, kp (1)"},
    "rankine_lateral_force": {"args": ["k", "gamma", "h", "c", "surcharge", "state"],
                                  "units": "k 1, gamma N/m3, h m, c Pa, surcharge Pa, state 'active' or 'passive'",
                                  "result": "record: top_pressure, bottom_pressure (Pa), force_kept, force_cut (N/m), "
                                         "arm_kept, arm_cut (m, NaN when not defined)",
                                  "choices": {"state": {"passive": 0, "active": 1}}},
    "retaining_wall_stability": {"args": ["vertical", "horizontal", "arm_x", "arm_y", "b", "base_friction",
                                           "adhesion", "passive"],
                                     "units": "vertical, horizontal N/m and arm_x, arm_y m (one array each, one row for "
                                           "each force), b m, base_friction 1, adhesion Pa, passive N/m",
                                     "result": "record: vertical, horizontal (N/m), resisting_moment, overturning_moment "
                                            "(N m/m), overturning, sliding (1), eccentricity (m), q_max, q_min (Pa)"},
    "terzaghi_bearing_capacity": {"args": ["c", "q", "gamma", "b", "phi", "shape", "local_shear"],
                                      "units": "c Pa, q Pa, gamma N/m3, b m, phi rad, shape 'continuous', 'square' or "
                                            "'circular', local_shear 0 or 1",
                                      "result": "record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1)",
                                      "defaults": {"shape": "'continuous'", "local_shear": "0"},
                                      "choices": {"shape": {"continuous": 0, "square": 1, "circular": 2}},
                                      "extra": ["shape", "local_shear"], "table_option": True},
    "meyerhof_bearing_capacity": {"args": ["c", "q", "gamma", "b", "l", "df", "phi", "theta"],
                                      "units": "Pa, N/m3, m, rad",
                                      "result": "record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1)"},
    "hansen_bearing_capacity": {"args": ["c", "q", "gamma", "b", "l", "df", "phi", "v", "h", "ca", "eta", "beta"],
                                    "units": "Pa, N/m3, m, rad",
                                    "result": "record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1)"},
    "general_bearing_capacity": {"args": ["c", "q", "gamma", "b", "nc", "nq", "ng", "pc", "pq", "pg"],
                                     "units": "Pa, N/m3, m, factors 1",
                                     "result": "record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1)"},
    "groundwater_bearing_correction": {"args": ["gamma", "gamma_sat", "df", "b", "dw"], "units": "N/m3, m",
                                           "result": "record: surcharge (Pa), weight (N/m3)"},
    "effective_footing": {"args": ["b", "l", "e_b", "e_l"], "units": "m",
                              "result": "record: b, l (m)"},
    "fellenius_slices": {"args": ["weight", "width", "alpha", "u", "c", "phi"],
                             "units": "weight N/m, width m, alpha rad, u Pa, c Pa, phi rad (one array each, one row for "
                                   "each slice)",
                             "result": "number: the safety factor (1)"},
    "bishop_simplified_slices": {"args": ["weight", "width", "alpha", "u", "c", "phi", "max_iterations", "tolerance"],
                                     "units": "as fellenius_slices; max_iterations (default 50), tolerance (default 1e-9)",
                                     "result": "record: factor (1), iterations, converged (0 or 1), low_m_a (0 or 1)",
                                     "defaults": {"max_iterations": "50", "tolerance": "1e-9"}},
    "circle_slices": {"args": ["height", "beta", "xc", "yc", "radius", "x_left", "x_right", "gamma", "c", "phi",
                                "ru", "n"],
                          "units": "m, rad, N/m3, Pa; n is the number of slices",
                          "result": "record of n-by-1 arrays: weight, width, alpha, u, c, phi (the inputs of "
                                 "fellenius_slices)"},
    "pile_total_capacity": {"args": ["side", "tip"], "units": "side N (an array), tip N",
                                "result": "number: total capacity (N)"},
    "magnitude_scaling_factor_set": {"args": ["m", "calibration"], "units": "m 1, calibration: key of the set (text)",
                                         "result": "number: factor (1)"},
}
MEASURED = "rm_geotech_measured "


def parse_header(text):
    funcs = {}
    for m in re.finditer(r"(?:/\* (.*?) \*/\n)?int32_t (rm_geotech_\w+)\((.*?)\);", text):
        params = [p.strip() for p in m.group(3).split(",")]
        funcs[m.group(2)[len("rm_geotech_"):]] = (m.group(1) or "", params)
    return funcs


def pname(p):
    return p.replace("*", " ").split()[-1]


def error_kinds(text):
    kinds = []
    for m in re.finditer(r"#define RM_GEOTECH_ERR_(\w+) (\d+)", text):
        name = m.group(1).lower()
        kinds.append((int(m.group(2)), name.removeprefix("cfg_")))
    return kinds


def forms(funcs):
    """The functions with plain-number inputs, and for each the C names of its forms."""
    out = {}
    for sym, (doc, params) in funcs.items():
        if sym.startswith("settings_") or sym.endswith(SKIP_SUFFIX):
            continue
        if not (all(p.startswith("double ") for p in params[:-2]) and params[-2] == "double* out"):
            continue
        args = [pname(p) for p in params[:-2]]
        n = len(args)
        e = {"doc": doc, "args": args, "with": sym + "_with" if sym + "_with" in funcs else None,
             "u": None, "u_settings": False, "prop": None, "prop_settings": False, "prop_key": ""}
        for u in (sym + "_with_u", sym + "_u"):
            if u in funcs:
                p = funcs[u][1]
                s = p[0] == "const void* settings"
                m = p[1 if s else 0:-2]
                if len(m) == n and all(x.startswith(MEASURED) for x in m) \
                        and p[-2] == "rm_geotech_uncertain* out":
                    e["u"], e["u_settings"] = u, s
                    break
        pr = sym + "_propagate"
        if pr in funcs:
            p = funcs[pr][1]
            s = p[0] == "const void* settings"
            mm = re.search(r"(\d+) inputs", funcs[pr][0])
            # One input more than the function has: the first is a setting (named in the comment of the header).
            key = re.search(r"the first is `(\w+)`", funcs[pr][0])
            extra = mm and int(mm.group(1)) == n + 1 and key
            if mm and (int(mm.group(1)) == n or extra) and p[-2] == "double* gradient" \
                    and p[-3] == "rm_geotech_uncertain* out":
                e["prop"], e["prop_settings"] = pr, s
                e["prop_key"] = key.group(1) if (extra and key) else ""
        out[sym] = e
    return out


def c_table(funcs, fm, kinds):
    L = ["/* Generated by tools/gen_matlab.py from capi/include/ricemath_geotech.h. Do not edit. */", ""]
    for sym, e in fm.items():
        n = len(e["args"])
        a = ", ".join(f"a[{i}]" for i in range(n))
        fn = e["with"] or sym
        s = "s, " if e["with"] else ""
        L.append(f"static int32_t p_{sym}(const void* s, const double* a, double* out, rm_geotech_detail* d) {{")
        L.append("    (void)s;")
        L.append(f"    return rm_geotech_{fn}({s}{a}, out, d);\n}}")
        if e["u"]:
            m = ", ".join(f"m[{i}]" for i in range(n))
            s = "s, " if e["u_settings"] else ""
            L.append(f"static int32_t u_{sym}(const void* s, const rm_geotech_measured* m, rm_geotech_uncertain* out, rm_geotech_detail* d) {{")
            L.append("    (void)s;")
            L.append(f"    return rm_geotech_{e['u']}({s}{m}, out, d);\n}}")
        if e["prop"]:
            s = "s, " if e["prop_settings"] else ""
            L.append(f"static int32_t g_{sym}(const void* s, const double* v, const double* sd, const double* c, rm_geotech_uncertain* out, double* grad, rm_geotech_detail* d) {{")
            L.append("    (void)s;")
            L.append(f"    return rm_geotech_{e['prop']}({s}v, sd, c, out, grad, d);\n}}")
    L += ["", "static const rm_entry TABLE[] = {"]
    for sym, e in fm.items():
        n = len(e["args"])
        u = f"u_{sym}" if e["u"] else "0"
        g = f"g_{sym}" if e["prop"] else "0"
        L.append(f'    {{"{sym}", "{";".join(e["args"])}", {n}, {1 if e["with"] else 0}, p_{sym}, '
                 f'{u}, {1 if e["u_settings"] else 0}, {g}, {1 if e["prop_settings"] else 0}, "{e["prop_key"]}"}},')
    L += ["};", f"#define TABLE_LEN {len(fm)}", "", "static const rm_kind KINDS[] = {"]
    L += [f'    {{{c}, "{n}"}},' for c, n in kinds]
    L += ["};", f"#define KINDS_LEN {len(kinds)}", ""]
    return "\n".join(L)


def m_file(sym, e):
    doc = e["doc"].rstrip(".") or sym
    args = ", ".join(e["args"])
    L = ["% Generated by tools/gen_matlab.py. Do not edit.", f"% {sym.upper()}  {doc}.", "%",
         f"%   v = ricemath.geotech.{sym}({args})",
         "%   Arrays work element by element; a single number is used for every element."]
    if e["with"]:
        L.append("%   v = ricemath.geotech." + sym + "(..., 'settings', s)  uses the settings s.")
    if e["u"]:
        L.append("%   [v, u] = ricemath.geotech." + sym + "(...)  gives the uncertain result u when the")
        L.append("%   inputs are made with ricemath.geotech.measured(value, std_dev).")
    if e["prop"]:
        L.append("%   [v, u] = ricemath.geotech." + sym + "(..., 'correlation', R)  adds the correlation R.")
    L += [f"function varargout = {sym}(varargin)",
          f"    [varargout{{1:max(nargout, 1)}}] = ricemath.geotech.dispatch('{sym}', varargin{{:}});",
          "end", ""]
    return "\n".join(L)


def yaml_units(name):
    path = ROOT / "spec" / "functions" / f"{name}.yaml"
    if path.is_file():
        m = re.search(r'^units: "?(.*?)"?$', path.read_text(encoding="utf-8"), re.MULTILINE)
        if m:
            return m.group(1)
    return "see the help text"


def readme_text(fm):
    """The page matlab/README.md with its function list between the two marks."""
    path = ROOT / "matlab" / "README.md"
    page = path.read_text(encoding="utf-8")
    start, end = "<!-- functions -->", "<!-- /functions -->"
    rows = ["| Function | Inputs | Unit of the result | Forms |", "| --- | --- | --- | --- |"]
    for sym, e in sorted(fm.items()):
        forms_ = ["settings"] if e["with"] else []
        forms_ += ["u"] if e["u"] else []
        forms_ += ["corr"] if e["prop"] else []
        rows.append(f"| `{sym}` | {', '.join(e['args'])} | {yaml_units(sym).replace('|', '/')} | {', '.join(forms_) or '-'} |")
    a, b = page.index(start) + len(start), page.index(end)
    return page[:a] + "\n" + "\n".join(rows) + "\n" + page[b:]


def record_forms(funcs):
    """For each name of RECORDS: the C forms found in the header."""
    out = {}
    for name, spec in RECORDS.items():
        if name not in funcs:
            sys.exit(f"gen_matlab: {name} is not in the C header")
        e = {"spec": spec, "doc": funcs[name][0], "with": name + "_with" in funcs or name + "_table" in funcs,
             "n_in": len(spec["args"]) + (1 if spec.get("table_option") else 0),
             "u": None, "u_settings": False, "prop": None, "prop_settings": False, "n": 0, "nextra": 0}
        for u in (name + "_with_u", name + "_u"):
            if u in funcs:
                p = funcs[u][1]
                s = p[0] == "const void* settings"
                m = [x for x in p[1 if s else 0:-2] if x.startswith(MEASURED)]
                e["u"], e["u_settings"], e["n"] = u, s, len(m)
                e["nextra"] = len(p[1 if s else 0:-2]) - len(m)
                break
        pr = name + "_propagate"
        if pr in funcs:
            e["prop"], e["prop_settings"] = pr, funcs[pr][1][0] == "const void* settings"
        out[name] = e
    return out


def records_table(rf):
    L = ["/* Generated by tools/gen_matlab.py from capi/include/ricemath_geotech.h. Do not edit. */", ""]
    for name, e in rf.items():
        n, x = e["n"], e["nextra"]
        if e["u"]:
            m = ", ".join(f"m[{i}]" for i in range(n))
            extra = "".join(f", (int32_t)rm_extra[{i}]" for i in range(x))
            s = "s, " if e["u_settings"] else ""
            L.append(f"static int32_t ru_{name}(const void* s, const rm_geotech_measured* m, rm_geotech_uncertain* out, rm_geotech_detail* d) {{")
            L.append("    (void)s;")
            L.append(f"    return rm_geotech_{e['u']}({s}{m}{extra}, out, d);\n}}")
        if e["prop"]:
            extra = "".join(f", (int32_t)rm_extra[{i}]" for i in range(x))
            s = "s, " if e["prop_settings"] else ""
            L.append(f"static int32_t rg_{name}(const void* s, const double* v, const double* sd, const double* c, rm_geotech_uncertain* out, double* grad, rm_geotech_detail* d) {{")
            L.append("    (void)s;")
            L.append(f"    return rm_geotech_{e['prop']}({s}v, sd, c{extra}, out, grad, d);\n}}")
    L += ["", "static const rm_rentry RECS[] = {"]
    for name, e in rf.items():
        u = f"ru_{name}" if e["u"] else "0"
        g = f"rg_{name}" if e["prop"] else "0"
        L.append(f'    {{"{name}", "{";".join(e["spec"]["args"])}", {e["n_in"]}, {1 if e["with"] else 0}, r_{name}, '
                 f'{e["n"]}, {e["nextra"]}, {u}, {1 if e["u_settings"] else 0}, {g}, {1 if e["prop_settings"] else 0}}},')
    L += ["};", f"#define RECS_LEN {len(rf)}", ""]
    return "\n".join(L)


def record_m_file(name, e):
    spec = e["spec"]
    args = spec["args"]
    doc = e["doc"].rstrip(".") or name
    L = ["% Generated by tools/gen_matlab.py. Do not edit.", f"% {name.upper()}  {doc}.", "%",
         f"%   r = ricemath.geotech.{name}({', '.join(args)})",
         f"%   Inputs: {spec['units']}.", f"%   Result: {spec['result']}."]
    if any(a in spec.get("defaults", {}) for a in args):
        L.append("%   The inputs with a default can be left out at the end: " + ", ".join(
            f"{k} = {v}" for k, v in spec["defaults"].items()) + ".")
    if e["with"]:
        L.append(f"%   r = ricemath.geotech.{name}(..., 'settings', s)  uses the settings s.")
    if spec.get("table_option"):
        L.append(f"%   r = ricemath.geotech.{name}(..., 'calibration', key)  uses the set of Table 5-2 with this key.")
    if e["u"]:
        L.append(f"%   [v, u] = ricemath.geotech.{name}(...)  gives the uncertain result u of the first number")
        L.append("%   when an input is made with ricemath.geotech.measured(value, std_dev).")
    if e["prop"]:
        L.append(f"%   [v, u] = ricemath.geotech.{name}(..., 'correlation', R)  adds the correlation R.")
    L.append(f"function varargout = {name}(varargin)")
    L.append(f"    [varargout{{1:max(nargout, 1)}}] = ricemath.geotech.record('{name}', ...")
    L.append(f"        {to_cell(spec)}, varargin{{:}});")
    L += ["end", ""]
    return "\n".join(L)


def to_cell(spec):
    """The defaults, choices and extra inputs of a function as three cell arrays for record.m."""
    d = spec.get("defaults", {})
    parts = ["{" + ", ".join(f"'{k}', {v}" for k, v in d.items()) + "}"]
    cs = [f"'{k}', {{" + ", ".join(f"'{n}', {i}" for n, i in v.items()) + "}" for k, v in spec.get("choices", {}).items()]
    parts.append("{" + ", ".join(cs) + "}")
    parts.append("{" + ", ".join(f"'{k}'" for k in spec.get("extra", [])) + "}")
    return ", ".join(parts)


def records_readme(page, rf):
    start, end = "<!-- records -->", "<!-- /records -->"
    rows = ["| Function | Inputs and units | Result | Forms |", "| --- | --- | --- | --- |"]
    for name, e in sorted(rf.items()):
        spec = e["spec"]
        forms_ = (["settings"] if e["with"] else []) + (["u"] if e["u"] else []) + (["corr"] if e["prop"] else [])
        forms_ += ["calibration"] if spec.get("table_option") else []
        rows.append(f"| `{name}` | {', '.join(spec['args'])}: {spec['units']} | {spec['result']} | "
                    f"{', '.join(forms_) or '-'} |")
    a, b = page.index(start) + len(start), page.index(end)
    return page[:a] + "\n" + "\n".join(rows) + "\n" + page[b:]


def build():
    text = HEADER.read_text(encoding="utf-8")
    funcs = parse_header(text)
    fm = forms(funcs)
    files = {TABLE: c_table(funcs, fm, error_kinds(text))}
    for sym, e in fm.items():
        files[PKG / f"{sym}.m"] = m_file(sym, e)
    rf = record_forms(funcs)
    files[ROOT / "matlab" / "generated" / "records.inc"] = records_table(rf)
    for name, e in rf.items():
        files[PKG / f"{name}.m"] = record_m_file(name, e)
    files[ROOT / "matlab" / "README.md"] = records_readme(readme_text(fm), rf)
    return files


def main():
    files = build()
    check = "--check" in sys.argv
    bad = []
    for path, text in files.items():
        if check:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                bad.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if check:
        for p in PKG.glob("*.m"):
            if p not in files and p.read_text(encoding="utf-8").startswith("% Generated by tools/gen_matlab.py"):
                bad.append(str(p.relative_to(ROOT)) + " (not in the header)")
        if bad:
            sys.exit("gen_matlab: committed file differs: " + ", ".join(bad))
        print(f"gen_matlab: {len(files)} files up to date")
    else:
        print(f"gen_matlab: wrote {len(files)} files")


if __name__ == "__main__":
    main()
