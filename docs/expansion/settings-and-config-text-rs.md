# Expansion note: settings, constants and config text

## Public signatures

- `Error` (`#[non_exhaustive]`): `OutOfRange { argument: &'static str }`, `NotFinite { argument: &'static str }`.
- `Measured<f64>`: `fn new(f64, f64) -> Result<Self, UncertainError>`, `const fn exact(f64)`, `const fn value(&self)`,
  `const fn std_dev(&self)`.
- `WarningKind { NearLimit, OutsideCalibration }`, `Warning { kind, input }`, `Uncertain<T> { value, std_dev, warning }`,
  `Unavailable { reason }`, `Field<T>`, `UncertainError { BadStdDev, BadCorrelation, Unavailable, Plain }`,
  `Propagated<T, N> { output, gradient }`, `Budget<T> { value, from_inputs, from_settings, scatter, total, warning }`.
- `fn linear_from_log10(Measured<f64>) -> (f64, f64, f64)`;
  `fn log10_from_linear(value: f64, std_dev: f64) -> Result<Measured<f64>, UncertainError>` (first order; the
  signature is chosen here because the spec names the function only).
- Crate-private helpers: `quadrature`, `scatter_part`, `Budget::from_parts`.
- `Constants` (6 `Measured<f64>` fields, `key`, `citation`), `Constants::CODATA2022`, `KEYS`, `by_key`.
- `Settings { constants }`, `Settings::DEFAULT`, `Default`, `info() -> &'static [SettingInfo]`,
  `get(&self, &str) -> Option<Measured<f64>>`, `set(&mut self, &str, Measured<f64>) -> Result<(), ConfigError>`,
  `set_named(&mut self, &str, &str) -> Result<(), ConfigError>`, `validate(&self) -> Result<(), ConfigError>`,
  `named_set_value(&str, &str) -> Option<Measured<f64>>`.
- `Settings::apply_yaml(&mut self, &str) -> Result<usize, ConfigError>`, `apply_env_text`, `apply_env_var(&mut self, &str, &str) -> Result<bool, ConfigError>`,
  `from_yaml(&str) -> Result<Self, ConfigError>`, `yaml(&self) -> impl Display`, `fingerprint(&self) -> u64`.
- `ConfigError { kind, line, start, end }`, `ConfigErrorKind` (`#[non_exhaustive]`, 10 kinds).

## Design

One table of keys in `settings.rs` (`NUMS` and `SETS`); the two scanners (`scan_yaml`, `scan_env`) give `key, value`
items and one function applies them in four passes: check, sets, values, standard deviations. A later task adds a
setting with one entry in the table. No memory allocation; the fixed buffers hold 96 bytes of key.

## Sources read

CODATA 2022, arXiv:2409.03787, Table XXXII (`docs/sources/arxiv-2409.03787.pdf`, sha256 in PROVENANCE.md), read
directly. Readings equal to `spec/constants.tsv`: c 299 792 458; G 6.674 30(15)e-11 (value 6.67430e-11, sd 0.00015e-11);
h 6.626 070 15e-34; k 1.380 649e-23; e 1.602 176 634e-19. The table prints sigma as 5.670 374 419...e-8; the file
holds 5.6703744191844294e-08 (computed from the formula in the table), and the code uses the file. The two
readings agree in the printed digits. Each such check is `read: direct` with the locator "Table XXXII" in the citation of the set.

## Left out

- No calibration set (the list is empty, as the task says). No choice fields.
- Quoted values are accepted in the `.yml` form only as a whole value; the escape characters are not.
- A later task decides the signature of `log10_from_linear` if it needs another form.
