#!/bin/sh
# Build the CPAN archive and test an extracted copy outside the checkout.
set -eu
root=$(pwd)
python3 -I tools/gen_perl.py --check
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech-capi
case $(uname -s) in
    Darwin) library=libricemath_geotech_capi.dylib ;;
    MINGW*|MSYS*|CYGWIN*) library=ricemath_geotech_capi.dll ;;
    *) library=libricemath_geotech_capi.so ;;
esac
target=${CARGO_TARGET_DIR:-$root/target}
case $target in /*) ;; *) target=$root/$target ;; esac
export RICEMATH_GEOTECH_LIB="$target/debug/$library"
test -f "$RICEMATH_GEOTECH_LIB"
work=$(mktemp -d)
# File::Temp removes only the temporary folder made by this step.
trap 'perl -MFile::Path=remove_tree -e '\''remove_tree($ARGV[0])'\'' "$work"' EXIT HUP INT TERM
mkdir "$work/build" "$work/unpacked"
cp -R perl/. "$work/build/"
(
    cd "$work/build"
    perl Makefile.PL
    make distcheck
    # distcheck reports missing/extra files without reliably returning failure.
    perl -MExtUtils::Manifest -e 'my ($missing, $extra) = ExtUtils::Manifest::fullcheck(); exit(@{$missing} + @{$extra})'
    make dist
    set -- Math-RiceMath-Geotech-*.tar.gz
    test "$#" -eq 1
    tar -xzf "$1" -C "$work/unpacked"
)
set -- "$work"/unpacked/Math-RiceMath-Geotech-*
test "$#" -eq 1
(
    cd "$1"
    perl Makefile.PL
    make test
)
printf '%s\n' 'CPAN ARCHIVE GREEN'
