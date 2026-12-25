"""Writes tests/data/pile.tsv. Run: python3 -I tools/oracle/pile.py (needs mpmath).

Written from the definitions of unit side resistance (alpha su, beta sigma'), the tip term A (c Nc + sigma' Nq),
the block of a group and the minimum of two capacities, with no code of the crate. Derivatives are numerical
differentiation at 50 digits. Each line: name, inputs (`;`), value, gradient (`;`).
"""
import operator
from pathlib import Path

import mpmath

mpmath.workdps(50).__enter__()
mpf = mpmath.mpf
tan = mpmath.tan

CASES = {
    "pile_alpha_side": (lambda a, cu, p, l: a * cu * p * l, [(0.5, 50e3, 1.2, 10), (0.9, 20e3, 0.8, 7.5)]),
    "pile_beta": (lambda k, d: k * tan(d), [(1.0, 0.5), (0.45, 0.4)]),
    "pile_beta_side": (lambda b, s, p, l: b * s * p * l, [(0.3, 100e3, 1.0, 5), (0.8, 60e3, 1.6, 12)]),
    "pile_tip": (lambda a, c, nc, s, nq: a * (c * nc + s * nq), [(0.1, 50e3, 9, 0, 0), (0.2, 5e3, 9, 120e3, 20)]),
    "pile_allowable_load": (operator.truediv, [(900e3, 3), (1.2e6, 2.5)]),
    "pile_alpha_transition": (lambda su, pa, a, n: a * (su / pa) ** n, [(101325 * 2, 101325, 0.28, -0.44), (150e3, 101.325e3, 0.28, -0.44)]),
    "pile_block_capacity": (lambda b, l, z, t, q: 2 * (b + l) * z * t + b * l * q, [(3, 3, 10, 50e3, 450e3), (4, 6, 12, 30e3, 270e3)]),
    "pile_group_capacity": (lambda n, r, e, blk: min(n * r * e, blk), [(9, 300e3, 0.8, 3000e3), (9, 300e3, 0.8, 2000e3)]),
}


def fmt(x):
    return str(mpmath.nstr(x, 20, min_fixed=1, max_fixed=0))


rows = []
for name, (f, points) in CASES.items():
    for pt in points:
        x = [mpf(v) for v in pt]
        grad = [mpmath.diff(f, x, tuple(1 if j == i else 0 for j in range(len(x)))) for i in range(len(x))]
        rows.append("\t".join([name, ";".join(fmt(v) for v in x), fmt(f(*x)), ";".join(fmt(g) for g in grad)]))

out_path = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "pile.tsv"
out_path.write_text("name\tinputs\tvalue\tgradient\n" + "\n".join(rows) + "\n")
print(f"{out_path}: {len(rows)} lines")
