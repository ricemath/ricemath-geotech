"""Writes tests/data/wall.tsv. Run: python3 -I tools/oracle/wall.py (needs mpmath).

Written from the mechanics, with no code of the crate. The Coulomb and Mononobe-Okabe coefficients come from a
trial wedge: the force polygon of the weight, the wall reaction (inclined by delta from the normal of the wall
back) and the reaction of the failure plane (inclined by phi) is solved for each failure angle, and the
largest (active) or smallest (passive) wall force is found at 50 digits. The pseudo-static load adds the
horizontal force kh W in the harmful direction (toward the wall for the active case, away from it for
the passive case) and reduces the weight to (1 - kv) W. For positive theta the top of the wall back leans away from the
fill (the fill lies on the sloping back); this is the sign of the equations of the manual. Lateral pressures are integrated with mpmath.quad. Derivatives are numerical
differentiation at 50 digits (mpmath.diff). Each line: name, inputs (`;`), value, gradient (`;`).
"""
from pathlib import Path

import mpmath

mpmath.mp.dps = 60
mpf = mpmath.mpf
sin, cos, tan, sqrt, pi, atan = mpmath.sin, mpmath.cos, mpmath.tan, mpmath.sqrt, mpmath.pi, mpmath.atan


def wedge(phi, delta, beta, theta, kh, kv, passive):
    """Coefficient K with force = K gamma H^2 (1 - kv) / 2, H = 1, from the trial wedge."""
    xt, yt = -sin(theta) / cos(theta), mpf(1)  # top of the wall back for H = 1
    n = (cos(theta), sin(theta))  # normal of the back, into the fill
    t = (-sin(theta), cos(theta))  # up along the back
    sg = -1 if passive else 1

    def force(w):
        u = (cos(w), sin(w))
        m = (-sin(w), cos(w))
        xs = (yt - xt * tan(beta)) / (tan(w) - tan(beta))
        area = abs(xt * xs * tan(w) - yt * xs) / 2
        wx, wy = (kh if passive else -kh) * area, -(1 - kv) * area  # the harmful direction for each case
        # P (n cos d + sg t sin d) + R (m cos f + sg' u sin f) = -W
        a = [[n[0] * cos(delta) + sg * t[0] * sin(delta), m[0] * cos(phi) + sg * u[0] * sin(phi)],
             [n[1] * cos(delta) + sg * t[1] * sin(delta), m[1] * cos(phi) + sg * u[1] * sin(phi)]]
        det = a[0][0] * a[1][1] - a[0][1] * a[1][0]
        if det == 0:
            return mpf(-1), mpf(-1)
        p = (-wx * a[1][1] + wy * a[0][1]) / det
        r = (-wy * a[0][0] + wx * a[1][0]) / det
        return p, r

    def valid(w):
        if tan(w) <= tan(beta):
            return None
        p, r = force(w)
        return p if (p > 0 and r > 0) else None

    with mpmath.workdps(15):  # coarse scan only; the root is found at full precision below
        grid = [pi / 2 * mpf(k) / 600 for k in range(1, 600)]
        pts = [(valid(w), w) for w in grid]
    pts = [(p, w) for p, w in pts if p is not None]
    best = (min if passive else max)(pts)
    w0 = best[1]
    w = mpmath.findroot(lambda x: mpmath.diff(lambda y: force(y)[0], x), w0, tol=mpf(10) ** -45)
    return 2 * force(w)[0] / (1 - kv)


def active(phi, delta, beta, theta, kh=0, kv=0):
    return wedge(phi, delta, beta, theta, kh, kv, False)


def passive(phi, delta, beta, theta, kh=0, kv=0):
    return wedge(phi, delta, beta, theta, kh, kv, True)


def rankine_ka(phi, beta):
    s = sqrt(cos(beta) ** 2 - cos(phi) ** 2)
    return cos(beta) * (cos(beta) - s) / (cos(beta) + s)


def rankine_kp(phi, beta):
    s = sqrt(cos(beta) ** 2 - cos(phi) ** 2)
    return cos(beta) * (cos(beta) + s) / (cos(beta) - s)


def sigma(k, g, c, q, act, z):
    cohesion = 2 * c * sqrt(k)
    return k * (q + g * z) - cohesion if act else k * (q + g * z) + cohesion


def lateral(out, act):
    def f(k, g, h, c, q):
        s = lambda z: sigma(k, g, c, q, act, z)  # noqa: E731
        z0 = (2 * c * sqrt(k) - k * q) / (k * g) if act else mpf(0)
        lo = min(max(z0, mpf(0)), h)
        kept = mpmath.quad(s, [0, h])
        kept_m = mpmath.quad(lambda z: s(z) * (h - z), [0, h])
        cut = mpmath.quad(s, [lo, h]) if lo < h else mpf(0)
        cut_m = mpmath.quad(lambda z: s(z) * (h - z), [lo, h]) if lo < h else mpf(0)
        return {"top": lambda: s(0), "bottom": lambda: s(h), "kept": lambda: kept,
                "arm_kept": lambda: kept_m / kept, "cut": lambda: cut, "arm_cut": lambda: cut_m / cut}[out]()
    return f


