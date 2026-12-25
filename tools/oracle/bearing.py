"""Writes tests/data/bearing.tsv. Run: python3 -I tools/oracle/bearing.py (needs mpmath).

Written from the equations of UFC 3-220-20 (Eq. 5-15 to 5-21, Tables 5-2, 5-5, 5-6, 5-7, 5-8), with no code of the
crate. The Terzaghi N-gamma nodes are read from spec/calibrations/shipped.tsv. Each line: case name, the
inputs (`;` between), the value, the partial derivatives with respect to the inputs (`;` between). Derivatives
are numerical differentiation of the formula at 50 digits (mpmath.diff). Nq of Meyerhof and Hansen is written
as Kp exp(pi tan phi) with Kp = tan^2(pi/4 + phi/2); Nc as (Nq - 1) cot(phi) for phi > 0 and pi + 2 at 0.
"""
import operator
from pathlib import Path

import mpmath

mpmath.workdps(50).__enter__()
mpf, pi = mpmath.mpf, mpmath.pi
exp, tan, sin, cos, atan, sqrt, log = mpmath.exp, mpmath.tan, mpmath.sin, mpmath.cos, mpmath.atan, mpmath.sqrt, mpmath.log
ROOT = Path(__file__).resolve().parent.parent.parent

NODES = {}
for line in (ROOT / "spec/calibrations/shipped.tsv").read_text().splitlines()[1:]:
    f = line.split("\t")
    if f[0] == "ufc_table_5_2" and f[1].startswith("ng_terzaghi."):
        NODES[int(f[1].split(".")[1])] = mpf(f[2])
DEG = sorted(NODES)


def ng_terzaghi(phi):
    d = phi * 180 / pi
    i = 0
    while i + 2 < len(DEG) and d >= DEG[i + 1]:
        i += 1
    d0, d1, g0, g1 = DEG[i], DEG[i + 1], NODES[DEG[i]], NODES[DEG[i + 1]]
    t = (d - d0) / (d1 - d0)
    if g0 == 0:
        return g1 * t
    return exp(log(g0) + t * (log(g1) - log(g0)))


def nq_mh(phi):
    return tan(pi / 4 + phi / 2) ** 2 * exp(pi * tan(phi))


def nc_mh(phi):
    return pi + 2 if phi == 0 else (nq_mh(phi) - 1) / tan(phi)


def total(c, q, g, b, n, p):
    return c * n[0] * p[0] + q * n[1] * p[1] + g * b * n[2] * p[2] / 2


def terzaghi(shape, local):
    def f(c, q, g, b, phi):
        fl = mpf(2) / 3
        if local:
            c, phi = fl * c, atan(fl * tan(phi))
        nq = exp(2 * (3 * pi / 4 - phi / 2) * tan(phi)) / (2 * cos(pi / 4 + phi / 2) ** 2)
        nc = 3 * pi / 2 + 1 if phi == 0 else (nq - 1) / tan(phi)
        sc, sg = {"strip": (1, 1), "square": (mpf(13) / 10, mpf(8) / 10), "circle": (mpf(13) / 10, mpf(6) / 10)}[shape]
        return total(c, q, g, b, (nc, nq, ng_terzaghi(phi)), (sc, 1, sg))
    return f


def meyerhof(c, q, g, b, l, df, phi, th):
    k, br, inc = df / b, (0 if l == mpmath.inf else b / l), th > 0
    ic = (1 - 2 * th / pi) ** 2
    if phi == 0:
        n = (pi + 2, 1, 0)
        sc, sq, sg, dc, dq, dg, ig = 1 + mpf(1) / 5 * br, 1, 1, 1 + mpf(1) / 5 * k, 1, 1, 1
    else:
        kp = tan(pi / 4 + phi / 2) ** 2
        nq = nq_mh(phi)
        n = (nc_mh(phi), nq, (nq - 1) * tan(mpf(14) / 10 * phi))
        sc, sq = 1 + mpf(1) / 5 * br * kp, 1 + mpf(1) / 10 * br * kp
        sg = sq
        dc, dq = 1 + mpf(1) / 5 * k * sqrt(kp), 1 + mpf(1) / 10 * k * sqrt(kp)
        dg = dq
        ig = (1 - th / phi) ** 2
    if inc:
        return total(c, q, g, b, n, (dc * ic, dq * ic, dg * ig))
    return total(c, q, g, b, n, (sc * dc, sq * dq, sg * dg))


