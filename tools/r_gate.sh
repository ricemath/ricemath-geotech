#!/bin/sh
# Install the R package ricemathgeotech into a temporary library and run its testthat tests.
# A missing Rscript is an error. Run from the repository root after the C library is built.
set -eu
root="$(pwd)"
if ! command -v Rscript >/dev/null 2>&1; then
    echo "gate: missing tool: Rscript (R)" >&2
    exit 1
fi
work="$(mktemp -d)"
mkdir -p "$work/lib" "$work/pkg"
tar -C r --exclude='*.o' --exclude='*.so' -cf - . | tar -C "$work/pkg" -xf -
RICEMATH_CAPI_DIR="$root/target/debug" RICEMATH_CAPI_INCLUDE="$root/capi/include" \
    R CMD INSTALL --preclean --library="$work/lib" "$work/pkg"
RICEMATH_REPO_ROOT="$root" R_LIBS="$work/lib" Rscript -e \
    'library(testthat); library(ricemathgeotech); r <- as.data.frame(test_dir("r/tests/testthat", stop_on_failure = TRUE, reporter = "summary")); cat("R-TESTS-OK", sum(r$nb), "\n")'
