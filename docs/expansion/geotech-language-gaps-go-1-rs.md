# Perl loader regression after the base merge

The Rust CPAN contract test now gives its Perl subprocess the local module path
used by the Perl gate stage. It prepends the local installation under `HOME`
and preserves inherited `PERL5LIB` entries without changing the parent environment.

No public signatures or numerical formulas changed. Numerical accuracy is
unchanged. The focused Rust target passed three tests in 0.16 seconds, including
the subprocess that checks all fourteen Perl loader assertions. The added test
checks path ordering and absent environment values.

The whole gate is left to merge tests, as required by the worker instructions.
