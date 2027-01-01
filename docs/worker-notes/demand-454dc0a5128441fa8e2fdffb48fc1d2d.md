Investigate reported Perl loader failures after the base merge.
Reproduce the named Rust test and Perl loader test with focused mw-test runs.
Keep the fix scoped to loader diagnostics and their regression tests.
Run focused consumers and lint checks; whole gate reserved for merge tests.
CodeGraph checkout verified; index empty, so direct repository reads used. Named Rust regression launched through mw-test.
Reproduced pre-assertion failure: Rust subprocess lacks local Perl module search path configured later by tools/gate.sh. Checking with the declared local-lib path.
Confirmed all 14 Perl loader assertions pass with gate local-lib path. Updated Rust subprocess environment and added pure path-order/absent-variable regression cases.
mw-test defaults to Python affected-test selection even for Rust; use --full with the named file to disable selection. Wrapper already adds --offline.
Focused Rust run now uses mw-test --full tests/perl_cpan.rs --locked -j 2; source change passes rustfmt and diff whitespace checks.
PASS: focused Rust target, 3 tests including loader subprocess; loader has 14 passing assertions. rustfmt and git diff --check pass. Whole gate intentionally deferred to merge tests.
Complete: recorded the scoped regression fix and validation in docs/expansion/geotech-language-gaps-go-1-rs.md. All named focused tests pass; no gate, publishing, or git writes performed.
