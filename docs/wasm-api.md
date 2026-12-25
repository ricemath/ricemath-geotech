# WebAssembly build

The crate `ricemath-geotech-wasm` (`wasm/`, `publish = false`) builds the file `wasm/ricemath_geotech.wasm` for
`wasm32-unknown-unknown`. It uses no wasm-bindgen. The file is not in git: run `sh wasm/build.sh`.
`tools/gate.sh` builds it and stops when the Rust target is missing.

## Exports

The file exports every call of the C library (`docs/c-api.md`) under the same name `rm_geotech_<name>`: the
plain, `_with`, `_u` and budget calls, the batch calls and the settings calls. An argument of type `f64` is a
JS number. A pointer or a length is an `i32`. A call gives a status (0 is success); see the header
`capi/include/ricemath_geotech.h`.

## Memory of the caller

| Export | Use |
| --- | --- |
| `rm_wasm_alloc(len)` | Gives a zeroed block of `len` bytes, 8-byte aligned. 0 means no memory. |
| `rm_wasm_free(ptr, len)` | Takes the block back. Status 0, 64 (not a block) or 65 (wrong length). |
| `rm_wasm_block_len(ptr)` | The length of a block, or -1. |
| `rm_wasm_alloc_check(ptr, len)` | 0 when the block has at least `len` bytes, else 64 or 65. |

A wrong length gives a status and the block stays: the call never traps. The settings block needs
`rm_geotech_settings_size()` bytes. Config text goes in as UTF-8 bytes in a block; written text comes out in a
block of the size that the call gives in `needed`.

## Tests

`cargo test -p ricemath-geotech-wasm` runs the block tests on the host. `node wasm/tests/replay.mjs` replays
`tests/data/*.tsv` (the rows of plain calls) and `spec/config_cases.tsv` through the built file.

## JavaScript package

`wasm/js/` is the package `@ricemath/geotech` (not published). It wraps the exports above: the user page is
`wasm/js/README.md`. `tools/gen_wasm_js.py` writes `wasm/js/generated.mjs`, `functions.mjs` and `index.d.ts` from the
C header; run it after each change of an export (the gate checks that the files are current). The gate also runs
`tsc -p wasm/js/tsconfig.json` (strict), `node wasm/js/tests/api.test.mjs` and `node wasm/js/tests/readme.test.mjs`.
