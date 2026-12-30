#!/bin/sh
# All checks are offline. Run from any directory.
set -eu
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE sh -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0
export PATH="$HOME/.cargo/bin:$PATH"
step() { printf '\n== %s\n' "$1"; }
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py
python3 -I tools/check_spec_functions.py
python3 -I tools/check_no_compiled_files.py
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_python.py --check
python3 -I tools/third_party_notices.py --check
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "Python: public types are complete"
if ! command -v pyright >/dev/null 2>&1; then
  echo "GATE STOP: pyright is not installed; the Python type completeness check cannot run"
  exit 1
fi
PYTHONPATH=python pyright --verifytypes pyrmathgeotech --ignoreexternal
step "C#: generated file check"
python3 -I tools/gen_csharp.py --check
step "Ada: build, AUnit tests, example"
sh ada/gate.sh
step "MATLAB: generated file check"
python3 -I tools/gen_matlab.py --check
step "crate package: file list and size"
python3 -I - <<'EOF'
"""crates.io package: only the crate files, the required files, and a small archive."""
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff"}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000
try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True)
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if run.returncode != 0:
    sys.exit("crates.io package: cargo package --list failed:\n" + run.stderr)
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [p for p in paths if p not in ALLOWED and not p.startswith(("src/", "tests/", "examples/"))]
if bad:
    sys.exit("crates.io package: path not allowed in the package: " + ", ".join(bad))
missing = [p for p in REQUIRED if p not in paths]
if missing:
    sys.exit("crates.io package: required file not in the package: " + ", ".join(missing))
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for p in paths:
            source = "Cargo.toml" if p == "Cargo.toml.orig" else p
            if os.path.isfile(source):
                tar.add(source, arcname=p)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, {size} bytes")
EOF
step "crate package: tests run in the unpacked package, with no python3, node or git"
python3 -I - <<'PYEOF'
"""Package test: unpack the .crate in a new folder outside the repository and run cargo test there."""
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = os.getcwd()
for old in glob.glob(os.path.join(root, "target", "package", "ricemath-geotech-*.crate")):
    os.remove(old)
run = subprocess.run(["cargo", "package", "--locked", "--no-verify", "--allow-dirty", "--offline"],
                     capture_output=True, text=True)
if run.returncode != 0:
    sys.exit("package test: cargo package failed:\n" + run.stdout + run.stderr)
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-geotech-*.crate"))
if len(crates) != 1:
    sys.exit("package test: expected exactly one .crate file, found %d" % len(crates))
