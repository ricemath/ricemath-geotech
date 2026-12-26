"""Shared write-or-check step of the Ada generators."""

import sys


def write_or_check(name, out):
    """Write each (path, text) of out, or with --check compare and return 1 on a difference."""
    if "--check" in sys.argv:
        for path, text in out.items():
            if not path.exists() or path.read_text() != text:
                print(f"{name}: {path} differs from the generator output", file=sys.stderr)
                return 1
        return 0
    for path, text in out.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0
