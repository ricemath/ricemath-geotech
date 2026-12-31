# Repository rules

Read README.md and PLAN.md first. CLAUDE.md points here.
Keep the crate `no_std`. Licence: MIT OR Apache-2.0.
Copyright (c) 2026 Kevin J. Rice. Do not change the licence text.
Read only sources recorded in PROVENANCE.md; record each new source before using it.
Do not read, download, run or copy Numerical Recipes, GSL or other GPL/LGPL code.
Write Rust code from the mathematics; never port upstream code.
Never type fixture values: generate them with tools/oracle/ generators.
A citation has a source, locator and read value (direct, via or none).
Write `missing` for any locator that was not read.
A row names its files and starts with a failing Rust test; keep changes scoped.
New files belong in folders. Use Rust tests; this crate has no pytest tests.
Generated reports go in docs/ (for example docs/validation-report.json), never the root.
Code and comments contain no private paths, hosts, secrets or development branches.
Do not publish or push. Keep tools/gate.sh green; its final line is GATE GREEN.
Run builds with nice -n 10 and cargo -j 2, --offline and --locked.
Run no other project's tests. Pin every CI action by its full commit hash.

## Rules of this library

These rules go before the rules above when the two differ.

Read spec/settings.md, spec/uncertainty.md and spec/exact.md before the first change. Do not change these three files.
An exact number is a fraction of two integers (`exact::ratio`) and never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal in src/.
`f64` only. All transcendental mathematics goes through `libm`. No other dependency.
No memory allocation: the caller gives the work memory. No file, network, clock or environment access.
The line `#![forbid(unsafe_code)]` of src/lib.rs stays; only a SIMD task changes it, as its text says.
A function holds the form of a formula. A number that a paper measured, fitted or chose is never in the
code of a function: it is a field of `Settings` or a coefficient of a calibration set, with its citation.
Units: SI everywhere (m, kg, s, N, Pa, rad, K). Another unit is in the name of the argument. Angles are in radians.
`log_` before a quantity in a name means log10 of it.
Each function has the forms of spec/uncertainty.md section 2. A doc comment shows the plain call first.
Calibration sets: follow spec/calibrations/README.md. Ship a set only when your reading of its source is
equal to the planner record. Never write a constant of a paper from memory.
Write neutral words about sources. Never write that a paper has an error; write the two readings.
Each field of `Settings` has a line in spec/settings.tsv. Each coefficient of a shipped calibration set has
a line in spec/calibrations/shipped.tsv. tests/settings_data.rs compares these files with the code.
A function specification is spec/functions/<name>.yaml with the keys name, signature, formula, units, range,
errors, settings, derivatives and citation. Other data files in spec/ end in .tsv or .md, never in .yaml.
A fetched document goes to docs/sources/ and is never in the package. Copy no sentence and no whole table.
User documentation: docs/pages/functions.md, docs/pages/settings.md and docs/pages/calibrations.md.
A task writes docs/expansion/<topic>-rs.md: its new signatures, the measured accuracy, what it left out.
README.md is for users of the library: plain words, examples that run, nothing about the development work.

