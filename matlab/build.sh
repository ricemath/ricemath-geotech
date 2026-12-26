#!/bin/sh
# Build the MEX file of the package with GNU Octave: build.sh [output folder]
# Needs: cargo (to build the C library) and mkoctfile (GNU Octave). A missing tool is an error.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
out="${1:-$here/build}"
for tool in cargo mkoctfile; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "matlab/build.sh: missing tool: $tool" >&2
        exit 1
    fi
done
(cd "$root" && nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech-capi)
mkdir -p "$out"
(cd "$out" && mkoctfile --mex -Wall -I"$root/capi/include" -o ricemath_geotech_mex \
    "$here/src/ricemath_geotech_mex.c" "$root/target/debug/libricemath_geotech_capi.a" -lpthread -ldl -lm)
echo "built $out/ricemath_geotech_mex.mex"
