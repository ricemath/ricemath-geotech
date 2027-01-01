# Lint exception cleanup 3

Removed 59 of the base's 84 exceptions; 25 remain. No public library signatures or mathematical formulas changed.
The C boundary now documents public fields and pointer contracts, uses explicit imports, checks buffer splits,
and isolates each unsafe operation. Regression dispatch tables and independent tests replace long test functions.
Fixed-seed generators compose exact integer halves, and examples write through a fallible standard output handle.

The existing reference replay compares C and Rust output bits. The generated C header has identical declarations
to the base after comments and whitespace are removed. Integer conversion boundaries are generated in the Rust test
`fixed_seed_integer_conversion_preserves_bits`; no fixture data changed. This task adds no mathematical API or
new accuracy claim: it preserves the established bit and tolerance comparisons.

Remaining exceptions, by file:

- `capi/tests/soname.rs`: 1
- `src/bearing.rs`: 5
- `src/exact.rs`: 3
- `src/settlement.rs`: 1
- `src/slope.rs`: 2
- `tests/bearing.rs`: 3
- `tests/soil.rs`: 3
- `tests/wall.rs`: 3
- `wasm/src/lib.rs`: 1
- `wasm/tests/native_bits.rs`: 3

The full project gate was not run because this work packet reserves it for merge testing.
