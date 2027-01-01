Inspect the R bindings and generator against the ten requested C exports.
Use existing replay data and language tests to prove the R behavior.
Update only the R task paths and generated gap list; preserve core formulas.
Run focused checks; the session forbids invoking the whole gate.
Inspection: seven batch operations already use vectorized plain R names with replay tests; three settings exports need wrappers. Next add focused tests before implementation.
- 2027-01-01T01:20:58Z launcher: no commit for 68 s; 165 s elapsed. Files changed so far: docs/worker-notes/demand-9c530461fbc34befa1a02c38e546df9c.md, tests/r_language_gaps.rs.
The new Rust coverage regression failed on the missing exports as expected; existing parity tests passed. Added settings adapters, R validation, vector-name exceptions and replay assertions; building the C boundary next.
Coverage regression now passes and the generated gap list lost exactly ten R lines. The R package installs and the new settings tests pass; existing package replay tests are running. mw-test supports Rust here but does not dispatch R tests, so focused R files use testthat directly.
Both focused R test files passed, as did the Rust regression, generator freshness and lint checks. Verified against the assigned base: exactly ten R gaps removed and no added line. Recording measured replay coverage and checking the final diff.
