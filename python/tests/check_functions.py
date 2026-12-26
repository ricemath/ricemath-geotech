"""Checks of the function wrappers, stdlib only. Run by tests/python_functions.rs. Arguments: repo root."""
# pyright: reportAttributeAccessIssue=false, reportOperatorIssue=false, reportArgumentType=false
import contextlib
import ctypes
import math
import os
import struct
import sys

root = sys.argv[1]
sys.path.insert(0, os.path.join(root, "python"))
os.environ.pop("RICEMATH_CONFIG", None)
import pyrmathgeotech as g
from pyrmathgeotech import _native as n
from pyrmathgeotech import functions as f


def bits(x):
    return struct.pack("<d", x)


def direct(name, vals):
    """The C call without the wrapper; the module-level settings when the function has a `_with` form."""
    form = f.FORMS[name]
    out, d = ctypes.c_double(), n.Detail()
    fn = getattr(n.lib, "rm_geotech_" + (form["with"] or name))
    fn.restype = ctypes.c_int32
    lead = [g.settings._ptr] if form["with"] else []
    st = fn(*lead, *[ctypes.c_double(v) for v in vals], ctypes.byref(out), ctypes.byref(d))
    assert st == 0, (name, vals, st)
    return out.value


# 1. replay of the reference files: the wrapper gives the bits of the C call
replayed, exact_checked, names = 0, 0, set()
data = os.path.join(root, "tests", "data")
for fname in sorted(os.listdir(data)):
    with open(os.path.join(data, fname), encoding="utf-8") as fh:
        rows = fh.read().splitlines()
    for row in rows:
        cols = row.split("\t")
        if len(cols) < 3 or cols[0] not in f.FORMS or f.FORMS[cols[0]]["out"] != "double":
            continue
        try:
            vals = [float(x) for x in cols[1].split(";")]
            ref = float(cols[2])
        except ValueError:
            continue
        form = f.FORMS[cols[0]]
        if len(vals) != len(form["args"]):
            continue
        fn = getattr(g, cols[0])
        got = fn(*vals)
        assert isinstance(got, float), cols[0]
        assert bits(got) == bits(direct(cols[0], vals)), (cols[0], vals)
        assert math.isclose(got, ref, rel_tol=1e-9, abs_tol=1e-12), (cols[0], vals, got, ref)
        replayed += 1
        names.add(cols[0])
        # 2. an exact input (std_dev 0) gives the plain value
        if form["u"]:
            r = fn(*[g.Uncertain(v) for v in vals])
            assert isinstance(r, g.Uncertain) and bits(r.value) == bits(got) and r.std_dev == 0.0, cols[0]
            exact_checked += 1
assert replayed >= 40 and exact_checked >= 30, (replayed, exact_checked)

# 3. one invalid input for each function (not a number)
count = 0
for name, form in f.FORMS.items():
    try:
        getattr(g, name)(*[float("nan")] * len(form["args"]))
    except g.CalculationError as e:
        assert isinstance(e, ValueError) and e.kind in ("NotFinite", "OutOfRange"), (name, e.kind)
        count += 1
        continue
    raise AssertionError(f"{name}: no error for nan")
bad = [
    lambda: g.layered_vertical_stress([float("nan")], [1.0], 1.0, 1.0),
    lambda: g.equivalent_permeability([1.0], [-1.0]),
    lambda: g.rankine_lateral_force(float("nan"), 1.0, 1.0, 0.0, 0.0, True),
    lambda: g.retaining_wall_stability([g.WallForce(float("nan"), 0, 0, 0)], 1.0, 0.5, 0.0, 0.0),
    lambda: g.terzaghi_bearing_capacity(0.0, 0.0, 1.0, float("nan"), 0.5),
    lambda: g.magnitude_scaling_factor_set(7.5, "no_such_key"),
    lambda: g.pile_total_capacity([float("nan")], 1.0),
    lambda: g.fellenius_slices([g.Slice(float("nan"), 1, 0.1, 0, 0, 0.5)]),
    lambda: g.bishop_simplified_slices([g.Slice(float("nan"), 1, 0.1, 0, 0, 0.5)]),
    lambda: g.circle_slices(float("nan"), 0.5, 2.0, 8.0, 8.0, -2.0, 6.0, 1.0, 0.0, 0.5, 0.0, 4),
]
for call in bad:
    try:
        call()
    except g.RicemathError:
        count += 1
        continue
    raise AssertionError("no error")
assert count == len(f.FORMS) + len(bad)

# 4. correlation, enums, calibrations, settings=
a, b = g.Uncertain(0.5, 0.01), g.Uncertain(0.1, 0.01)
plain = g.rankine_ka(a, b)
ident = g.rankine_ka(a, b, correlation=[[1, 0], [0, 1]])
assert math.isclose(plain.std_dev, ident.std_dev, rel_tol=1e-12) and len(ident.gradient) == 2
assert g.rankine_ka(a, b, correlation=[[1, 0.9], [0.9, 1]]).std_dev != ident.std_dev
with contextlib.suppress(ValueError):
    g.rankine_ka(a, b, correlation=[[1]])
    raise AssertionError("bad matrix")
with contextlib.suppress(TypeError):
    g.rankine_ka(0.5, 0.1, correlation=[[1, 0], [0, 1]])
    raise AssertionError("correlation with plain numbers")
assert g.Shape.SQUARE == 1 and g.Shape["CIRCULAR"].value == 2
cal = g.calibrations()
assert cal and all(isinstance(k, str) and v for k, v in cal.items())
lo = g.Settings()
lo.unit_weight_water = 9000.0
assert g.unit_weight_saturated(2.65, 0.6, settings=lo) < g.unit_weight_saturated(2.65, 0.6)
assert g.unit_weight_saturated(2.65, 0.6) == g.unit_weight_saturated(2.65, 0.6, settings=g.Settings())
t = g.terzaghi_bearing_capacity(0.0, 18000.0, 18000.0, 2.0, 0.5235987755982988, g.Shape.SQUARE)
assert t.q_ult > 0 and t.nq > 1
tu = g.terzaghi_bearing_capacity(0.0, 18000.0, 18000.0, 2.0, g.Uncertain(0.5235987755982988, 0.0), g.Shape.SQUARE)
assert bits(tu.value) == bits(t.q_ult) and tu.std_dev == 0.0
wrapped = len(f.FORMS) + 10
assert wrapped >= 80, wrapped
print("PYTHON-FUNCTIONS-OK", replayed, exact_checked, count, wrapped)
