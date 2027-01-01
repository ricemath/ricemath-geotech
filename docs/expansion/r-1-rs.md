# R settings and batch coverage

The R package adds these signatures:

- `settings_set_fraction(x, key, num, den)` returns a changed copy with an exact fraction.
- `settings_validate(x = settings(default = TRUE))` returns invisible `TRUE` or a settings condition.
- `settings_fingerprint(x = settings(default = TRUE))` returns 16 lowercase hexadecimal digits.

The fraction arguments are scalar numeric integers with absolute value at most `2^53`;
the denominator must be positive. The C library checks the setting range. The fingerprint
keeps all 64 bits without converting the result to an R double.

Focused R tests replayed 12 positive generated fractions from
`tests/fixtures/exact_numbers.tsv`, with identical f64 bits and zero standard deviation.
Negative fractions were rejected for the positive constant used by the replay.
Serialized settings replayed to identical fingerprints. Invalid types, shapes, nonfinite
values, nonintegers, oversized integers, denominators and keys were rejected without
changing the original settings.

The seven requested batch functions already use vectorized plain names in R. The existing
`tests/data/` replay checks those seven names against reference results with its `1e-9`
comparison tolerance and checks identical bits between scalar and vector calls. Its assertions
now require all seven names to have replayed. The coverage table and R README name each mapping.
No duplicate batch wrapper or new formula was added. Other missing R uncertainty forms
are outside this task.

The R package installed successfully and both focused R test files passed: the new settings
tests took 5.266 seconds and the existing package tests took 12.677 seconds. The Rust
coverage regression passed through `mw-test`; generator freshness, language coverage and
lint checks passed. The whole project gate is reserved for merge tests by the session rules.
