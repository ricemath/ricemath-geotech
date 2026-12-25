"""Checks of describe() and the _batch calls, stdlib only. Run by tests/python_describe_batch.rs.

Argument: repo root.
"""
# pyright: reportAttributeAccessIssue=false, reportArgumentType=false, reportCallIssue=false
import array
from itertools import starmap
import os
import sys

root = sys.argv[1]
sys.path.insert(0, os.path.join(root, "python"))
os.environ.pop("RICEMATH_CONFIG", None)
import pyrmathgeotech as g

# describe(): default, file with line, environment variable, program
s = g.Settings()
d = s.describe(as_dict=True)
assert d["unit_weight_water"]["origin"] == "default"
assert d["unit_weight_water"]["unit"] == "N/m^3" and d["unit_weight_water"]["std_dev"] == 0
assert "CGPM" in d["unit_weight_water"]["citation"]
assert d["constants.speed_of_light"]["unit"] == "m s^-1" and "CODATA" in d["constants.speed_of_light"]["citation"]
assert d["constants.gravitational_constant"]["std_dev"] > 0
s.apply_yaml("geotech:\n  constants:\n    speed_of_light: 3e8\n  unit_weight_water: 9810\n", source="x.yml")
d = s.describe(as_dict=True)
assert d["constants.speed_of_light"]["origin"] == "file x.yml, line 3", d["constants.speed_of_light"]
assert d["unit_weight_water"]["origin"] == "file x.yml, line 4" and d["unit_weight_water"]["value"] == 9810
s.apply_environ({"RICEMATH_GEOTECH_LOCAL_SHEAR_FRACTION": "0.5"})
assert s.describe(as_dict=True)["local_shear_fraction"]["origin"] == \
    "environment variable RICEMATH_GEOTECH_LOCAL_SHEAR_FRACTION"
setattr(s, "equivalent_stress_fraction", 0.7)
s.set("constants.speed_of_light", (2.9e8, 1e5))
d = s.describe(as_dict=True)
assert d["equivalent_stress_fraction"]["origin"] == "program"
assert d["constants.speed_of_light"]["origin"] == "program" and d["constants.speed_of_light"]["std_dev"] == 1e5
assert s.copy().describe(as_dict=True) == d
assert g.Settings().describe(as_dict=True)["unit_weight_water"]["origin"] == "default"
text = s.describe()
assert isinstance(text, str) and "unit_weight_water = 9810.0 [N/m^3]" in text and "from: program" in text
try:
    s.apply_yaml("geotech:\n  unit_weight_water: -1\n", source="bad.yml")
    raise SystemExit("no error")
except g.ConfigError:
    assert s.describe(as_dict=True)["unit_weight_water"]["origin"] == "file x.yml, line 4"

# batch: list, array, buffer, same result as the scalar call
sg, ev = [2.65, 2.7, 2.6], [0.6, 0.7, 0.5]
want = list(starmap(g.unit_weight_dry, zip(sg, ev)))
for cols in ((sg, ev), (array.array("d", sg), array.array("d", ev)),
             (array.array("f", [2.5]), memoryview(array.array("d", [0.5]))), (tuple(sg), tuple(ev))):
    out = g.unit_weight_dry_batch(*cols)
    assert isinstance(out, array.array) and out.typecode == "d" and len(out) == len(cols[0])
assert list(g.unit_weight_dry_batch(sg, ev)) == want
assert g.unit_weight_dry_batch([], []) == array.array("d")
custom = g.Settings()
setattr(custom, "unit_weight_water", 9810.0)
assert g.unit_weight_dry_batch(sg, ev, settings=custom)[0] == g.unit_weight_dry(2.65, 0.6, settings=custom)
for name in (n for n in g.__all__ if n.endswith("_batch")):
    assert callable(getattr(g, name))
assert len([n for n in g.__all__ if n.endswith("_batch")]) == 7
# errors
for bad, exc in (((g.void_ratio_from_porosity_batch, [0.2, 1.5]), g.CalculationError),
                 ((g.darcy_velocity_batch, [1.0], [1.0, 2.0]), ValueError),
                 ((g.darcy_velocity_batch, [1.0]), TypeError),
                 ((g.darcy_velocity_batch, "ab", [1.0]), TypeError),
                 ((g.darcy_velocity_batch, [float("nan")], [1.0]), g.CalculationError)):
    try:
        bad[0](*bad[1:])
        raise SystemExit(f"no error: {bad}")
    except exc as e:
        if exc is g.CalculationError:
            assert e.index == (1 if bad[1][0] == 0.2 else 0)
print("PYTHON-DESCRIBE-BATCH-OK")
