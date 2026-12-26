Plan: build ada/ crate (alire, gpr, root pkg, soil child pkg, AUnit tests, gate.sh), hook into tools/gate.sh, README.
Port from src/soil.rs; replay tests/data/soil.tsv. Settings/uncertainty/coverage if time allows; report PARTIAL otherwise.
- 2026-12-26T08:58:15Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-7988621d5ef84ebf89c8c8b46dfd5bb2.md.
- 2026-12-26T08:59:16Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-7988621d5ef84ebf89c8c8b46dfd5bb2.md.
soil_core, uncertainty, settings written and build; next generator for forms + tests
ada gate green locally; running doc tests; remaining: settings from text/file/env/yaml, config cases, README claims
final: soil complete (25 functions, forms), coverage test, gate step. NOT done: settings from text/file/env, set default, YAML, describe, config_cases replay, settings generator, full gate run