# The test binaries hold the folder of their package: a build from an older folder must not be reused.
shutil.rmtree(os.path.join(root, "target", "package-test"), ignore_errors=True)
work = tempfile.mkdtemp(prefix="geotech-package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work, filter="data")
    unpacked = glob.glob(os.path.join(work, "ricemath-geotech-*"))
    if len(unpacked) != 1:
        sys.exit("package test: the .crate file has no single folder")
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w") as handle:
            handle.write("#!/bin/sh\necho 'package test: %s is not available here' >&2\nexit 127\n" % tool)
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = os.path.join(root, "target", "package-test")
    test = subprocess.run(["cargo", "test", "--offline", "--locked"], cwd=unpacked[0], env=env,
                          capture_output=True, text=True)
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr, file=sys.stderr)
        sys.exit("package test: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print("package test: %d tests passed in the unpacked package" % total)
    if total == 0:
        sys.exit("package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYEOF
step "Go: generated files, gofmt, vet, golangci-lint, tests"
python3 tools/gen_go_settings.py --check
python3 tools/gen_go_soil_forms.py --check
python3 tools/gen_go_geo_forms.py --check
python3 tools/gen_go_settlement_forms.py --check
python3 tools/gen_go_bearing_table.py --check
python3 tools/gen_go_wall_forms.py --check
test -z "$(gofmt -l go)"
(cd go && go vet ./... && golangci-lint run --config .golangci.yml ./... && go test -race ./...)
step "cargo fmt"
nice -n 10 cargo fmt --all --check
step "Lint: tables, exceptions, ruff"
python3 -I tools/lint/check_lints.py
if ! command -v ruff >/dev/null 2>&1; then
    echo "gate: missing tool: ruff" >&2
    exit 1
fi
ruff check --no-cache --config tools/lint/ruff-baseline.toml tools tests
step "cargo clippy"
nice -n 10 cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings
step "cargo test"
nice -n 10 cargo test --offline --locked -j 2 --workspace
step "C library: smoke test"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech-capi
smoke_dir="$(mktemp -d)"
cc -std=c99 -Wall -Wextra -Werror -D_POSIX_C_SOURCE=200809L -Icapi/include capi/tests/smoke.c target/debug/libricemath_geotech_capi.a -lpthread -ldl -lm -o "$smoke_dir/smoke"
step "C library and crate: parts list, pkg-config file"
python3 -I tools/make_sbom.py ricemath-geotech-capi "$smoke_dir/capi.cdx.json"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech-capi --release
pc_dir="$smoke_dir/pkg"
mkdir -p "$pc_dir/include" "$pc_dir/lib"
cp capi/include/ricemath_geotech.h "$pc_dir/include/"
cp target/release/libricemath_geotech_capi.so "$pc_dir/lib/" 2>/dev/null || cp target/release/libricemath_geotech_capi.dylib "$pc_dir/lib/"
python3 -I tools/c_pkg_config.py "$pc_dir" ricemath_geotech_capi
flags=$(PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_geotech_capi)
# shellcheck disable=SC2086
cc -std=c99 -Wall -Wextra -Werror -D_POSIX_C_SOURCE=200809L capi/examples/batch.c $flags -Wl,-rpath,"$pc_dir/lib" -o "$smoke_dir/batch-pc"
"$smoke_dir/batch-pc" | diff - capi/examples/batch.expected
step "Python: user page, function list and examples compared with their output"
python3 -I tools/python_readme.py --check
step "C library: example output compared with capi/examples/batch.expected"
cc -std=c99 -Wall -Wextra -Werror -D_POSIX_C_SOURCE=200809L -Icapi/include capi/examples/batch.c target/debug/libricemath_geotech_capi.a -lpthread -ldl -lm -o "$smoke_dir/batch"
"$smoke_dir/batch" | diff - capi/examples/batch.expected
"$smoke_dir/smoke"
step "WebAssembly: build the file and replay the reference files and spec/config_cases.tsv"
for tool in node rustup; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool (WebAssembly)" >&2
        exit 1
    fi
done
sh wasm/build.sh
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-geotech-wasm --test native_bits
node wasm/tests/replay.mjs wasm/ricemath_geotech.wasm
step "WebAssembly: JavaScript package @ricemath/geotech, generated files, types, Node tests, user page"
python3 tools/gen_wasm_js.py --check
if ! command -v tsc >/dev/null 2>&1; then
    echo "gate: missing tool: tsc (TypeScript)" >&2
    exit 1
fi
tsc -p wasm/js/tsconfig.json
node wasm/js/tests/api.test.mjs
node wasm/js/tests/readme.test.mjs
step "Excel: Office.js package, generated files, types, eslint, Node tests, user page"
python3 tools/gen_excel.py --check
PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
export ESLINT_USE_FLAT_CONFIG=false
if ! command -v eslint >/dev/null 2>&1; then
    echo "gate: missing tool: eslint" >&2
    exit 1
fi
tsc -p excel/tsconfig.json
eslint --no-eslintrc -c excel/.eslintrc.json excel/src/node.mjs excel/src/geotech.mjs excel/tests/functions.test.mjs excel/tests/readme.test.mjs
node --no-warnings excel/tests/functions.test.mjs
node --no-warnings excel/tests/readme.test.mjs

export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export PATH="$HOME/perl5/bin:$PATH"
step "Perl: package Math::RiceMath::Geotech, generated file, perltidy, perlcritic, prove"
python3 -I tools/gen_perl.py --check
for tool in perl prove perlcritic perltidy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool (Perl)" >&2
        exit 1
    fi
done
if ! perl -MFFI::Platypus -e 'exit 0' >/dev/null 2>&1; then
    echo "gate: missing Perl module: FFI::Platypus" >&2
    exit 1
fi
perl_hand="perl/Makefile.PL perl/lib/Math/RiceMath/Geotech.pm perl/lib/Math/RiceMath/Geotech/Arrays.pm perl/lib/Math/RiceMath/Geotech/Error.pm perl/lib/Math/RiceMath/Geotech/Native.pm perl/lib/Math/RiceMath/Geotech/Settings.pm perl/lib/Math/RiceMath/Geotech/Uncertain.pm perl/t/*.t perl/t/lib_path.pl"
for file in $perl_hand; do
    perltidy --profile=perl/.perltidyrc -st "$file" | cmp -s - "$file" || { echo "gate: perltidy would change $file" >&2; exit 1; }
done
perlcritic --profile perl/.perlcriticrc --quiet perl/lib perl/Makefile.PL
perlcritic --profile perl/.perlcriticrc --quiet --severity 5 perl/t
prove -I perl/lib perl/t
step "C#: format, build with warnings as errors, replay, header coverage, errors, threads, user page"
if ! command -v dotnet >/dev/null 2>&1; then
    echo "gate: missing tool: dotnet (.NET SDK)" >&2
    exit 1
fi
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
dotnet format --verify-no-changes csharp/Ricemath.Geotech.csproj
dotnet format --verify-no-changes csharp/tests/Ricemath.Geotech.Tests.csproj
dotnet build csharp/Ricemath.Geotech.csproj -c Release --nologo
dotnet run --project csharp/tests --nologo
step "R: package ricemathgeotech, generated files, install into a temporary library, testthat"
python3 tools/gen_r.py --check
sh tools/r_gate.sh
step "Java: package com.ricemath.geotech, generated files, javac -Werror, javadoc, tests, user page"
python3 -I tools/gen_java.py --check
sh java/build.sh
step "Fortran: package, generated files, build, tests, example"
python3 -I tools/gen_fortran.py --check
for tool in gfortran fpm; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool (Fortran)" >&2
        exit 1
    fi
done
fortran_lib="$(mktemp -d)"
cp target/debug/libricemath_geotech_capi.a "$fortran_lib/"
(cd fortran && nice -n 10 fpm test --flag "-std=f2018 -Wall -Wextra -Werror" --link-flag "-L$fortran_lib")
fortran_example="$(find fortran/build -type f -path '*/example/example' | head -n 1)"
"$fortran_example" | diff - fortran/example/example.expected
step "COBOL: package, generated files, cobc -Wall, replay, invalid inputs, coverage, settings, example"
sh cobol/build.sh
step "Go: library, gofmt, vet, golangci-lint, tests with -race"
for tool in go golangci-lint gofmt; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
test -z "$(gofmt -l go)"
(cd go && go vet ./... && golangci-lint run -c .golangci.yml ./... && go test -race -count=1 ./...)

step "MATLAB: package, build the MEX file, replay the reference data, check the user page"
for tool in octave-cli mkoctfile; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool (GNU Octave)" >&2
        exit 1
    fi
done
sh matlab/build.sh "$smoke_dir/matlab"
octave-cli --no-gui matlab/tests/run_tests.m "$smoke_dir/matlab"
octave-cli --no-gui matlab/tests/readme_check.m "$smoke_dir/matlab"
step "XLL: Excel add-in, generated files, mingw build, exports, registration text, host test, user page"
python3 -I tools/gen_excel_xll.py --check
xll_dir="$(mktemp -d)"
sh excel-xll/build.sh "$xll_dir"
x86_64-w64-mingw32-objdump -p "$xll_dir/ricemath_geotech.xll" > "$xll_dir/exports.txt"
for name in xlAutoOpen xlAutoClose xlAutoFree12 $(grep -h '^XLL_UDF(' excel-xll/src/udf_list.h excel-xll/src/udf_u_list.h | cut -d'"' -f2 | sed 's/^/xl_/'); do
    grep -q " $name\$" "$xll_dir/exports.txt" || { echo "gate: the add-in does not export $name" >&2; exit 1; }
done
"$xll_dir/host_test" .
"$xll_dir/host_test" --example | diff - excel-xll/tests/example.expected
grep -q "$(cat excel-xll/tests/example.expected)" excel-xll/README.md
step "no_std: the library builds without the standard library"
if ! rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
    echo "gate: missing Rust target: thumbv7em-none-eabihf" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech --no-default-features --target thumbv7em-none-eabihf
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-geotech --no-default-features --features simd --target thumbv7em-none-eabihf
nice -n 10 cargo build --offline --locked -j 2 --no-default-features
step "cargo doc"
RUSTDOCFLAGS="-D warnings" nice -n 10 cargo doc --offline --locked -j 2 --no-deps
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: mark, language line, footer, release notes"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "plain words: each function page has a text"
python3 -I tools/check_plain_words.py
step "Kotlin: package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP: package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift: package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic: package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
printf '\nGATE GREEN\n'
