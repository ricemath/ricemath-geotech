# WebAssembly bits check

The gate compares the bits of each reference row (`tests/data/*.tsv`) between the native Rust call
(`wasm/tests/native_bits.rs`, file `target/wasm-bits/native-bits.tsv`) and the call through
`wasm/ricemath_geotech.wasm` (`wasm/tests/replay.mjs`). There is no tolerance in this comparison.

Result of the first run: 187 reference rows, all bits equal, no change in `src/` was needed.

One-bit check (run once, the file was restored afterwards):

- One native result changed by one bit (`bearing.tsv` line 32, `gross_factor_of_safety`, `4008000000000000` to `4008000000000001`):
  the replay failed with `AssertionError ... bearing.tsv:32 gross_factor_of_safety ... bits`.
- One native row removed (line 5 of the native file): the replay failed with `missing native row bearing.tsv:35 net_factor_of_safety`
  (the wasm side found a row with no native row).
- With the file restored: `wasm bits: 187 reference rows compared with no tolerance`.
