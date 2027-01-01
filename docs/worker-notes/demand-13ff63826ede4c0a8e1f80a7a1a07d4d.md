I will inspect the reported Perl loader failures and the repository requirements.
I will reproduce the focused tests before changing loader or test behavior.
I will keep the fix scoped and validate it with focused project tests; the full gate is reserved for merge tests.
The requested mw-test wrapper fails before execution because it adds --collect-only to Cargo; I am running the named Rust and Perl tests directly to reproduce the failure.
