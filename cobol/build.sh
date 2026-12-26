#!/bin/sh
# Compile each COBOL program with -Wall (GnuCOBOL), link the C library and run it.
# Run from any directory. A missing tool is an error. Needs target/debug/libricemath_geotech_capi.a.
set -eu
cd "$(dirname "$0")/.."
for tool in cobc cc python3; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool (COBOL)" >&2
        exit 1
    fi
done
python3 -I tools/gen_cobol.py --check
out="$(mktemp -d)"
cp target/debug/libricemath_geotech_capi.a "$out/"
cc -std=c99 -Wall -Wextra -Werror -c cobol/src/geotech_cobol.c -o "$out/wrap.o"
export RICEMATH_COBOL_TMP="$out"
for prog in tests/invalid tests/replay tests/coverage tests/settings example/example; do
    name="$(basename "$prog")"
    cobc -x -free -fstatic-call -Wall -I cobol/copy -o "$out/$name" "cobol/$prog.cob" "$out/wrap.o" \
        -L "$out" -lricemath_geotech_capi -ldl -lpthread -lm
    echo "-- $name"
    "$out/$name" > "$out/$name.out"
    cat "$out/$name.out"
done
diff "$out/example.out" cobol/example/example.expected
