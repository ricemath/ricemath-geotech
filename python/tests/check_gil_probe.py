"""Test of python/tests/gil_probe.py: runs it in a fresh process and tests the compare function."""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gil_probe

root = os.path.dirname(os.path.dirname(HERE))
done = subprocess.run(
    [sys.executable, "-I", os.path.join(HERE, "gil_probe.py"), root],
    capture_output=True, text=True,
)
assert done.returncode == 0, (done.stdout, done.stderr)
assert done.stdout.startswith("GIL before="), done.stdout
assert gil_probe.compare(True, True, False)
assert gil_probe.compare(False, False, True)
assert not gil_probe.compare(True, False, False)  # a wrong pair
assert not gil_probe.compare(False, True, True)  # a wrong pair
assert not gil_probe.compare(True, True, True)  # a lock on a free-threaded Python
print("GIL-PROBE-OK")
