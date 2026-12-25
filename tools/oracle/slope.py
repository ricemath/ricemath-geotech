"""Writes tests/data/slope.tsv. Run: python3 -I tools/oracle/slope.py (needs mpmath).

Written from the mechanics of a block on a plane, with no code of the crate. The stresses on the plane at
vertical depth H are found from the weight of the column (unit weight gamma above the water table, gamma_sat
below it), resolved normal and parallel to the slope; the pore pressure is gamma_w times the height of water
above the plane, resolved the same way. F = (c + (sigma - u) tan phi) / tau. Derivatives are numerical
differentiation at 50 digits. Each line: name, inputs (`;`), value, gradient (`;`).
"""
from pathlib import Path

import mpmath

mpmath.workdps(50).__enter__()
mpf = mpmath.mpf
sin, cos, tan = mpmath.sin, mpmath.cos, mpmath.tan


def dry(beta, h, gamma, c, phi):
    sigma = gamma * h * cos(beta) ** 2
    tau = gamma * h * sin(beta) * cos(beta)
    return (c + sigma * tan(phi)) / tau


def wet(beta, h, gamma, gsat, gw, c, phi, m):
    weight = gamma * h * (1 - m) + gsat * h * m
    sigma = weight * cos(beta) ** 2
    u = gw * m * h * cos(beta) ** 2
    tau = weight * sin(beta) * cos(beta)
    return (c + (sigma - u) * tan(phi)) / tau


d = mpmath.radians
CASES = {
    "infinite_slope_safety": (dry, [(d(20), 5, 18e3, 5e3, d(30)), (d(35), 2, 17e3, 0, d(25)), (d(10), 8, 19e3, 12e3, d(15))]),
    "infinite_slope_safety_water": (wet, [(d(20), 5, 18e3, 20e3, 9810, 5e3, d(30), 0.5), (d(30), 3, 17e3, 19e3, 9810, 0, d(33), 1),
                                          (d(15), 6, 18e3, 20e3, 9810, 3e3, d(28), 0), (d(25), 4, 18e3, 20e3, 9810, 2e3, d(30), 0.3)]),
}


def fmt(x):
    return str(mpmath.nstr(x, 20, min_fixed=1, max_fixed=0))


rows = []
for name, (f, points) in CASES.items():
    for pt in points:
        x = [mpf(v) for v in pt]
        grad = [mpmath.diff(f, x, tuple(1 if j == i else 0 for j in range(len(x)))) for i in range(len(x))]
        rows.append("\t".join([name, ";".join(fmt(v) for v in x), fmt(f(*x)), ";".join(fmt(g) for g in grad)]))

out_path = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "slope.tsv"
out_path.parent.mkdir(exist_ok=True)
out_path.write_text("name\tinputs\tvalue\tgradient\n" + "\n".join(rows) + "\n")
print(f"{out_path}: {len(rows)} lines")
