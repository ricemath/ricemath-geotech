Investigate reported Perl loader failures and Rust lint finding.
Read repository rules and targeted loader tests before editing.
Fix only affected code/tests; run focused checks without the whole gate.
CodeGraph index is empty; using targeted file reads. Initial mw-test selected no tests; retrying with --full.
Focused Rust tests pass (3/3), including Perl loader regression. Replaced empty-vector assert with assert_eq to satisfy Clippy.
Clippy rejects its suggested array cast under trivial-casts; used a typed empty Vec instead. Rechecking lint and focused tests.
Final: all 3 perl_cpan Rust tests pass, including the Perl loader subprocess; formatting, workspace Clippy, repository lint and Ruff pass. Whole gate reserved for merge tests. Only assertion lint fix required in this run.
