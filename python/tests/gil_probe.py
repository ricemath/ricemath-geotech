"""Read sys._is_gil_enabled() before and after the import of the package, in a fresh process.

Usage: gil_probe.py [REPO_ROOT]. Prints `GIL before=<bool> after=<bool>`.
"""
import os
import sys
import sysconfig


def compare(before: bool, after: bool, free_threaded: bool) -> bool:
    """A Python with a lock: the two values are the same. A free-threaded Python: both are False."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "..", "..")
    sys.path.insert(0, os.path.join(root, "python"))
    enabled = getattr(sys, "_is_gil_enabled", lambda: True)
    before = enabled()
    import pyrmathgeotech  # noqa: F401

    after = enabled()
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    print(f"GIL before={before} after={after}")
    sys.exit(0 if compare(before, after, free) else 1)


if __name__ == "__main__":
    main()
