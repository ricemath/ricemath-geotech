"""Checks of the package, stdlib only. Run by tests/python_package.rs. Arguments: repo root."""
# pyright: reportAttributeAccessIssue=false, reportOperatorIssue=false, reportArgumentType=false
import os
import subprocess
import sys
import tempfile
import threading
from contextlib import suppress
from fractions import Fraction
from pathlib import Path

root = sys.argv[1]
sys.path.insert(0, os.path.join(root, "python"))
os.environ.pop("RICEMATH_CONFIG", None)
import pyrmathgeotech as g
from pyrmathgeotech import ConfigError, Settings, load_env_file


def unescape(s):
    return s.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t")


# 1. each case of spec/config_cases.tsv
count = 0
with open(os.path.join(root, "spec", "config_cases.tsv"), encoding="utf-8") as f:
    for row in f:
        if row.startswith("#") or not row.strip():
            continue
        cid, form, text, expect, checks = (row.rstrip("\n").split("\t") + [""])[:5]
        text, s = unescape(text), Settings()
        words = expect.split()
        try:
            n = s.apply_yaml(text) if form == "yaml" else s.apply_env_text(text)
            assert words[0] == "ok" and n == int(words[1]), (cid, expect, n)
        except ConfigError as e:
            assert isinstance(e, ValueError)
            assert words[0] == "error" and e.kind == words[1] and e.line == int(words[2]), \
                (cid, expect, e.kind, e.line)
        for pair in filter(None, checks.split(";")):
            key, rest = pair.split("=")
            value, sd = rest.split()
            got = s.get(key)
            assert (got.value, got.std_dev) == (float(value), float(sd)), (cid, key, got)
        count += 1
assert count >= 41, count

# 2. Fraction stays exact, attributes, yaml round trip, fingerprint, copy
s = Settings()
s.local_shear_fraction = Fraction(1, 3)
assert s.local_shear_fraction == 1 / 3
s.unit_weight_water = (9800.0, 5.0)
assert s.unit_weight_water == (9800.0, 5.0)
s.set("constants", "codata2022")
assert s.get("constants.speed_of_light").value == 299792458\
    and s.get("constants.gravitational_constant").std_dev > 0
c = s.copy()
assert c == s and c.fingerprint() == s.fingerprint() and c.fingerprint() != Settings().fingerprint()
s.validate()  # a valid set passes; the C status is checked by the wrapper
assert Settings().apply_yaml(s.yaml()) > 0
with suppress(AttributeError):
    setattr(s, "nonsense", 1)  # noqa: B010
    raise SystemExit("wrong key accepted")
try:
    s.set("constants.gravity", 1)
    raise SystemExit("wrong key accepted")
except ConfigError as e:
    assert e.kind == "UnknownKey"

# 3. order of the sources: defaults, file, environment, program, call argument
with tempfile.TemporaryDirectory() as tmp:
    yml = os.path.join(tmp, "ricemath.yml")
    envf = os.path.join(tmp, ".env")
    Path(yml).write_text(
        "geotech:\n  unit_weight_water: 9000\n  equivalent_stress_fraction: 0.5\n")
    Path(envf).write_text("RICEMATH_GEOTECH_EQUIVALENT_STRESS_FRACTION=0.7\nOTHER=1\n")
    before = os.environ.copy()
    e = load_env_file(envf)
    assert os.environ.copy() == before and e.equivalent_stress_fraction == 0.7
    f1 = Settings.from_file(yml)
    assert f1.unit_weight_water == 9000 and f1.equivalent_stress_fraction == 0.5
    env = {"RICEMATH_GEOTECH_EQUIVALENT_STRESS_FRACTION": "0.6", "PATH": "x"}
    f1.apply_environ(env)
    assert f1.equivalent_stress_fraction == 0.6 and f1.unit_weight_water == 9000
    f1.equivalent_stress_fraction = 0.9
    assert f1.equivalent_stress_fraction == 0.9
    assert Settings.from_env(env).equivalent_stress_fraction == 0.6
    assert Settings().unit_weight_water == 9806.65
    # per-call argument beats the module-level object
    plain = g.unit_weight_dry(2.65, 0.8)
    assert g.unit_weight_dry(2.65, 0.8, settings=f1) < plain
    # 4. RICEMATH_CONFIG in a new process; file, then environment
    code = ("import pyrmathgeotech as g;"
            "print(g.settings.unit_weight_water, g.settings.equivalent_stress_fraction)")
    run_env = os.environ | {"RICEMATH_CONFIG": yml, "PYTHONPATH": os.path.join(root, "python"),
                            "RICEMATH_GEOTECH_EQUIVALENT_STRESS_FRACTION": "0.6"}
    r = subprocess.run([sys.executable, "-c", code], env=run_env, capture_output=True, text=True, check=False)
    assert r.returncode == 0 and r.stdout.split() == ["9000.0", "0.6"], (r.stdout, r.stderr)
    # wrong file at import: names the file and the line
    bad = os.path.join(tmp, "bad.yml")
    Path(bad).write_text("geotech:\n  nope: 1\n")
    run_env["RICEMATH_CONFIG"] = bad
    r = subprocess.run([sys.executable, "-c", code], env=run_env, capture_output=True, text=True, check=False)
    assert r.returncode != 0 and "bad.yml" in r.stderr and "line 2" in r.stderr, r.stderr

# 5. 4 threads, each with its own Settings
results: list = [None] * 4


def work(i):
    t = Settings()
    t.unit_weight_water = 9000.0 + i
    results[i] = [g.unit_weight_dry(2.65, 0.8, settings=t) for _ in range(200)]


threads = [threading.Thread(target=work, args=(i,)) for i in range(4)]
[t.start() for t in threads]
[t.join() for t in threads]
assert all(r and len(set(r)) == 1 for r in results)
assert len({r[0] for r in results}) == 4
print("PYTHON-PACKAGE-OK")
