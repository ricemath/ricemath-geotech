# Core lint exception cleanup

This batch completes the core Rust files bearing, config, exact, settings, settlement,
slope, soil, uncertain and wall. No public signature or exported name changes.

The baseline falls from 116 to 84 exceptions. The completed core files fall from
43 to 11. Five exceptions preserve public argument lists in bearing; slope keeps
one public argument-list exception and one conversion exception for arbitrary
caller slice lengths. Settlement retains the original bounded midpoint order to
preserve rounding. Exact retains checked integer conversions and a required
const-evaluation failure.

Correlation checks now use one checked Cholesky implementation. Variance sums keep
the original row-major arithmetic order, including zero correlations. Formula
terms and derivative arithmetic retain their order. Internal small evaluator
arrays pass by value. YAML scanning separates section, indentation and item state;
the accepted forms, atomic application and error spans remain the same.

## Validation and accuracy

Strict workspace Clippy, including all targets, passes with warnings denied.
The core also builds without default features. Existing oracle, gradient,
Monte Carlo, public result-bit, settings, exact-number and C export tests pass.
No new approximation or calibration is introduced; this batch claims no new
accuracy measurement. The public API bit replay test remains unchanged.

Rust regression tests in tests/lint_standard.rs verify the retained core reasons
and the five fixed bearing signatures. Existing baseline tests check override and
removal semantics and reject mismatched counts. The full project gate is reserved
for merge tests and was not run here.

## Files left for later cleanup

The following files lie outside this completed core batch. Counts describe their
existing exceptions; this batch does not establish that those exceptions are necessary.

| File | Exceptions |
|---|---:|
| capi/src/batch_calls.rs | 2 |
| capi/src/calls.rs | 4 |
| capi/src/calls_more.rs | 4 |
| capi/src/lib.rs | 5 |
| capi/src/uncertain_calls.rs | 3 |
| capi/tests/batch.rs | 2 |
| capi/tests/calls.rs | 9 |
| capi/tests/calls_more.rs | 6 |
| capi/tests/config_cases.rs | 5 |
| capi/tests/soname.rs | 1 |
| capi/tests/uncertain.rs | 6 |
| examples/bearing.rs | 1 |
| examples/read_config.rs | 1 |
| examples/settlement.rs | 1 |
| examples/soil.rs | 1 |
| examples/wall.rs | 1 |
| tests/bearing.rs | 3 |
| tests/liquefaction.rs | 1 |
| tests/pile.rs | 1 |
| tests/settlement.rs | 1 |
| tests/slices.rs | 3 |
| tests/slope.rs | 1 |
| tests/soil.rs | 3 |
| tests/wall.rs | 3 |
| wasm/src/lib.rs | 1 |
| wasm/tests/blocks.rs | 1 |
| wasm/tests/native_bits.rs | 3 |
