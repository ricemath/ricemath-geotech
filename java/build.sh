#!/bin/sh
# Build the Java package, its javadoc and its tests, then run the tests. Usage: sh java/build.sh [out-dir]
# A missing tool is an error. The C library must be built first (cargo build -p ricemath-geotech-capi).
set -eu
cd "$(dirname "$0")/.."
for tool in javac javadoc java; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "java/build.sh: missing tool: $tool (JDK 22 or later)" >&2
        exit 1
    fi
done
out="${1:-$(mktemp -d)}"
mkdir -p "$out/classes" "$out/doc"
sources="$(find java/src java/generated -name '*.java')"
# shellcheck disable=SC2086
javac --release 22 -Xlint:all -Werror -d "$out/classes" $sources
# shellcheck disable=SC2086
javadoc -quiet -Xdoclint:all -Werror --release 22 -d "$out/doc" $sources
javac --release 22 -Xlint:all -Werror -cp "$out/classes" -d "$out/classes" java/tests/*.java java/examples/Example.java
for t in ReplayTest CoverageTest ErrorsTest UncertainTest SettingsTest ThreadsTest ExampleTest; do
    java --enable-native-access=ALL-UNNAMED -Drepo.root="$PWD" -cp "$out/classes" "$t"
done
