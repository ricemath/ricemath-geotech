# Excel XLL batch forms

The add-in exposes the seven C batch exports as `RICEMATH.GEOTECH.<NAME>_BATCH`.
Each takes the scalar form's inputs as equal-length ranges and returns a column.
Dry and saturated unit weights also accept an optional settings text.

The host test replays the existing generated soil oracle rows through each batch form,
with the scalar replay tolerance (relative 1e-9 plus absolute 1e-300).
It checks two-cell output, scalar inputs, settings, mismatched lengths, empty ranges,
negative dimensions and invalid elements. The batch call returns a worksheet error
when any element is invalid. It does not expose partial C results or the bad index as cells.
No Rust formulas or C exports change.

Focused validation passed: 187 scalar oracle rows, 41 settings cases and all 254 worksheet
functions, plus the batch oracle rows reported by the host test. The Windows add-in built
successfully and all 257 expected exports were present. The generator consistency check,
language checker and its self-test, README example and generator Ruff check passed.
The full project gate is reserved for merge tests by the task instructions.
