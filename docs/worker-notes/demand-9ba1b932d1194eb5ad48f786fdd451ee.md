I will inspect the language gap checker and its Rust tests, then split the gap list by language.
I will preserve and compare every existing language/function pair during migration.
I will add focused regression tests for strict validation, selective writes, and conflict-free merges.
I will update the language ownership and conflict guidance, and run focused tests only as required by this run.
- 2026-12-31T21:13:53Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-9ba1b932d1194eb5ad48f786fdd451ee.md.
Added Rust regression tests before changing the checker; the first focused mw-test run is in progress against the old storage implementation.
mw-test does not support this Rust invocation: it passed pytest --collect-only to cargo. Running the same focused Rust target directly with the required offline, locked, low-priority build options. Implemented per-language reading and shrink-only selective writes.
Verified all four regression tests fail against the base checker and pass with the new checker (four passed in 1.20 seconds). Migrated exactly 629 pairs into 11 files with equal before/after sets; removed the obsolete file and updated ownership/conflict guidance. Checking focused lints and real repository coverage next.
Repository checker, --self-test, and --write all pass: 255 functions across 13 languages. Ruff and lint-standard checks pass without new exceptions. The full project gate remains reserved for merge tests under the run instructions.
Focused Clippy found raw-string delimiter and core-error import style findings in the new Rust harness; fixed them without exceptions and added an exact sorted-content assertion. Removed a trailing documentation blank line; rerunning the focused checks.
Final verification includes removal of pre-existing empty language files. All four Rust regressions pass; focused Clippy, Ruff, lint-standard, repository checker and self-test pass. Reconfirmed 629 preserved pairs and that --write leaves all current files and modification times unchanged. Work is complete; the full gate is intentionally left to merge tests.
