"""Write go/soil_forms_gen.go: the `U` and `Propagate` forms of the soil functions, with their derivatives.

The table is the port of the `eval_*` functions of src/soil.rs (value, partial derivatives, derivative with respect
to the unit weight of water). The plain functions of go/soil.go and go/soil_more.go stay hand-written.

Usage: gen_go_soil_forms.py [--check]   (--check fails when the committed file differs)
"""
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_csharp import pascal

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "go" / "soil_forms_gen.go"

POS, ANY, UNIT, FRICTION, ABOVE1 = "limPos", "limAny", "limUnit", "limFriction", "limAbove1"

# name, [(argument, limit)], variables, uses water, checks, lines before the value, value, gradient, d/d(water)
# checks: ("al", var, lo, arg) at least; ("ab", var, lo, arg) above; ("fin", var, arg); ("if", condition, arg)
FUNCS = [
    ("void_ratio_from_porosity", [("porosity", UNIT)], "n", False,
     [("if", "!(isFinite(n) && n >= 0 && n < 1)", "porosity")],
     ["d := 1 - n"], "n / d", ["1 / (d * d)"], "0"),
    ("porosity_from_void_ratio", [("void_ratio", POS)], "e", False,
     [("al", "e", 0, "void_ratio")], ["d := 1 + e"], "e / d", ["1 / (d * d)"], "0"),
    ("void_ratio_from_volumes", [("void_volume", POS), ("solid_volume", POS)], "vv, vs", False,
     [("al", "vv", 0, "void_volume"), ("ab", "vs", 0, "solid_volume")],
     [], "vv / vs", ["1 / vs", "-vv / (vs * vs)"], "0"),
    ("porosity_from_volumes", [("void_volume", POS), ("total_volume", POS)], "vv, vt", False,
     [("al", "vv", 0, "void_volume"), ("ab", "vt", 0, "total_volume"), ("if", "vv > vt", "void_volume")],
     [], "vv / vt", ["1 / vt", "-vv / (vt * vt)"], "0"),
    ("degree_of_saturation", [("water_volume", POS), ("void_volume", POS)], "vw, vv", False,
     [("al", "vw", 0, "water_volume"), ("ab", "vv", 0, "void_volume"), ("if", "vw > vv", "water_volume")],
     [], "vw / vv", ["1 / vv", "-vw / (vv * vv)"], "0"),
    ("water_content", [("water_mass", POS), ("solid_mass", POS)], "mw, ms", False,
     [("al", "mw", 0, "water_mass"), ("ab", "ms", 0, "solid_mass")],
     [], "mw / ms", ["1 / ms", "-mw / (ms * ms)"], "0"),
    ("saturation_from_water_content",
     [("water_content", POS), ("specific_gravity", POS), ("void_ratio", POS)], "w, gs, e", False,
     [("al", "w", 0, "water_content"), ("ab", "gs", 0, "specific_gravity"), ("ab", "e", 0, "void_ratio")],
     ["sr := w * gs / e", ("check", "sr > 1", "water_content")], "sr", ["gs / e", "w / e", "-sr / e"], "0"),
    ("unit_weight_dry", [("specific_gravity", POS), ("void_ratio", POS)], "gs, e", True,
     [("ab", "gs", 0, "specific_gravity"), ("al", "e", 0, "void_ratio")],
     ["d := 1 + e"], "gs * gw / d", ["gw / d", "-gs * gw / (d * d)"], "gs / d"),
    ("unit_weight_moist", [("specific_gravity", POS), ("void_ratio", POS), ("saturation", UNIT)], "gs, e, sr", True,
     [("ab", "gs", 0, "specific_gravity"), ("al", "e", 0, "void_ratio"), ("al", "sr", 0, "saturation"),
      ("if", "sr > 1", "saturation")],
     ["d := 1 + e"], "(gs + sr*e) * gw / d", ["gw / d", "gw * (sr - gs) / (d * d)", "e * gw / d"], "(gs + sr*e) / d"),
    ("unit_weight_saturated", [("specific_gravity", POS), ("void_ratio", POS)], "gs, e", True,
     [("ab", "gs", 0, "specific_gravity"), ("al", "e", 0, "void_ratio")],
     ["d := 1 + e"], "(gs + e) * gw / d", ["gw / d", "gw * (1 - gs) / (d * d)"], "(gs + e) / d"),
    ("unit_weight_buoyant", [("specific_gravity", POS), ("void_ratio", POS)], "gs, e", True,
     [("ab", "gs", 0, "specific_gravity"), ("al", "e", 0, "void_ratio")],
     ["d := 1 + e"], "(gs+e)*gw/d - gw", ["gw / d", "-(gs - 1) * gw / (d * d)"], "(gs - 1) / d"),
    ("relative_density", [("void_ratio", POS), ("e_max", POS), ("e_min", POS)], "e, eMax, eMin", False,
     [("al", "e", 0, "void_ratio"), ("al", "eMin", 0, "e_min"), ("fin", "eMax", "e_max"),
      ("if", "eMax <= eMin", "e_max")],
     ["r := eMax - eMin"], "(eMax - e) / r", ["-1 / r", "(e - eMin) / (r * r)", "(eMax - e) / (r * r)"], "0"),
    ("effective_vertical_stress", [("total_stress", POS), ("pore_pressure", ANY)], "sigma, u", False,
     [("al", "sigma", 0, "total_stress"), ("fin", "u", "pore_pressure")], [], "sigma - u", ["1", "-1"], "0"),
    ("darcy_velocity", [("permeability", POS), ("gradient", ANY)], "k, i", False,
     [("ab", "k", 0, "permeability"), ("fin", "i", "gradient")], [], "k * i", ["i", "k"], "0"),
    ("darcy_flow", [("permeability", POS), ("gradient", ANY), ("area", POS)], "k, i, area", False,
     [("ab", "k", 0, "permeability"), ("fin", "i", "gradient"), ("ab", "area", 0, "area")],
     [], "k * i * area", ["i * area", "k * area", "k * i"], "0"),
    ("seepage_velocity", [("permeability", POS), ("gradient", ANY), ("porosity", UNIT)], "k, i, n", False,
     [("ab", "k", 0, "permeability"), ("fin", "i", "gradient"), ("ab", "n", 0, "porosity"),
      ("if", "n > 1", "porosity")],
     ["q := k * i / n"], "q", ["i / n", "k / n", "-q / n"], "0"),
    ("critical_hydraulic_gradient", [("specific_gravity", ABOVE1), ("void_ratio", POS)], "gs, e", False,
     [("al", "gs", 1, "specific_gravity"), ("al", "e", 0, "void_ratio")],
     ["d := 1 + e"], "(gs - 1) / d", ["1 / d", "-(gs - 1) / (d * d)"], "0"),
    ("exit_gradient_safety", [("critical_gradient", POS), ("exit_gradient", POS)], "ic, ie", False,
     [("al", "ic", 0, "critical_gradient"), ("ab", "ie", 0, "exit_gradient")],
     [], "ic / ie", ["1 / ie", "-ic / (ie * ie)"], "0"),
    ("mohr_coulomb_shear_strength",
     [("cohesion", POS), ("effective_stress", POS), ("friction_angle", FRICTION)], "c, sigma, phi", False,
     [("al", "c", 0, "cohesion"), ("al", "sigma", 0, "effective_stress"),
      ("if", "!(phi >= 0 && phi < math.Pi/2)", "friction_angle")],
     ["t := math.Tan(phi)"], "c + sigma*t", ["1", "t", "sigma * (1 + t*t)"], "0"),
    ("mohr_coulomb_safety",
     [("major_stress", POS), ("minor_stress", POS), ("cohesion", POS), ("friction_angle", FRICTION)],
     "s1, s3, c, phi", False,
     [("al", "s3", 0, "minor_stress"), ("fin", "s1", "major_stress"), ("if", "s1 <= s3", "major_stress"),
      ("al", "c", 0, "cohesion"), ("if", "!(phi >= 0 && phi < math.Pi/2)", "friction_angle")],
     ["sin, cos := math.Sin(phi), math.Cos(phi)", "p := (s1 + s3) / 2", "q := (s1 - s3) / 2",
      "strength := c*cos + p*sin", "f := strength / q", "a := sin / (2 * q)", "b := strength / (2 * q * q)"],
     "f", ["a - b", "a + b", "cos / q", "(p*cos - c*sin) / q"], "0"),
]


