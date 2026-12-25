"""Writes tests/fixtures/exact_numbers.tsv. Run: python3 -I tools/oracle/exact_numbers.py (needs mpmath).

Columns (tab): id, numerator, denominator, the 16 hexadecimal digits of the f64 nearest to the value.
A line of a constant that is computed from its definition has `-` for numerator and denominator.
"""
import struct
from fractions import Fraction
from pathlib import Path

import mpmath

mpmath.mp.prec = 200  # about 60 digits


def bits(x):
    return struct.pack(">d", x).hex()


FRACTIONS = [
    (1, 3), (2, 3), (-1, 5), (1, 10), (4, 405), (743, 336), (46, 25515),
    (9007199254740992, 1), (1, 9007199254740992), (9007199254740991, 9007199254740992),
    (8999999999999999, 9007199254740991), (123456789012345, 987654321098765),
    (-7081747, 9007199254740881), (9007199254740881, 6005),
]

rows = [f"{n}/{d}\t{n}\t{d}\t{bits(float(Fraction(n, d)))}" for n, d in FRACTIONS]

# stefan_boltzmann_constant = 2 pi^5 k^4 / (15 h^3 c^2), from the exact values of spec/constants.tsv
k = mpmath.mpf("1.380649e-23")
h = mpmath.mpf("6.62607015e-34")
c = mpmath.mpf(299792458)
sigma = 2 * mpmath.pi**5 * k**4 / (15 * h**3 * c**2)
rows.append(f"stefan_boltzmann_constant\t-\t-\t{bits(float(sigma))}")

out = Path(__file__).resolve().parent.parent.parent / "tests" / "fixtures" / "exact_numbers.tsv"
out.write_text("id\tnum\tden\tbits\n" + "\n".join(rows) + "\n")
print(f"{out}: {len(rows)} lines; sigma = {mpmath.nstr(sigma, 25)}")
