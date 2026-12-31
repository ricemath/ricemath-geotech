#!/bin/sh
# Build the npm module and copy its licence notices. The module is not in git.
# Usage: sh wasm/build.sh [extra cargo arguments]. A missing target is an error.
set -eu
cd "$(dirname "$0")/.."
if ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
    echo "build.sh: missing Rust target: wasm32-unknown-unknown" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech-wasm --release --target wasm32-unknown-unknown "$@"
cp target/wasm32-unknown-unknown/release/ricemath_geotech_wasm.wasm wasm/ricemath_geotech.wasm
cp wasm/ricemath_geotech.wasm wasm/js/ricemath_geotech.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/ricemath_geotech.wasm: $(wc -c < wasm/ricemath_geotech.wasm) bytes"
