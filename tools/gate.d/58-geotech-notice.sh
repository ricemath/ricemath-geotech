# Python and Go: the licence files of the wheel and of the Go module equal the root files.
printf '\n== Python and Go: wheel licence files and go/NOTICE equal the root files\n'
python3 -I - <<'PYEOF'
"""Build the wheel as the wheel contract test does (pip wheel, no index, no build isolation) in a
scratch folder below target/, then compare its licence files with the root files. Compare go/NOTICE
(required) and go/LICENSE-MIT and go/LICENSE-APACHE (when they exist) with the root files too."""
import glob
import os
import re
import shutil
import subprocess
import sys
import zipfile

root = os.getcwd()
ROOT_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
scratch = os.path.join(root, "target", "notice-wheel")
shutil.rmtree(scratch, ignore_errors=True)
copy = os.path.join(scratch, "python")
shutil.copytree(os.path.join(root, "python"), copy,
                ignore=shutil.ignore_patterns("__pycache__", "build", "*.egg-info", "*.whl", "tests"))
out_dir = os.path.join(scratch, "dist")
env = {k: v for k, v in os.environ.items() if k not in ("PYTHONPATH", "RICEMATH_CONFIG")}
env.update(PIP_NO_INDEX="1", PIP_DISABLE_PIP_VERSION_CHECK="1")
run = subprocess.run([sys.executable, "-m", "pip", "wheel", "--no-build-isolation", "--no-deps",
                      "--no-index", "-q", "-w", out_dir, copy],
                     capture_output=True, text=True, env=env, check=False)
if run.returncode != 0:
    sys.exit("wheel licence files: the wheel build failed:\n" + run.stdout + run.stderr)
wheels = glob.glob(os.path.join(out_dir, "pyrmathgeotech-*.whl"))
if len(wheels) != 1:
    sys.exit("wheel licence files: expected one wheel, found %d" % len(wheels))

def same(path, ref):
    with open(path, "rb") as a, open(ref, "rb") as b:
        return a.read() == b.read()

problems = []
pattern = re.compile(r"^pyrmathgeotech-[^/]+\.dist-info/licenses/([^/]+)$")
with zipfile.ZipFile(wheels[0]) as archive:
    found = {}
    for name in archive.namelist():
        match = pattern.match(name)
        if match:
            found[match.group(1)] = name
    for licence in ROOT_FILES:
        if licence not in found:
            problems.append("wheel: %s is missing from the licenses folder of the .dist-info" % licence)
            continue
        with archive.open(found[licence]) as handle:
            data = handle.read()
        with open(os.path.join(root, licence), "rb") as ref:
            if data != ref.read():
                problems.append("wheel: %s differs from the root %s" % (found[licence], licence))
go_dir = os.path.join(root, "go")
if not os.path.isfile(os.path.join(go_dir, "NOTICE")):
    problems.append("go/NOTICE is missing")
for licence in ("NOTICE", "LICENSE-MIT", "LICENSE-APACHE"):
    path = os.path.join(go_dir, licence)
    if os.path.isfile(path) and not same(path, os.path.join(root, licence)):
        problems.append("go/%s differs from the root %s" % (licence, licence))
if problems:
    sys.exit("wheel licence files: " + "; ".join(problems))
print("wheel licence files: LICENSE-MIT, LICENSE-APACHE and NOTICE equal the root files; go/NOTICE equal")
PYEOF
