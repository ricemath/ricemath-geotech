"""Writes tests/data/slices.tsv. Run: python3 -I tools/oracle/slices.py (needs mpmath).

Written from the definitions of the ordinary method and of the simplified Bishop method, with no code of the
crate. Bishop's F is the root of F = sum((c b + (W - u b) tan phi)/m_a)/sum(W sin a) found with findroot at
50 digits; derivatives are numerical differentiation at 50 digits. A slice is (W, b, a, u, c, phi).
Rows: name, flat inputs (`;`, 6 per slice), value, flat gradient (`;`). The rows `circle_*` cut a circle
under a straight slope (inputs: height, beta, xc, yc, R, x_left, x_right, gamma, c, phi, ru, n) and have
no gradient.
"""
from pathlib import Path

import mpmath

mpmath.workdps(50).__enter__()
mpf = mpmath.mpf
sin, cos, tan = mpmath.sin, mpmath.cos, mpmath.tan


def fell(*v):
    num = den = 0
    for i in range(0, len(v), 6):
        w, b, a, u, c, p = v[i:i + 6]
        l = b / cos(a)
        num += c * l + (w * cos(a) - u * l) * tan(p)
        den += w * sin(a)
    return num / den


def bish(*v):
    def g(f):
        num = den = 0
        for i in range(0, len(v), 6):
            w, b, a, u, c, p = v[i:i + 6]
            num += (c * b + (w - u * b) * tan(p)) / (cos(a) + sin(a) * tan(p) / f)
            den += w * sin(a)
        return num / den - f
    return mpmath.findroot(g, mpf(1.2), tol=mpf(10) ** -40)


def circle(height, beta, xc, yc, r, xl, xr, gamma, c, p, ru, n):
    n = int(n)
    out = []
    width = (xr - xl) / n
    toe = height / tan(beta)
    for i in range(n):
        xm = xl + width * (i + mpf(1) / 2)
        dx = xc - xm
        ground = height if xm <= 0 else (0 if xm >= toe else height - xm * tan(beta))
        h = ground - (yc - mpmath.sqrt(r * r - dx * dx))
        out += [gamma * h * width, width, mpmath.asin(dx / r), ru * gamma * h, c, p]
    return out


def circle_fell(*a):
    return fell(*circle(*a))


def circle_bish(*a):
    return bish(*circle(*a))


d = mpmath.radians
S1 = [100, 1, 0.4, 0, 0, 0.5]
S3 = [50e3, 2, d(40), 5e3, 4e3, d(28), 80e3, 2, d(25), 12e3, 4e3, d(28), 60e3, 2, d(8), 9e3, 6e3, d(30)]
S4 = [30e3, 1.5, d(50), 0, 10e3, d(20), 70e3, 1.5, d(30), 8e3, 10e3, d(20),
      90e3, 1.5, d(12), 15e3, 3e3, d(32), 40e3, 1.5, d(-10), 4e3, 3e3, d(32)]
CIRCLE = [5, d(35), 3, 9, 9.5, -1, 7, 18e3, 5e3, d(25), 0.2, 12]
CASES = {
    "fellenius_slices": (fell, [S1, S3, S4], True),
    "bishop_simplified_slices": (bish, [S1, S3, S4], True),
    "circle_fellenius": (circle_fell, [CIRCLE], False),
    "circle_bishop": (circle_bish, [CIRCLE], False),
}


def fmt(x):
    return str(mpmath.nstr(x, 20, min_fixed=1, max_fixed=0))


rows = []
for name, (f, points, with_grad) in CASES.items():
    for pt in points:
        x = [mpf(v) for v in pt]
        grad = ""
        if with_grad:
            grad = ";".join(fmt(mpmath.diff(f, x, tuple(1 if j == i else 0 for j in range(len(x)))))
                            for i in range(len(x)))
        rows.append("\t".join([name, ";".join(fmt(v) for v in x), fmt(f(*x)), grad]))

out_path = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "slices.tsv"
out_path.write_text("name\tinputs\tvalue\tgradient\n" + "\n".join(rows) + "\n")
print(f"{out_path}: {len(rows)} lines")
