"""Writes tests/data/settlement.tsv. Run: python3 -I tools/oracle/settlement.py (needs mpmath).

Written from the equations of the task text, with no code of the crate. Each line: function name, the inputs
(`;` between), the value and the partial derivatives with respect to the inputs (`;` between). Derivatives are
numerical differentiation of the formula at 30 digits or more (mpmath.diff), not a formula of the crate.
The disc stress away from the centre is integrated over the angle seen from the field point (the crate
integrates over the angle of the boundary point); the series of the degree of consolidation is summed
directly. The line `hand_error` holds the largest difference between the hand form and the series.
"""
from pathlib import Path

import mpmath

mpmath.mp.dps = 40
mpf, pi, sqrt, atan2, log, log10 = mpmath.mpf, mpmath.pi, mpmath.sqrt, mpmath.atan2, mpmath.log, mpmath.log10
sin, cos, exp = mpmath.sin, mpmath.cos, mpmath.exp


def point(p, r, z):
    return 3 * p * z**3 / (2 * pi * (r**2 + z**2) ** mpf("2.5"))


def line(q, x, z):
    return 2 * q * z**3 / (pi * (x**2 + z**2) ** 2)


def strip(q, x, z, b):
    t1, t2 = atan2(x + b / 2, z), atan2(x - b / 2, z)
    al, de = t1 - t2, t2
    return q / pi * (al + sin(al) * cos(al + 2 * de))


def circle(q, z, a):
    return q * (1 - (1 + (a / z) ** 2) ** mpf("-1.5"))


def circle_at(q, z, r, a):
    def g(rho):
        return z**3 / (rho**2 + z**2) ** mpf("1.5")

    if r < a:
        f = mpmath.quad(lambda th: 1 - g(-r * cos(th) + sqrt(a**2 - r**2 * sin(th) ** 2)), [0, pi, 2 * pi])
    elif r == a:
        f = mpmath.quad(lambda th: 1 - g(-2 * a * cos(th)), [-pi / 2, 0, pi / 2])
    else:
        tm = mpmath.asin(a / r)

        def w(th):
            s = sqrt(max(a**2 - r**2 * sin(th) ** 2, 0))
            return g(r * cos(th) - s) - g(r * cos(th) + s)

        f = mpmath.quad(w, [-tm, 0, tm])
    return q * f / (2 * pi)


def corner(b, l, z):
    m, n = b / z, l / z
    v = m * m + n * n + 1
    return (2 * m * n * sqrt(v) / (v + m * m * n * n) * (v + 1) / v + atan2(2 * m * n * sqrt(v), v - m * m * n * n)) / (4 * pi)


def sg(u):
    return 1 if u > 0 else (-1 if u < 0 else 0)


def sc(u, v, z):
    return sg(u) * sg(v) * corner(abs(u), abs(v), z)


def rect_corner(q, b, l, z):
    return q * corner(b, l, z)


def rect(q, b, l, x, y, z):
    return q * (sc(b - x, l - y, z) + sc(x, l - y, z) + sc(b - x, y, z) + sc(x, y, z))


def primary(h, e0, cc, cr, s0, ds, pc):
    sf = s0 + ds
    if sf <= pc:
        return h / (1 + e0) * cr * log10(sf / s0)
    return h / (1 + e0) * (cr * log10(pc / s0) + cc * log10(sf / pc))


def tfac(cv, t, h):
    return cv * t / h**2


def series(t):
    return 1 - mpmath.fsum(2 / ((2 * k + 1) * pi / 2) ** 2 * exp(-(((2 * k + 1) * pi / 2) ** 2) * t) for k in range(1200))


def series_z(zh, t):
    return 1 - mpmath.fsum(2 / ((2 * k + 1) * pi / 2) * sin((2 * k + 1) * pi / 2 * zh) * exp(-(((2 * k + 1) * pi / 2) ** 2) * t)
                           for k in range(1200))


def inverse(u):
    u = mpf(u)
    start = u**2 * pi / 4 if u < mpf('0.6') else -log((1 - u) * pi**2 / 8) / (pi**2 / 4)
    return mpmath.findroot(lambda t: series(t) - u, start)


def hand(t):
    if t <= mpf("0.36") * pi / 4:
        return sqrt(4 * t / pi)
    return 1 - 10 ** ((mpf("1.781") - t) / mpf("0.933") - 2)


def immediate(q, b, es, nu, inf):
    return q * b * (1 - nu**2) * inf / es


def cif(m):
    return (m * log((1 + sqrt(1 + m * m)) / m) + log(m + sqrt(1 + m * m))) / pi


def secondary(ca, ep, h, t1, t2):
    return ca * h / (1 + ep) * log10(t2 / t1)


