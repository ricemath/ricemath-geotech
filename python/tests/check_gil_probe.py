"""Test of gil_probe.py: run it in a fresh process and test the compare function."""

import importlib
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def main() -> None:
    """Run the probe, then the compare function with good and wrong pairs."""
    done = subprocess.run(
        ["/usr/bin/env", "python3", "-I", "gil_probe.py", "../.."],
        cwd=HERE,
        capture_output=True,
        text=True,
        check=False,
    )
    if done.returncode != 0 or not done.stdout.startswith("GIL before="):
        sys.exit(f"gil probe failed: {done.stdout} {done.stderr}")
    sys.path.insert(0, str(HERE))
    compare = importlib.import_module("gil_probe").compare
    pairs = {  # (before, after, free-threaded): the answer
        (True, True, False): True,
        (False, False, False): True,
        (False, False, True): True,
        (True, False, False): False,
        (False, True, True): False,
        (True, True, True): False,
    }
    for (before, after, free), answer in pairs.items():
        if compare(before=before, after=after, free_threaded=free) is not answer:
            sys.exit(f"compare: wrong answer for {before} {after} {free}")
    print("GIL-PROBE-OK")


if __name__ == "__main__":
    main()
