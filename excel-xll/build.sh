#!/bin/sh
# Build the host test program and the Windows add-in: build.sh [output folder]
# Needs: cargo, cc, x86_64-w64-mingw32-gcc and the Rust target x86_64-pc-windows-gnu. A missing tool is an error.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
out="${1:-$here/build}"
for tool in cargo cc x86_64-w64-mingw32-gcc x86_64-w64-mingw32-objdump; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "excel-xll/build.sh: missing tool: $tool" >&2
        exit 1
    fi
done
(cd "$root" && nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech-capi)
(cd "$root" && nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech-capi --target x86_64-pc-windows-gnu)
mkdir -p "$out"
srcs="$here/src/rt.c $here/src/xll.c $here/src/generated.c"
cflags="-std=c99 -Wall -Wextra -Werror -I$root/capi/include -I$here/src"
# shellcheck disable=SC2086
cc $cflags -D_POSIX_C_SOURCE=200809L $srcs "$here/tests/host_test.c" "$root/target/debug/libricemath_geotech_capi.a" \
    -lpthread -ldl -lm -o "$out/host_test"
# shellcheck disable=SC2086
x86_64-w64-mingw32-gcc $cflags -shared $srcs "$root/target/x86_64-pc-windows-gnu/debug/libricemath_geotech_capi.a" \
    -lws2_32 -luserenv -lntdll -lbcrypt -lsynchronization -static-libgcc -o "$out/ricemath_geotech.xll"
echo "built $out/host_test and $out/ricemath_geotech.xll"
