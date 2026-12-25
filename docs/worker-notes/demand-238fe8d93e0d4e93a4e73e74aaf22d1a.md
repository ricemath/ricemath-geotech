start: reading AGENTS.md, wasm/ to build wasm/js package
- 2026-12-25T23:23:25Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-238fe8d93e0d4e93a4e73e74aaf22d1a.md.
Plan: tools/gen_wasm_js.py makes wasm/js/generated.mjs, functions.mjs and index.d.ts from the C header; wasm/js/core.mjs is the generic marshaller + Settings + GeotechError.
Done: generator, core, smoke run OK. Next: package.json, node tests, tsc strict check, README user page + gate compare, gate step, CHANGELOG/PLAN.
Done: package.json, tests, README, gate step. Running gate next.
Gate GREEN. Final commit.
