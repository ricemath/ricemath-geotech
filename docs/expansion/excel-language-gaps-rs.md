# Office.js language coverage

The eight formula functions with a C `_with` suffix use the existing Excel base names and their
optional final `settings` argument. The language coverage table records those names.

New worksheet calls (each name has the prefix `RICEMATH.GEOTECH.`):

- `SETTINGS_APPLY_YAML(settings, text)` returns the resulting YAML text.
- `SETTINGS_FINGERPRINT(settings?)` returns the 64-bit fingerprint as hexadecimal text.
- `SETTINGS_GET(settings, key)` returns one row: value and standard deviation.
- `SETTINGS_SET(settings, key, value, std_dev?)` returns the changed settings as YAML text.
- `SETTINGS_SET_FRACTION(settings, key, numerator, denominator)` returns YAML text, using the core fraction parser.
- `SETTINGS_SET_NAMED(settings, key, set_key)` returns the changed settings as YAML text.
- `SETTINGS_VALIDATE(settings?)` returns `valid`, or a cell error.
- `SETTINGS_INFO_COUNT()` returns the number of settings description entries.
- `SETTINGS_INFO(index)` returns the C description entry as a header row and value row.

The setters create a temporary settings object and free it after returning its text. They do not
change the workbook default. Metadata text comes from the loaded C interface, including its exact
flag. No Rust signatures, numerical results, or C exports change.

The focused Office.js tests replay 187 scalar oracle rows and 41 config cases, plus the bearing,
groundwater and soil record cases with explicit default settings. The numerical comparisons use
the existing relative tolerance of 1e-9. The settings tests compare values and metadata exactly
with core-generated text and the settings specification. TypeScript and README tests also pass.
No functions of this task are left out. The full project gate is reserved for merge testing.