CASES = {
    "point_load_stress": (point, [(1000, 0.5, 1.5), (250, 0, 2), (3e3, 2, 0.7)]),
    "line_load_stress": (line, [(1000, 0.5, 1.5), (250, 0, 2), (3e3, -2, 0.7)]),
    "strip_load_stress": (strip, [(100e3, 0, 1, 2), (100e3, 1, 1, 2), (100e3, 3, 0.5, 2), (50e3, -0.3, 4, 1.5), (80e3, 2.5, 2, 1)]),
    "circular_load_stress": (circle, [(100e3, 1, 1), (50e3, 2.5, 1.5), (10e3, 0.5, 2)]),
    "circular_load_stress_at": (circle_at, [(100e3, 1, 0.5, 1), (100e3, 1, 1, 1), (100e3, 1, 2, 1), (50e3, 0.5, 1.5, 1),
                                            (50e3, 2, 0.7, 1.5), (50e3, 0.1, 0.9, 1), (50e3, 0.02, 3, 1), (1e4, 0.05, 1, 1)]),
    "rectangular_corner_stress": (rect_corner, [(100e3, 1, 1, 1), (100e3, 3, 3, 1), (100e3, 2, 5, 1.5), (50e3, 0.5, 4, 2), (1, 40, 40, 1)]),
    "rectangular_load_stress": (rect, [(100e3, 4, 6, 2, 3, 2), (100e3, 4, 6, 0, 0, 2), (100e3, 4, 6, 5, 3, 2), (100e3, 4, 6, 6, 8, 1.5),
                                       (100e3, 4, 6, -1, 7, 3), (100e3, 2, 2, 1, 1, 1)]),
    "primary_consolidation_settlement": (primary, [(4, 0.8, 0.3, 0.05, 100e3, 100e3, 150e3), (4, 0.8, 0.3, 0.05, 100e3, 30e3, 150e3),
                                                   (3, 1.1, 0.4, 0.06, 80e3, 120e3, 80e3), (2, 0.6, 0.2, 0.04, 60e3, 90e3, 100e3)]),
    "consolidation_time_factor": (tfac, [(2e-7, 1e7, 2), (1e-6, 3e6, 5)]),
    "degree_of_consolidation": (series, [(0.197,), (0.848,), (0.001,), (0.05,), (0.1999,), (0.2,), (0.5,), (1.5,), (4,)]),
    "time_factor_from_degree": (inverse, [(0.5,), (0.9,), (0.1,), (0.99,), (0.6,)]),
    "degree_of_consolidation_at_depth": (series_z, [(1, 0.1), (0.5, 0.3), (1.5, 0.05), (2, 0.5), (1, 1.2), (0.25, 0.02)]),
    "degree_of_consolidation_hand": (hand, [(0.1,), (0.25,), (0.5,), (0.848,), (1.5,)]),
    "immediate_elastic_settlement": (immediate, [(100e3, 2, 10e6, 0.3, 0.56), (50e3, 3, 25e6, 0.45, 0.8)]),
    "corner_influence_factor": (cif, [(1,), (2,), (0.5,), (10,)]),
    "secondary_compression_settlement": (secondary, [(0.02, 1.0, 4, 1, 100), (0.01, 0.7, 2.5, 3, 40)]),
}


def fmt(x):
    return str(mpmath.nstr(x, 20, min_fixed=1, max_fixed=0))


rows = []
for name, (f, points) in CASES.items():
    for pt in points:
        x = [mpf(v) for v in pt]
        n = len(x)
        mpmath.mp.dps = 30 if name in ("circular_load_stress_at",) else 40
        value = f(*x)
        grad = []
        for i in range(n):
            order = tuple(1 if j == i else 0 for j in range(n))
            if name == "time_factor_from_degree":
                grad.append(1 / mpmath.diff(series, inverse(x[0])))
                continue
            grad.append(mpmath.diff(f, x, order, h=mpf("1e-8")) if name == "circular_load_stress_at" else mpmath.diff(f, x, order))
        mpmath.mp.dps = 40
        rows.append("\t".join([name, ";".join(fmt(v) for v in x), fmt(value), ";".join(fmt(g) for g in grad)]))

mpmath.mp.dps = 20
worst = max(abs(hand(mpf(i) / 1000) - series(mpf(i) / 1000)) for i in range(1, 4000, 3))
rows.append("\t".join(["hand_error", "0", fmt(worst), "0"]))
out = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "settlement.tsv"
out.parent.mkdir(exist_ok=True)
out.write_text("name\tinputs\tvalue\tgradient\n" + "\n".join(rows) + "\n")
print(f"{out}: {len(rows)} lines")