def at_rest(phi, ocr):
    return (1 - sin(phi)) * ocr ** sin(phi)


def mo_force(phi, delta, beta, theta, kh, kv, g, h):
    return g * h * h * (1 - kv) * wedge(phi, delta, beta, theta, kh, kv, False) / 2


def q_max(v, b, e):
    e = abs(e)
    return v / b * (1 + 6 * e / b) if e <= b / 6 else 2 * v / (3 * (b / 2 - e))


def q_min(v, b, e):
    e = abs(e)
    return v / b * (1 - 6 * e / b) if e <= b / 6 else mpf(0)


d = pi / 180
CASES = {
    "rankine_ka": (rankine_ka, [(30 * d, 0.0), (30 * d, 10 * d), (35 * d, 20 * d)]),
    "rankine_kp": (rankine_kp, [(30 * d, 0.0), (30 * d, 10 * d), (35 * d, 20 * d)]),
    "rankine_tension_crack_depth": (lambda c, g, k: 2 * c / (g * sqrt(k)), [(10e3, 18e3, 0.333), (25e3, 17e3, 0.5)]),
    "coulomb_ka": (active, [(30 * d, 20 * d, 0.0, 0.0), (30 * d, 0.0, 0.0, 0.0), (32 * d, 15 * d, 10 * d, 10 * d),
                            (35 * d, 20 * d, 0.0, -10 * d)]),
    "coulomb_kp": (passive, [(30 * d, 0.0, 0.0, 0.0), (30 * d, 15 * d, 0.0, 0.0), (32 * d, 10 * d, 10 * d, 10 * d)]),
    "at_rest_coefficient": (at_rest, [(30 * d, 4.0), (35 * d, 1.0), (25 * d, 2.5)]),
    "mononobe_okabe_ka": (lambda *a: active(*a[:4], a[4], a[5]),
                          [(30 * d, 20 * d, 0.0, 0.0, 0.2, 0.0), (30 * d, 15 * d, 5 * d, 5 * d, 0.15, 0.05),
                           (35 * d, 17 * d, 0.0, 0.0, 0.1, -0.05)]),
    "mononobe_okabe_kp": (lambda *a: passive(*a[:4], a[4], a[5]),
                          [(30 * d, 10 * d, 0.0, 0.0, 0.2, 0.0), (35 * d, 15 * d, 0.0, 5 * d, 0.1, 0.05)]),
    "mononobe_okabe_force": (mo_force, [(30 * d, 20 * d, 0.0, 0.0, 0.2, 0.0, 18e3, 5.0),
                                         (32 * d, 15 * d, 5 * d, 5 * d, 0.1, 0.05, 19e3, 4.0)]),
    "overturning_safety_factor": (lambda a, b: a / b, [(300e3, 100e3), (180e3, 60e3)]),
    "sliding_safety_factor": (lambda v, f, c, b, p, h: (v * tan(f) + c * b + p) / h,
                              [(200e3, 25 * d, 5e3, 3.0, 20e3, 60e3), (150e3, 20 * d, 0.0, 2.5, 0.0, 50e3)]),
    "eccentricity": (lambda b, mr, mo, v: b / 2 - (mr - mo) / v, [(3.0, 400e3, 100e3, 200e3), (4.0, 500e3, 150e3, 180e3)]),
    "base_pressure_max": (q_max, [(200e3, 3.0, 0.3), (200e3, 3.0, 0.5), (200e3, 3.0, 0.8), (200e3, 3.0, -0.9)]),
    "base_pressure_min": (q_min, [(200e3, 3.0, 0.3), (200e3, 3.0, 0.8)]),
}
LAT = [(1 / mpf(3), 18e3, 5.0, 0.0, 0.0), (0.4, 17e3, 6.0, 10e3, 5e3), (0.3, 18e3, 3.0, 30e3, 0.0), (0.4, 17e3, 6.0, 10e3, 0.0)]
for act in (True, False):
    for out in ("top", "bottom", "kept", "arm_kept", "cut", "arm_cut"):
        name = f"lateral_{out}_{'active' if act else 'passive'}"
        pts = LAT if act else LAT[:3]
        CASES[name] = (lateral(out, act), pts)


def fmt(x):
    return str(mpmath.nstr(x, 20, min_fixed=1, max_fixed=0))


rows = []
for name, (f, points) in CASES.items():
    for pt in points:
        x = [mpf(v) for v in pt]
        try:
            value = f(*x)
            grad = []
            for i in range(len(x)):
                order = tuple(1 if j == i else 0 for j in range(len(x)))
                grad.append(mpmath.diff(f, x, order))
        except ZeroDivisionError:  # a line of action of a force of 0 is not defined
            continue
        rows.append("\t".join([name, ";".join(fmt(v) for v in x), fmt(value), ";".join(fmt(g) for g in grad)]))

out_path = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "wall.tsv"
out_path.parent.mkdir(exist_ok=True)
out_path.write_text("name\tinputs\tvalue\tgradient\n" + "\n".join(rows) + "\n")
print(f"{out_path}: {len(rows)} lines")
