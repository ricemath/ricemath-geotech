"""Writes tests/data/liquefaction.tsv. Run: python3 -I tools/oracle/liquefaction.py (needs mpmath).

Written from the equations CSR = f a/g (sv/sv') rd and MSF = (M/7.5)^n and FS = CRR MSF / CSR, with no code of
the crate. Derivatives are numerical differentiation at 50 digits. Each line: name, inputs (`;`), value,
gradient (`;`).
"""
from pathlib import Path

import mpmath

mpmath.workdps(50).__enter__()
mpf = mpmath.mpf

CASES = {
    "cyclic_stress_ratio": (lambda f, a, sv, se, rd: f * a * (sv / se) * rd,
                            [(0.65, 0.2, 100e3, 60e3, 0.95), (0.65, 0.35, 180e3, 90e3, 0.85)]),
    "magnitude_scaling_factor": (lambda m, n: (m / mpf("7.5")) ** n,
                                 [(6.0, -2.56), (7.5, -2.56), (6.5, -3.3), (8.5, -2.56)]),
    "liquefaction_safety": (lambda c, m, s: c * m / s, [(0.2, 1.5, 0.3), (0.12, 1.7704743258, 0.25)]),
}


def fmt(x):
    return str(mpmath.nstr(x, 20, min_fixed=1, max_fixed=0))


rows = []
for name, (f, points) in CASES.items():
    for pt in points:
        x = [mpf(str(v)) for v in pt]
        grad = [mpmath.diff(f, x, tuple(1 if j == i else 0 for j in range(len(x)))) for i in range(len(x))]
        rows.append("\t".join([name, ";".join(fmt(v) for v in x), fmt(f(*x)), ";".join(fmt(g) for g in grad)]))

out_path = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "liquefaction.tsv"
out_path.write_text("name\tinputs\tvalue\tgradient\n" + "\n".join(rows) + "\n")
