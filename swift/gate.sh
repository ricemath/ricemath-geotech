#!/usr/bin/env bash
# Gate of the Swift package: generated files, build, tests, example. A missing swift is the only reason for SKIPPED.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."
root="$PWD"
python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-geotech-capi
test -f target/release/libricemath_geotech_capi.so
# The replay data is tests/data/*.tsv, the data of the Java step; the files are in the repository.
test -n "$(find tests/data -name '*.tsv' -print -quit)"
scratch="$root/target/swift"
mkdir -p "$scratch"
flags=(-Xswiftc -warnings-as-errors -Xlinker -L"$root/target/release" -Xlinker -rpath -Xlinker "$root/target/release")
log="$scratch/test.log"
swift test --package-path swift --scratch-path "$scratch" "${flags[@]}" 2>&1 | tee "$log"
count="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*/\1/p' "$log" | tail -n 1)"
if [ -z "$count" ] || [ "$count" -lt 1 ]; then
    echo "swift/gate.sh: no executed test" >&2
    exit 1
fi
if grep -q "XCTSkip\|skipped" "$log"; then
    echo "swift/gate.sh: a test was skipped" >&2
    exit 1
fi
swift build --package-path swift --scratch-path "$scratch" --product RiceMathGeotechExample "${flags[@]}"
# The example and its output are on the page.
python3 -I - "$root" "$scratch/debug/RiceMathGeotechExample" <<'PY'
import pathlib
import re
import subprocess
import sys

root, exe = pathlib.Path(sys.argv[1]), sys.argv[2]
page = (root / "swift" / "README.md").read_text(encoding="utf-8")
code = re.search(r"```swift\n(import RiceMathGeotech\n.*?)```", page, re.DOTALL)
want = re.search(r"It prints:\n\n```text\n(.*?)```", page, re.DOTALL)
if code is None or want is None:
    sys.exit("swift/gate.sh: the page has no example or no output")
source = (root / "swift" / "Sources" / "RiceMathGeotechExample" / "main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("swift/gate.sh: the example of the page is not main.swift")
got = subprocess.run([exe], check=True, capture_output=True, text=True).stdout
if got != want.group(1):
    sys.exit(f"swift/gate.sh: the output of the example differs from the page:\n{got}")
print("swift example: the output agrees with the page")
PY
echo "swift gate: $count tests passed"
