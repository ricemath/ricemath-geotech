"""Write go/geo_forms_gen.go: the plain, `U` and `Propagate` forms of the slope, pile and liquefaction functions.

The table is the port of the `eval_*` functions of src/slope.rs, src/pile.rs and src/liquefaction.rs (value and
exact partial derivatives). The functions that take slices, a set or a setting stay hand-written.

Usage: gen_go_geo_forms.py [--check]   (--check fails when the committed file differs)
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_go_soil_forms import ABOVE1, ANY, FRICTION, POS, UNIT, render

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "go" / "geo_forms_gen.go"
ANGLE = FRICTION

DOCS = {
    "infinite_slope_safety": "gives the safety factor of an infinite slope without water, F = c/(gamma H cos^2 b tan b) + tan(phi)/tan b.",
    "infinite_slope_safety_water": "gives the safety factor of an infinite slope with a water table at the part m of the depth h above the slip plane.",
    "pile_alpha_side": "gives the side resistance Q = alpha cu p L (N) of a pile segment in undrained clay.",
    "pile_beta": "gives the coefficient of the beta method, beta = K tan(delta).",
    "pile_beta_side": "gives the side resistance Q = beta sigma_v' p L (N) of a pile segment.",
    "pile_tip": "gives the tip resistance Q = A (c Nc + sigma_v' Nq) (N).",
    "pile_allowable_load": "gives the allowable load Q_ult / FS (N).",
    "pile_alpha_transition": "gives alpha = a (su/Pa)^n for the transition zone of a stiff clay under soft clay.",
    "pile_block_capacity": "gives the block resistance 2 (B + L) Z tau + B L q_b (N) of a pile group.",
    "pile_group_capacity": "gives the capacity of a pile group, min(n eta R, R_block) (N).",
    "magnitude_scaling_factor": "gives the magnitude scaling factor (M/7.5)^n.",
    "liquefaction_safety": "gives the factor of safety against liquefaction, CRR7.5 MSF / CSR.",
}

ZERO_ANGLE = "!(phi >= 0 && phi <= math.Pi/2)"

FUNCS = [
    ("infinite_slope_safety",
     [("beta", ANGLE), ("h", POS), ("gamma", POS), ("c", POS), ("phi", ANGLE)], "b, h, gamma, c, phi", False,
     [("if", "!(b > 0 && b < math.Pi/2)", "beta"), ("ab", "h", 0, "h"), ("ab", "gamma", 0, "gamma"),
      ("al", "c", 0, "c"), ("if", ZERO_ANGLE, "phi")],
     ["sb, cb := math.Sin(b), math.Cos(b)", "tb := sb / cb", "tp := math.Sin(phi) / math.Cos(phi)",
      "a := gamma * h * cb * cb * tb", "da := gamma * h * (cb*cb - sb*sb)"],
     "c/a + tp/tb",
     ["-c*da/(a*a) - tp*(1+tb*tb)/(tb*tb)", "-c / (a * h)", "-c / (a * gamma)", "1 / a", "(1 + tp*tp) / tb"], "0"),
    ("infinite_slope_safety_water",
     [("beta", ANGLE), ("h", POS), ("gamma", POS), ("gamma_sat", POS), ("gamma_w", POS), ("c", POS),
      ("phi", ANGLE), ("m", UNIT)], "b, h, gamma, gammaSat, gammaW, c, phi, m", False,
     [("if", "!(b > 0 && b < math.Pi/2)", "beta"), ("ab", "h", 0, "h"), ("ab", "gamma", 0, "gamma"),
      ("ab", "gammaSat", 0, "gamma_sat"), ("ab", "gammaW", 0, "gamma_w"), ("al", "c", 0, "c"),
      ("if", ZERO_ANGLE, "phi"), ("if", "!(m >= 0 && m <= 1)", "m")],
     ["sb, cb := math.Sin(b), math.Cos(b)", "tp := math.Sin(phi) / math.Cos(phi)",
      "weight := gamma*(1-m) + gammaSat*m", "eff := weight - gammaW*m", "k := h * cb * cb",
      "n := c + eff*k*tp", "tau := weight * h * sb * cb", "f := n / tau",
      "dTauB := weight * h * (cb*cb - sb*sb)", "dNB := -eff * h * 2 * sb * cb * tp",
      "sc := h * sb * cb", "dm := gammaSat - gamma"],
     "f",
     ["(dNB - f*dTauB) / tau", "(eff*cb*cb*tp - f*weight*sb*cb) / tau",
      "((1-m)*k*tp - f*(1-m)*sc) / tau", "(m*k*tp - f*m*sc) / tau", "-m * k * tp / tau", "1 / tau",
      "eff * k * (1 + tp*tp) / tau", "((dm-gammaW)*k*tp - f*dm*sc) / tau"], "0"),
    ("pile_alpha_side", [("alpha", POS), ("cu", POS), ("p", POS), ("l", POS)], "alpha, cu, p, l", False,
     [("al", "alpha", 0, "alpha"), ("al", "cu", 0, "cu"), ("ab", "p", 0, "p"), ("ab", "l", 0, "l")], [],
     "alpha * cu * p * l", ["cu * p * l", "alpha * p * l", "alpha * cu * l", "alpha * cu * p"], "0"),
    ("pile_beta", [("k", POS), ("delta", ANGLE)], "k, delta", False,
     [("al", "k", 0, "k"), ("if", "!(delta >= 0 && delta < math.Pi/2)", "delta")],
     ["sin, cos := math.Sin(delta), math.Cos(delta)"], "k * (sin / cos)", ["sin / cos", "k / (cos * cos)"], "0"),
    ("pile_beta_side", [("beta", POS), ("sigma_v_eff", POS), ("p", POS), ("l", POS)], "beta, sigma, p, l", False,
     [("al", "beta", 0, "beta"), ("al", "sigma", 0, "sigma_v_eff"), ("ab", "p", 0, "p"), ("ab", "l", 0, "l")], [],
     "beta * sigma * p * l", ["sigma * p * l", "beta * p * l", "beta * sigma * l", "beta * sigma * p"], "0"),
    ("pile_tip", [("area", POS), ("c", POS), ("nc", POS), ("sigma_v_eff", POS), ("nq", POS)],
     "area, c, nc, sigma, nq", False,
     [("ab", "area", 0, "area"), ("al", "c", 0, "c"), ("al", "nc", 0, "nc"), ("al", "sigma", 0, "sigma_v_eff"),
      ("al", "nq", 0, "nq")], ["inner := c*nc + sigma*nq"],
     "area * inner", ["inner", "area * nc", "area * c", "area * nq", "area * sigma"], "0"),
    ("pile_allowable_load", [("q_ult", POS), ("fs", POS)], "q, fs", False,
     [("al", "q", 0, "q_ult"), ("ab", "fs", 0, "fs")], [], "q / fs", ["1 / fs", "-q / (fs * fs)"], "0"),
    ("pile_alpha_transition", [("su", POS), ("pa", POS), ("coefficient", POS), ("exponent", ANY)],
     "su, pa, coef, ex", False,
     [("ab", "su", 0, "su"), ("ab", "pa", 0, "pa"), ("ab", "coef", 0, "coefficient"), ("fin", "ex", "exponent")],
     ["t := su / pa", "pw := math.Pow(t, ex)", "dt := ex * math.Pow(t, ex-1) * coef"],
     "pw * coef", ["dt / pa", "-dt * su / (pa * pa)", "pw", "pw * math.Log(t) * coef"], "0"),
    ("pile_block_capacity", [("b", POS), ("l", POS), ("z", POS), ("side_shear", POS), ("base_resistance", POS)],
     "b, l, z, tau, q", False,
     [("ab", "b", 0, "b"), ("ab", "l", 0, "l"), ("ab", "z", 0, "z"), ("al", "tau", 0, "side_shear"),
      ("al", "q", 0, "base_resistance")], [],
     "(b+l)*z*tau*2 + b*l*q",
     ["2*z*tau + l*q", "2*z*tau + b*q", "2 * (b + l) * tau", "2 * (b + l) * z", "b * l"], "0"),
    ("pile_group_capacity", [("n", ABOVE1), ("single", POS), ("efficiency", UNIT), ("block", POS)],
     "n, single, eff, block", False,
     [("if", "!(isFinite(n) && n >= 1)", "n"), ("al", "single", 0, "single"),
      ("if", "!(isFinite(eff) && eff > 0 && eff <= 1)", "efficiency"), ("al", "block", 0, "block")],
     ["sum := n * single * eff"],
     "math.Min(sum, block)",
     ["pick(sum <= block, single*eff, 0)", "pick(sum <= block, n*eff, 0)", "pick(sum <= block, n*single, 0)",
      "pick(sum <= block, 0, 1)"], "0"),
    ("magnitude_scaling_factor", [("m", POS), ("n", ANY)], "m, n", False,
     [("ab", "m", 0, "m"), ("fin", "n", "n")],
     ["t := m / 7.5", "pw := math.Pow(t, n)"], "pw", ["n * math.Pow(t, n-1) / 7.5", "pw * math.Log(t)"], "0"),
    ("liquefaction_safety", [("crr75", POS), ("msf", POS), ("csr", POS)], "crr, msf, csr", False,
     [("al", "crr", 0, "crr75"), ("ab", "msf", 0, "msf"), ("ab", "csr", 0, "csr")], [],
     "crr * msf / csr", ["msf / csr", "crr / csr", "-crr * msf / (csr * csr)"], "0"),
]


def text():
    body = render(FUNCS, "gen_go_geo_forms.py", "src/slope.rs, src/pile.rs and src/liquefaction.rs", False, DOCS)
    return body + "\n// pick gives a when ok is true and b otherwise (the branch of a minimum).\n" \
        "func pick(ok bool, a, b float64) float64 {\n\tif ok {\n\t\treturn a\n\t}\n\treturn b\n}\n"


def render_checked():
    import subprocess
    return subprocess.run(["gofmt"], input=text(), capture_output=True, text=True, check=True).stdout


if __name__ == "__main__":
    out = render_checked()
    if "--check" in sys.argv:
        sys.exit(0 if OUT.read_text() == out else "go/geo_forms_gen.go is out of date")
    OUT.write_text(out)