def hansen(c, q, g, b, l, df, phi, v, h, ca, eta, beta):
    strip = l == mpmath.inf
    area, br = (b, 0) if strip else (b * l, b / l)
    k = df / b if df / b < 1 else atan(df / b)
    if phi == 0:
        ic = mpf(1) / 2 - mpf(1) / 2 * sqrt(1 - h / (area * ca)) if h > 0 else 0
        sc = mpf(1) / 5 * (ic if h > 0 else 1) * br
        dc = mpf(2) / 5 * k
        psi = 1 + sc + dc - ic - eta / (pi / 2 + 1) - beta / (pi / 2 + 1)
        return c * (pi + 2) * psi + q
    nq, nc = nq_mh(phi), nc_mh(phi)
    ng = mpf(3) / 2 * (nq - 1) * tan(phi)
    den = v + area * ca / tan(phi)
    iq = (1 - h / 2 / den) ** 5
    ig = (1 - (mpf(7) / 10 - eta / (mpf(5) / 2 * pi)) * h / den) ** 5
    ic = (iq * nq - 1) / (nq - 1)
    sc = 1 + br * nq / nc * cos(phi) * ic
    sq = 1 + sin(phi) * br * iq
    sg = max(mpf(6) / 10, 1 - mpf(4) / 10 * br * ig)
    dc = 1 + k * (1 - sin(phi)) ** 2 * nq / nc
    dq = 1 + 2 * k * tan(phi) * (1 - sin(phi)) ** 2
    bq, bg = exp(-2 * eta * tan(phi)), exp(-mpf(27) / 10 * eta * tan(phi))
    gq = (1 - tan(beta) / 2) ** 5
    return total(c, q, g, b, (nc, nq, ng), (sc * dc * ic, sq * dq * iq * bq * gq, sg * ig * bg * gq))


GW = mpf(980665) / 100


def gw(which):
    def f(gamma, gsat, df, b, dw):
        gp = gsat - GW
        if dw <= df:
            out = (gamma * dw + gp * (df - dw), gp)
        elif dw < df + b:
            out = (gamma * df, gp + (dw - df) / b * (gamma - gp))
        else:
            out = (gamma * df, gamma)
        return out[which]
    return f


