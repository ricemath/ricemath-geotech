Plan: perl/ dist Math::RiceMath::Geotech via FFI::Platypus; gen with tools/gen_perl.py from header; tests; gate steps. FFI::Platypus absent here so perl tests cannot run; gate step must fail loudly if missing.
t+6m: read python pkg; design: gen_perl.py -> perl/lib/Math/RiceMath/Geotech/Functions.pm (plain-number fns, propagate for uncertain); runtime Geotech.pm, Error.pm, Settings.pm. FFI::Platypus not installed here: perl tests cannot run locally; gate fails loud if missing.
t+14m: wrote gen_perl.py, Error/Uncertain/Native/Settings.pm; next Geotech.pm runner, tests, gate, docs
t+22m: Geotech.pm + tests written; stub-syntax-checking; then gate step, README, docs
t+27m: gate steps added; remaining: README page, doc mentions, CHANGELOG, Cargo include, AGENTS
t+36m: page+docs+changelog done; docs/python.md absent (skipped); final check then finish
t+38m: AGENTS.md done. Final: perl tests NOT run (FFI::Platypus missing here).