def camel(key):
    p = pascal(key)
    return p[:1].lower() + p[1:]


def render(funcs=None, script="gen_go_soil_forms.py", source="src/soil.rs", limits=True, docs=None):
    """Render the Go text of the functions. With `docs` (a dict name -> text) the plain call is written too."""
    funcs = FUNCS if funcs is None else funcs
    o = [f"// Code generated by tools/{script} from the eval functions of {source}; DO NOT EDIT.", "",
         "package geotech", "", 'import "math"', ""]
    if limits:
        o += ["var (", "\tlimPos      = Limit{0, math.Inf(1)}", "\tlimAny      = Limit{math.Inf(-1), math.Inf(1)}",
              "\tlimUnit     = Limit{0, 1}", "\tlimAbove1   = Limit{1, math.Inf(1)}",
              "\tlimFriction = Limit{0, math.Pi / 2}", ")", ""]
    for name, args, names, water, checks, pre, value, grad, dgw in funcs:
        n = len(args)
        p, c = pascal(name), camel(name)
        with_s = "s Settings, " if water else ""
        o += [f"var {c}Names = []string{{" + ", ".join(f'"{a}"' for a, _ in args) + "}",
              f"var {c}Limits = []Limit{{" + ", ".join(l for _, l in args) + "}", ""]
        o += [f"func eval{p}({'s' if water else '_'} Settings, v []float64) (evalResult, error) {{",
              f"\t{names} := " + ", ".join(f"v[{i}]" for i in range(n))]
        for ck in checks:
            if ck[0] == "al":
                o += [f'\tif err := atLeast({ck[1]}, {ck[2]}, "{ck[3]}"); err != nil {{', "\t\treturn evalResult{}, err", "\t}"]
            elif ck[0] == "ab":
                o += [f'\tif err := above({ck[1]}, {ck[2]}, "{ck[3]}"); err != nil {{', "\t\treturn evalResult{}, err", "\t}"]
            elif ck[0] == "fin":
                o += [f'\tif err := finite({ck[1]}, "{ck[2]}"); err != nil {{', "\t\treturn evalResult{}, err", "\t}"]
            else:
                o += [f'\tif {ck[1]} {{', f'\t\treturn evalResult{{}}, outOfRange("{ck[2]}")', "\t}"]
        if water:
            o += ["\tgw, err := waterWeight(s)", "\tif err != nil {", "\t\treturn evalResult{}, err", "\t}"]
        for line in pre:
            if isinstance(line, tuple):
                o += [f"\tif {line[1]} {{", f'\t\treturn evalResult{{}}, outOfRange("{line[2]}")', "\t}"]
            else:
                o += ["\t" + line]
        o += [f"\treturn evalOK({value}, []float64{{" + ", ".join(grad) + f"}}, {dgw})", "}", ""]
        params = ", ".join(a for a, _ in args)
        if docs is not None:
            fparams = ", ".join(camel(a) for a, _ in args)
            o += [f"// {p} {docs[name]}", f"func {p}({fparams} float64) (float64, error) {{",
                  f"\te, err := eval{p}(DefaultSettings(), []float64{{{fparams}}})",
                  "\tif err != nil {", "\t\treturn 0, err", "\t}", "\treturn e.value, nil", "}", ""]
        mparams = ", ".join(camel(a) for a, _ in args)
        o += [f"// {p}U is the `U` form of {p}: the result with its standard deviation, from the standard",
              "// deviations of the inputs" + (" and of the unit weight of water." if water else "."),
              f"func {p}U({with_s}{mparams} Measured) (Uncertain, error) {{",
              f"\tprop, err := {p}Propagate({'s, ' if water else ''}[]float64{{" +
              ", ".join(f"{camel(a)}.value" for a, _ in args) + "}, []float64{" +
              ", ".join(f"{camel(a)}.stdDev" for a, _ in args) + "}, nil)",
              "\tif err != nil {", "\t\treturn Uncertain{}, err", "\t}", "\treturn prop.Output, nil", "}", ""]
        o += [f"// {p}Propagate gives the result, its standard deviation and the gradient. The slices have {n} entries,",
              f"// in the order of the arguments ({params}). Give corr as nil for inputs that are not correlated.",
              f"func {p}Propagate({with_s}values, stdDevs []float64, corr [][]float64) (Propagated, error) {{",
              f"\tif len(values) != {n} {{", '\t\treturn Propagated{}, outOfRange("values")', "\t}",
              (f"\treturn propagate({'s' if water else 'DefaultSettings()'}, values, stdDevs, corr, "
               f"{c}Names, {c}Limits, eval{p})"), "}", ""]
    text = "\n".join(o)
    return subprocess.run(["gofmt"], input=text, capture_output=True, text=True, check=True).stdout


if __name__ == "__main__":
    text = render()
    if "--check" in sys.argv:
        sys.exit(0 if OUT.read_text() == text else "go/soil_forms_gen.go is out of date")
    OUT.write_text(text)
