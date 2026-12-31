# Complete npm package

`load(source?: WasmSource): Promise<void>` loads the adjacent WebAssembly module when no
source is supplied. Node uses `node:fs/promises`; browsers fetch the module URL.
`init` remains an alias, with the same explicit-source behavior.

The npm archive includes the wrapper modules, TypeScript declarations, WebAssembly,
README and licence notices. `wasm/build.sh` assembles it. The gate installs the archive
outside the checkout with npm offline, verifies its exact file list, and compares a
call with the recorded oracle-generated soil table. That comparison passes with exact
equality. Tests also cover bytes, compiled modules, responses, the browser fetch path,
and HTTP and invalid-module failures. There is no new mathematical approximation.

The npm workflow validates tag versions and uses trusted publishing only for npm-v tags.
Manual runs execute only the dry-run publish step. No package was published during this task.
A real registry publication and a real browser run are outside the local checks.
