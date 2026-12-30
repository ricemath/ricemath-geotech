#!/usr/bin/env bash
# The gate of the PHP package: generated files, build of the C library, syntax, tests, user page.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."
if ! php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);'; then
    echo "php/gate.sh: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2
    exit 1
fi
if ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
    echo "php/gate.sh: the PHP extension ffi is not loaded" >&2
    exit 1
fi
python3 -I tools/gen_php.py --check
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-geotech-capi
lib="$PWD/target/release/libricemath_geotech_capi.so"
test -f "$lib"
# The replay data is tests/data/*.tsv, committed in the repository: the Java step reads the same files.
find php -name '*.php' -print0 | xargs -0 -n 1 php -l >/dev/null
export RICEMATH_GEOTECH_LIB="$lib"
for t in coverage replay errors loader page; do
    php -d ffi.enable=1 "php/tests/$t.php"
done
echo "php gate: ok"
