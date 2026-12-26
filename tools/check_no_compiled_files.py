"""Fail when git tracks a compiled file. Compiled files are built by the build scripts, not stored in git."""
import subprocess
import sys

COMPILED = (".so", ".dylib", ".dll", ".o", ".a", ".mex", ".mexa64", ".mexw64", ".pyd")

listing = subprocess.run(["git", "ls-files", "-z"], capture_output=True, text=True, check=False)
if listing.returncode != 0:
    sys.exit("no compiled files: git ls-files failed:\n" + listing.stderr)
bad = [p for p in listing.stdout.split("\0") if p.endswith(COMPILED)]
if bad:
    sys.exit("no compiled files: git tracks compiled files: " + ", ".join(bad))
print("no compiled files: none tracked")
