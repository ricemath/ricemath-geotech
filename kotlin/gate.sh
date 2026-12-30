#!/bin/bash
# Build and test the Kotlin package over the Java package. Usage: bash kotlin/gate.sh
# A missing kotlinc is the only reason to skip. Every other fault is an error.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3; do
    command -v "$tool" >/dev/null 2>&1 || { echo "kotlin/gate.sh: missing tool: $tool" >&2; exit 1; }
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "kotlin/gate.sh: kotlin-stdlib.jar not found: $stdlib" >&2; exit 1; }
python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-geotech-capi
out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes"
# shellcheck disable=SC2046
javac --release 22 -d "$out/java" $(find java/src java/generated -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
    kotlin/src/main/kotlin kotlin/src/test/kotlin kotlin/examples/Example.kt
cp="$out/classes:$out/java:$stdlib"
lib="$PWD/target/release/libricemath_geotech_capi.so"
for t in coverage replay errors page; do
    java --enable-native-access=ALL-UNNAMED -Dricemath.geotech.lib="$lib" -Drepo.root="$PWD" \
        -cp "$cp" TestMainKt "$t"
done
echo "Kotlin: all tests passed"
