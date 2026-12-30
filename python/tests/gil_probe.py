"""Read sys._is_gil_enabled() before and after the import of the package, in a fresh process.

Usage: gil_probe.py [REPO_ROOT]. Prints `GIL before=<bool> after=<bool>`.
"""

import importlib
import sys
import sysconfig
from pathlib import Path


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """With a lock the two values are the same. A free-threaded Python has both False."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Import the package and compare the two readings."""
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]
    sys.path.insert(0, str(root / "python"))
    enabled = getattr(sys, "_is_gil_enabled", lambda: True)
    before = enabled()
    importlib.import_module("pyrmathgeotech")
    after = enabled()
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    print(f"GIL before={before} after={after}")
    sys.exit(0 if compare(before=before, after=after, free_threaded=free) else 1)


if __name__ == "__main__":
    main()
