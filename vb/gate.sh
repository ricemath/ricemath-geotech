#!/usr/bin/env bash
# Gate of the Visual Basic page: build with warnings as errors, run the tests, run the page example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
echo "== Visual Basic: build, tests, page example"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
root="$(pwd)"
mkdir -p target/vb/nosrc
cargo build --release --offline --locked -p ricemath-geotech-capi
export RICEMATH_GEOTECH_LIB="$root/target/release/libricemath_geotech_capi.so"
test -f "$RICEMATH_GEOTECH_LIB"
# The replay data is tests/data/*.tsv, kept in the repository; the C# step reads the same files.
for project in vb/example/Example.vbproj vb/tests/Ricemath.Geotech.Vb.Tests.vbproj; do
    dotnet restore "$project" -p:RestoreSources="$root/target/vb/nosrc"
    dotnet build "$project" -c Release -warnaserror --no-restore
done
dotnet run --project vb/tests/Ricemath.Geotech.Vb.Tests.vbproj -c Release --no-build
dotnet run --project vb/example/Example.vbproj -c Release --no-build > target/vb/example.out
python3 -I - "$root" <<'PY'
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
page = (root / "vb" / "README.md").read_text(encoding="utf-8")
code = (root / "vb" / "example" / "Program.vb").read_text(encoding="utf-8")
out = (root / "target" / "vb" / "example.out").read_text(encoding="utf-8")


def norm(text: str) -> str:
    return "\n".join(line.strip() for line in text.splitlines() if line.strip())


blocks = re.findall(r"```vb\n(.*?)```", page, re.S)
shown = re.findall(r"```output\n(.*?)```", page, re.S)
if not any(norm(b) == norm(code) for b in blocks):
    sys.exit("vb gate: the example code of the page differs from vb/example/Program.vb")
if not any(norm(b) == norm(out) for b in shown):
    sys.exit("vb gate: the output of the page differs from the output of the example:\n" + out)
print("vb gate: the page example and its output match")
PY
echo "Visual Basic: ok"
