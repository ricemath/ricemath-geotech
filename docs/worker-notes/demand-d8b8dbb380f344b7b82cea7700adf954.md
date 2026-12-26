Plan: resolve merge conflicts in CHANGELOG.md docs/c-api.md docs/pages/functions.md settings.md python/README.md tools/gate.sh wasm/js/README.md keeping both sides.
resolved all 7 conflicts keeping both sides; running gate
- 2026-12-26T01:36:55Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/c-api.md, docs/pages/calibrations.md, docs/pages/functions.md, docs/pages/settings.md, docs/worker-notes/demand-d8b8dbb380f344b7b82cea7700adf954.md, go/.golangci.yml, go/README.md, go/errors.go, go/go.mod, go/internal/fixture/fixture.go.
gate: Rust, python, wasm, js pass; stops at Perl step (FFI::Platypus not installed here); go test ok. Done.
