#!/bin/sh
# Build with all warnings as errors, run the AUnit tests and the example of ada/README.md.
# A missing tool is an error, never a skip.
set -eu
cd "$(dirname "$0")"
GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
export GPR_PROJECT_PATH
for tool in gprbuild gnatmake; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "ada/gate: missing tool: $tool" >&2
        exit 1
    fi
done
echo "== ada: generated files are current"
python3 -I ../tools/gen_ada_soil.py --check
python3 -I ../tools/gen_ada_scalar.py --check
python3 -I ../tools/gen_ada_bearing.py --check
python3 -I ../tools/gen_ada_wall.py --check
python3 -I ../tools/gen_ada_settlement.py --check
echo "== ada: build (warnings are errors)"
nice -n 10 gprbuild -q -P ricemath_geotech.gpr
echo "== ada: AUnit tests"
nice -n 10 gprbuild -q -P tests/ricemath_geotech_tests.gpr
./tests/bin/tests
echo "== ada: example of the page"
nice -n 10 gprbuild -q -P example/example.gpr
./example/bin/example | diff - example/example.expected