## Sources

Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard or code (ISO, IEC, ASTM, ASME, AGMA and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.

## Lint

The crate has lint standard v1 (tools/lint/: clippy.toml, ruff.toml, check_lints.py, baseline.txt).
New code has no `[i]` index, unwrap, panic or `#[allow]` in src/.
An exception is an `expect` with a reason, and its line is in your file of tools/lint/baseline.d/
(`python3 -I tools/lint/check_lints.py --write` shows the joined list in tools/lint/baseline.txt).
A new Python file has no ruff finding (tools/lint/ruff-baseline.toml lists the old findings).

## The C library (capi/)

The crate `ricemath-geotech-capi` in capi/ is the C boundary. `unsafe` code is allowed only there, only at the
C boundary, and each use has a `// SAFETY:` comment. The root crate keeps `#![forbid(unsafe_code)]`.
`tools/gen_capi.py` writes capi/include/ricemath_geotech.h from capi/src/lib.rs; the gate fails when the
committed header differs. Run it after each change of an export.

## The JavaScript package (wasm/js/)

`wasm/js/` is the package `@ricemath/geotech` (not published). `tools/gen_wasm_js.py` writes `generated.mjs`,
`functions.mjs` and `index.d.ts` from the C header: run it after each change of an export; never edit these files.
The package reads no environment. `load()` reads only its bundled module in Node or fetches it in a browser;
an explicit source avoids that read. The user page `wasm/js/README.md` has its example checked by the gate.

## The Excel package (excel/)

`excel/` holds the custom functions of the namespace `RICEMATH.GEOTECH` (Office.js, TypeScript over `wasm/js/`).
`tools/gen_excel.py` writes `excel/generated/` and the function list of `excel/README.md` from the C header: run it
after each change of an export; never edit these files. The gate checks them with `--check`, runs `tsc` (strict),
eslint and the Node tests, and runs the formulas of the user page. A missing tool is an error.

## The Perl package (perl/)

`perl/` is the distribution `Math::RiceMath::Geotech` (not published) over the C library with FFI::Platypus.
`tools/gen_perl.py` writes `perl/lib/Math/RiceMath/Geotech/Functions.pm` and the function list of `perl/README.md`
from the C header: run it after each change of an export; never edit these parts. The gate runs perltidy, perlcritic
and `prove`; a missing tool or module is an error. The user page `perl/README.md` has its example checked by `perl/t/07-readme.t`.

## The R package (r/)

`r/` is the package `ricemathgeotech` (not published). `tools/gen_r.py` writes `r/src/generated.c`, `r/R/generated.R`,
`r/NAMESPACE` and `r/man/functions.Rd` from the C header: run it after each change of an export; never edit these files.
`tools/r_gate.sh` installs the package into a temporary library and runs testthat; a missing Rscript is an error.
The package reads files and the environment only in `R/settings.R` and `R/zzz.R`; the parser is the one of the C library.

## The Java package (java/)

`java/` is the package `com.ricemath.geotech` (not published). `tools/gen_java.py` writes `java/generated/` and the function
table of `java/README.md` from the C header: run it after each change of an export; never edit these files.
`java/build.sh` compiles with `-Xlint:all -Werror`, runs javadoc with doclint and the tests of `java/tests/` (programs with a
`main`). The package reads files and the environment only in `Settings`; the C library parses the text.

## The Fortran package (fortran/)

`fortran/` is the package `ricemath_geotech` (fpm, not published). `tools/gen_fortran.py` writes
`fortran/src/ricemath_geotech_capi.f90`, `fortran/src/ricemath_geotech_functions.f90`, `fortran/test/replay_table.f90`
and the function table of `fortran/README.md` from the C header: run it after each change of an export; never edit
these files. The settings calls are by hand in `fortran/src/ricemath_geotech_core.f90`; they call the parser of the C
library. The gate builds with `-std=f2018 -Wall -Wextra -Werror` and runs the tests, and compares the example output.

## The Excel XLL add-in (excel-xll/)

`excel-xll/` is a native Excel add-in over the C library. `tools/gen_excel_xll.py` writes `excel-xll/src/udf_list.h`, `udf_u_list.h` and `generated.c` from the C header: run it after each change of an export; never edit these files. The gate builds the add-in with mingw, checks the exports and runs `excel-xll/tests/host_test.c`; a missing tool is an error.

## The Kotlin, PHP, Swift and Visual Basic packages (kotlin/, php/, swift/, vb/)

Each folder has its package, its tests, its page and its own `gate.sh`. A task of one language changes only its folder and its generator in tools/. `tools/gate.sh` runs the `gate.sh` of a folder when it exists.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); no `include_str!` and no read_to_string of a joined file, because `cargo test --offline` must pass in a fresh clone where `tools/parts.py --write` never ran.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

## The Java jar (java/)

`java/pom.xml` is the Maven file of `com.ricemath:ricemath-geotech`; its version equals the version of Cargo.toml
(`tools/check_java_version.py`). `.github/workflows/maven.yml` builds the five native libraries, copies them to
`native/<os>-<arch>/` in the jar and publishes only for a `v` tag. The gate step `tools/gate.d/65-java-jar.sh` builds a jar
for this platform and replays the reference data from it with no library setting.
