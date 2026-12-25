"""Writes tests/data/soil.tsv. Run: python3 -I tools/oracle/soil.py (needs mpmath).

Written from the equations of the task text (phase relations, Darcy, Mohr-Coulomb), with no code of the crate.
Each line: function name, the inputs (`;` between), the value, the partial derivatives with respect to the
inputs (`;` between) and the derivative with respect to the unit weight of water (`-` when the function has
none). Derivatives are numerical differentiation of the formula at 50 digits (mpmath.diff), not a formula
of the crate. The unit weight of water is the fraction 980665/100 (1000 kg/m^3 times 9.80665 m/s^2).
"""
import operator
from fractions import Fraction
from pathlib import Path

import mpmath

mpmath.workdps(50).__enter__()  # 50 digits for the whole script
mpf = mpmath.mpf
tan, sin, cos = mpmath.tan, mpmath.sin, mpmath.cos


# name: (function of inputs [and gw last when it uses water], uses_water, list of input points)
def w_dry(gs, e, gw):
    return gs * gw / (1 + e)


def w_moist(gs, e, s, gw):
    return (gs + s * e) * gw / (1 + e)


def w_sat(gs, e, gw):
    return (gs + e) * gw / (1 + e)


def w_buoy(gs, e, gw):
    return w_sat(gs, e, gw) - gw


CASES = {
    "void_ratio_from_porosity": (lambda n: n / (1 - n), False, [(0.375,), (0.5,), (0.05,)]),
    "porosity_from_void_ratio": (lambda e: e / (1 + e), False, [(0.6,), (1.0,), (0.0,)]),
    "void_ratio_from_volumes": (operator.truediv, False, [(0.6, 1.0), (0.25, 0.8)]),
    "porosity_from_volumes": (operator.truediv, False, [(0.375, 1.0), (0.2, 0.9)]),
    "degree_of_saturation": (operator.truediv, False, [(0.3, 0.6), (0.1, 0.45)]),
    "water_content": (operator.truediv, False, [(0.25, 1.0), (0.13, 0.7)]),
    "saturation_from_water_content": (lambda w, gs, e: w * gs / e, False, [(0.1, 2.7, 0.54), (0.2, 2.65, 0.9)]),
    "unit_weight_dry": (w_dry, True, [(2.7, 0.6), (2.65, 0.9)]),
    "unit_weight_moist": (w_moist, True, [(2.7, 0.6, 0.5), (2.65, 0.9, 0.3)]),
    "unit_weight_saturated": (w_sat, True, [(2.7, 0.6), (2.65, 0.9)]),
    "unit_weight_buoyant": (w_buoy, True, [(2.7, 0.6), (2.65, 0.9)]),
    "relative_density_value": (lambda e, emax, emin: (emax - e) / (emax - emin), False,
                               [(0.6, 0.9, 0.4), (1.0, 0.9, 0.4), (0.55, 1.1, 0.35)]),
    "effective_vertical_stress": (operator.sub, False, [(100e3, 30e3), (50e3, -5e3)]),
    "darcy_velocity": (operator.mul, False, [(1e-5, 0.5), (3e-7, -0.2)]),
    "darcy_flow": (lambda k, i, a: k * i * a, False, [(1e-5, 0.5, 2.0), (3e-7, 0.9, 0.04)]),
    "seepage_velocity": (lambda k, i, n: k * i / n, False, [(1e-5, 0.5, 0.5), (3e-7, 0.9, 0.35)]),
    "critical_hydraulic_gradient": (lambda gs, e: (gs - 1) / (1 + e), False, [(2.7, 0.6), (2.65, 1.2)]),
    "exit_gradient_safety": (operator.truediv, False, [(1.0625, 0.5), (0.9, 0.3)]),
    "mohr_coulomb_shear_strength": (lambda c, s, phi: c + s * tan(phi), False,
                                    [(10e3, 100e3, mpmath.pi / 6), (0.0, 50e3, 0.5), (5e3, 0.0, 0.3)]),
    # strength-line radius over circle radius: the line tau = c + sigma tan(phi), centre (s1+s3)/2
    "mohr_coulomb_safety": (lambda s1, s3, c, phi: (c * cos(phi) + (s1 + s3) / 2 * sin(phi)) / ((s1 - s3) / 2), False,
                            [(300e3, 100e3, 0.0, mpmath.pi / 6), (400e3, 100e3, 10e3, 0.5), (250e3, 50e3, 5e3, 0.35)]),
}


def fmt(x) -> str:
    return str(mpmath.nstr(x, 20, min_fixed=1, max_fixed=0))


rows: list[str] = []
GW = mpf(Fraction(980665, 100).numerator) / mpf(Fraction(980665, 100).denominator)
for name, (f, water, points) in CASES.items():
    for pt in points:
        x = [mpf(v) for v in pt]
        n = len(x)
        args = x + [GW] if water else x
        value = f(*args)
        grad = []
        for i in range(n):
            order = [1 if j == i else 0 for j in range(len(args))]
            grad.append(mpmath.diff(f, args, tuple(order)))
        dgw = "-"
        if water:
            order = [0] * n + [1]
            dgw = fmt(mpmath.diff(f, args, tuple(order)))
        rows.append("\t".join([name, ";".join(fmt(v) for v in x), fmt(value),
                               ";".join(fmt(g) for g in grad), dgw]))


out = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "soil.tsv"
out.parent.mkdir(exist_ok=True)
out.write_text("name\tinputs\tvalue\tgradient\td_water\n" + "\n".join(rows) + "\n")
print(f"{out}: {len(rows)} lines")
