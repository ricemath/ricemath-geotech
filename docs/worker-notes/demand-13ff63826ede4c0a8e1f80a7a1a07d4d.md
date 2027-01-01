I will inspect the reported Perl loader failures and the repository requirements.
I will reproduce the focused tests before changing loader or test behavior.
I will keep the fix scoped and validate it with focused project tests; the full gate is reserved for merge tests.
The requested mw-test wrapper fails before execution because it adds --collect-only to Cargo; I am running the named Rust and Perl tests directly to reproduce the failure.
Reproduced the Rust failure: FFI::Platypus is installed in the gate's user-local Perl module path, which is configured only after Rust tests run. The loader passes all 14 assertions with that path. Updated only the Rust child-process environment to match the gate and retain existing PERL5LIB entries.
Finished: both tests/perl_cpan.rs tests pass with default and pre-existing PERL5LIB; direct Perl loader test passes all 14 assertions. rustfmt --check and git diff --check pass. No loader implementation changed; full gate left to merge tests as instructed.
