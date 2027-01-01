Investigate reported Perl loader failures after the base merge.
Reproduce the named Rust test and Perl loader test with focused mw-test runs.
Keep the fix scoped to loader diagnostics and their regression tests.
Run focused consumers and lint checks; whole gate reserved for merge tests.
CodeGraph checkout verified; index empty, so direct repository reads used. Named Rust regression launched through mw-test.
Reproduced pre-assertion failure: Rust subprocess lacks local Perl module search path configured later by tools/gate.sh. Checking with the declared local-lib path.
