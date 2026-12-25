"""Wheel contract of pyrmathgeotech, stdlib only. Run by tests/python_wheel.rs. Argument: repo root.

In a temporary copy of python/ the built C library goes to _lib/, the wheel is built without
network, it must hold exactly one C library, and a function is called from the unpacked wheel in an
empty folder. When a build tool is missing, only the steps that need it do not run; the reason is printed.
"""
import glob
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile

root = sys.argv[1]
NAMES = {"linux": "libricemath_geotech_capi.so", "darwin": "libricemath_geotech_capi.dylib",
         "win32": "ricemath_geotech_capi.dll"}
LIB = NAMES.get(sys.platform, NAMES["linux"])
target = os.environ.get("CARGO_TARGET_DIR", os.path.join(root, "target"))
built = next((p for p in (os.path.join(target, "debug", LIB), os.path.join(target, "release", LIB))
              if os.path.isfile(p)), None)
assert built, f"the C library is not built in {target}"

work = tempfile.mkdtemp(prefix="wheel-contract-")
copy = os.path.join(work, "python")
shutil.copytree(os.path.join(root, "python"), copy,
                ignore=shutil.ignore_patterns("__pycache__", "build", "*.egg-info", "*.whl", "tests"))
lib_dir = os.path.join(copy, "pyrmathgeotech", "_lib")
os.makedirs(lib_dir, exist_ok=True)
for old in glob.glob(os.path.join(lib_dir, "*")):
    if os.path.basename(old) != ".gitignore":
        os.remove(old)
shutil.copy2(built, lib_dir)
print("step 1 ok: C library put in _lib/")

missing = [m for m in ("setuptools", "wheel", "pip") if importlib.util.find_spec(m) is None]
if missing:
    print("SKIP build, unpack and call: build tool missing:", ", ".join(missing))
    print("WHEEL-CONTRACT-OK (partial)")
    sys.exit(0)

out_dir = os.path.join(work, "dist")
env = {k: v for k, v in os.environ.items() if k not in ("PYTHONPATH", "RICEMATH_CONFIG")}
env.update(PIP_NO_INDEX="1", PIP_DISABLE_PIP_VERSION_CHECK="1")
run = subprocess.run([sys.executable, "-m", "pip", "wheel", "--no-build-isolation", "--no-deps",
                      "--no-index", "-q", "-w", out_dir, copy], capture_output=True, text=True, env=env)
if run.returncode != 0:
    sys.exit("the wheel build failed:\n" + run.stdout + run.stderr)
wheels = glob.glob(os.path.join(out_dir, "pyrmathgeotech-*.whl"))
assert len(wheels) == 1, wheels
print("step 2 ok: wheel built:", os.path.basename(wheels[0]))

with zipfile.ZipFile(wheels[0]) as z:
    libs = [n for n in z.namelist() if n.endswith((".so", ".dylib", ".dll")) or ".so." in n]
    assert len(libs) == 1 and "/_lib/" in libs[0], libs
    empty = tempfile.mkdtemp(prefix="wheel-unpacked-", dir=work)
    z.extractall(empty)
print("step 3 ok: exactly one C library:", libs[0])

# The call runs in a new process with an empty working folder; the repository is not on the path.
cwd = tempfile.mkdtemp(prefix="wheel-cwd-", dir=work)
code = ("import sys, pyrmathgeotech as g; "
        "assert g.__file__.startswith(sys.argv[1]), g.__file__; "
        "print(repr(g.void_ratio_from_porosity(0.25)))")
env["PYTHONPATH"] = empty
env["CARGO_TARGET_DIR"] = os.path.join(work, "no-target")
call = subprocess.run([sys.executable, "-I", "-c", code, empty], capture_output=True, text=True,
                      cwd=cwd, env={**env, "PYTHONPATH": empty})
if call.returncode != 0:
    # -I ignores PYTHONPATH: run again with -s -E replaced by an explicit path insert.
    code2 = "import sys; sys.path.insert(0, sys.argv[1]);" + code
    call = subprocess.run([sys.executable, "-c", code2, empty], capture_output=True, text=True,
                          cwd=cwd, env=env)
assert call.returncode == 0, call.stdout + call.stderr
assert abs(float(call.stdout.strip()) - 1 / 3) < 1e-12, call.stdout
print("step 4 ok: function called from the unpacked wheel:", call.stdout.strip())
shutil.rmtree(work, ignore_errors=True)
print("WHEEL-CONTRACT-OK")
