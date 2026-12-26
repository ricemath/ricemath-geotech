Plan: port settlement.rs to Ada child package, mirroring soil package; tests, coverage, docs.
- 2026-12-26T10:09:46Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-6c560da8f58340a7bca28cc5f3c55fa9.md.
- read src/settlement.rs, ada soil core/uncertainty; plan: Max_Inputs 7, Unavailable status, seam fields in Eval, Settlement_Core (hand-written evals + own erfc/expm1/log1p), generator tools/gen_ada_settlement.py, tests
- wrote settlement_core ads/adb, uncertainty seam changes; next generator + tests + compile
- docs done; running tools/gate.sh
