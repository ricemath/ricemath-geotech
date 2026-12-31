I will inspect the language gap checker and its Rust tests, then split the gap list by language.
I will preserve and compare every existing language/function pair during migration.
I will add focused regression tests for strict validation, selective writes, and conflict-free merges.
I will update the language ownership and conflict guidance, and run focused tests only as required by this run.
- 2026-12-31T21:13:53Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-9ba1b932d1194eb5ad48f786fdd451ee.md.
Added Rust regression tests before changing the checker; the first focused mw-test run is in progress against the old storage implementation.
mw-test does not support this Rust invocation: it passed pytest --collect-only to cargo. Running the same focused Rust target directly with the required offline, locked, low-priority build options. Implemented per-language reading and shrink-only selective writes.
