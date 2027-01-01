Investigate the reported uncertainty-guide failures and the explicit Rust Clippy finding.
Read repository rules and required specifications before changing source or tests.
Apply scoped fixes, then use focused checks; the full gate is reserved for merge tests.
The branch already limits Swift compilation to one frontend with two threads; the reported lint is in its regression test. Reproduce Clippy, then remove only unnecessary raw-string hashes and verify guide examples and packaging.
Reproduced needless_raw_string_hashes and removed the two unnecessary hashes; workspace Clippy now passes. mw-test fails before collecting Rust tests because it sends pytest --collect-only to cargo, so focused cargo tests and the Swift guide checker are running directly.
All five uncertainty-guide Rust tests and all three third-party-notice tests passed; fmt, lint-standard checks and Ruff also pass. The oracle confirms generated examples are current; actual Swift compilation and the focused wheel/Go notice comparison are being checked.
Actual Swift guide compilation passed under the existing 30-second timeout, and wheel/Go notice comparison passed. Rust, Python, Go and C displayed outputs match; JavaScript is blocked by the unbuilt bundled Wasm artifact, so prepare that prerequisite and check remaining languages.
Perl, R, MATLAB, PHP and Java displayed outputs also match; Kotlin is running. Building the existing offline Wasm prerequisite to retry JavaScript; no additional source fix has been needed beyond the raw-string lint correction.