R = mpmath.radians
CASES = {
    "terzaghi_strip": (terzaghi("strip", False), [(0, 18e3, 18e3, 2, R(30)), (10e3, 20e3, 17e3, 1.5, R(25)), (25e3, 0, 18e3, 3, R(0)), (5e3, 10e3, 19e3, 2, R(41.5))]),
    "terzaghi_square_local": (terzaghi("square", True), [(10e3, 15e3, 18e3, 2, R(32)), (0, 20e3, 18e3, 1, R(20))]),
    "terzaghi_circle": (terzaghi("circle", False), [(5e3, 20e3, 18e3, 2.5, R(10.5)), (0, 18e3, 18e3, 2, R(30))]),
    "meyerhof": (meyerhof, [(0, 18e3, 18e3, 2, 2, 0, R(30), 0), (0, 18e3, 18e3, 2, mpmath.inf, 0, R(30), 0), (10e3, 20e3, 18e3, 2, 4, 1.5, R(30), 0),
                            (10e3, 20e3, 18e3, 2, 4, 1.5, R(30), R(10)), (50e3, 10e3, 18e3, 1.5, 3, 1, 0, 0),
                            (50e3, 10e3, 18e3, 1.5, 3, 1, 0, R(10)), (3e3, 20e3, 17e3, 2, 2.5, 0.8, R(5), 0)]),
    "hansen": (hansen, [(0, 18e3, 18e3, 2, mpmath.inf, 0, R(30), 1, 0, 0, 0, 0),
                        (4e3, 18e3, 18e3, 2, mpmath.inf, 1, R(30), 5e5, 8e4, 0, 0, 0),
                        (10e3, 20e3, 18e3, 2, 3, 1, R(28), 1e6, 0, 0, 0, 0),
                        (10e3, 20e3, 18e3, 2, 3, 1, R(28), 1e6, 1.5e5, 2e3, R(5), R(10)),
                        (5e3, 30e3, 18e3, 2, 2, 3, R(35), 8e5, 1e5, 0, R(3), 0),
                        (50e3, 10e3, 18e3, 2, 6, 0.5, 0, 1e6, 0, 0, 0, 0),
                        (50e3, 10e3, 18e3, 2, 6, 0.5, 0, 1e6, 3e4, 20e3, R(4), R(8)),
                        (50e3, 10e3, 18e3, 2, 6, 2.5, 0, 1e6, 0, 0, 0, 0)]),
    "general": (lambda c, q, g, b, nc, nq, ng, pc, pq, pg: total(c, q, g, b, (nc, nq, ng), (pc, pq, pg)),
                [(10e3, 20e3, 18e3, 2, 30, 18, 15, 1.1, 1.2, 0.9), (0, 18e3, 18e3, 2, 30, 18.4, 22.4, 1, 1, 1)]),
    "groundwater_surcharge": (gw(0), [(18e3, 20e3, 2, 1.5, 1), (18e3, 20e3, 2, 1.5, 3), (18e3, 20e3, 2, 1.5, 9)]),
    "groundwater_weight": (gw(1), [(18e3, 20e3, 2, 1.5, 1), (18e3, 20e3, 2, 1.5, 3), (18e3, 20e3, 2, 1.5, 9)]),
    "gross_factor_of_safety": (operator.truediv, [(600e3, 200e3), (450e3, 120e3)]),
    "net_factor_of_safety": (lambda qu, qa, q0: (qu - q0) / (qa - q0), [(600e3, 200e3, 36e3), (450e3, 120e3, 18e3)]),
    "effective_footing_b": (lambda b, l, eb, el: b - 2 * eb, [(2, 3, 0.2, 0.1)]),
    "effective_footing_l": (lambda b, l, eb, el: l - 2 * el, [(2, 3, 0.2, 0.1)]),
}

SWITCH = {"meyerhof": (6, 7), "hansen": (6, 8)}
lines = []
for name, (fn, points) in CASES.items():
    for pt in points:
        x = [mpf(v) for v in pt]
        val = fn(*x)
        grad = []
        for i in range(len(x)):
            if x[i] == mpmath.inf:
                grad.append("0")
                continue

            def one(t, i=i, x=x, fn=fn):
                y = x.copy()
                y[i] = t
                return fn(*y)
            # at the exact switch value of a branch (phi = 0, theta = 0, H = 0) the derivative is not compared
            if x[i] == 0 and i in SWITCH.get(name, ()):
                grad.append("nan")
                continue
            # N-gamma of Terzaghi has a corner at each node of Table 5-2: no single derivative there
            if name.startswith("terzaghi") and i == 4 and x[i] > 0 and any(abs(x[i] * 180 / pi - d) < 1e-9 for d in DEG):
                grad.append("nan")
                continue
            direction = 1 if x[i] == 0 else 0
            grad.append(str(mpmath.nstr(mpmath.diff(one, x[i], h=mpf(10) ** -20, direction=direction), 17)))
        lines.append("\t".join([name, ";".join(("inf" if v == mpmath.inf else str(mpmath.nstr(v, 17))) for v in x), str(mpmath.nstr(val, 17)),
                                ";".join(grad)]))
out = ROOT / "tests/data/bearing.tsv"
out.write_text("\n".join(lines) + "\n")
print(len(lines), "lines")
