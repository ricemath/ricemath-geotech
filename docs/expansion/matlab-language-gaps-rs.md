# MATLAB language coverage

The new call is `ricemath.geotech.settings_set_fraction(s, key, num, den)`.
It returns a copy of the settings with one exact fraction and zero standard deviation.
The MEX gateway passes scalar double integers or int64 inputs to the C fraction setter.
It rejects noninteger doubles before conversion; the C library validates fraction limits and settings ranges.

Eighteen C names already have MATLAB forms: array arguments, the `settings` option,
the `calibration` option, or measured arguments with two outputs. Their names are
recorded in `docs/language-coverage.md`; no duplicate public functions are needed.

The existing MATLAB oracle replay now also exercises the seven array aliases and
explicit settings. CSR replays include the oracle's setting and its derivative for
setting uncertainty. Fraction setters replay existing config cases for both input
types. The acceptance tolerance is relative 1e-9 for the affected numerical replays.
The checks also cover invalid fractions, the exact-integer boundary, array shapes,
broadcasting and mismatched array lengths.

The focused run passed 189 scalar oracle rows (maximum relative error 1.82e-10),
104 record rows and 41 config cases, including eight direct fraction setter
replays. All seven array aliases and both CSR settings rows were exercised.
The README checks passed. The two focused test scripts completed in under two seconds.

No Rust results, C exports or unrelated language gaps change. The full repository
gate remains a merge check.
