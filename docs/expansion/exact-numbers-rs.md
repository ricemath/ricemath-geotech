# Expansion note: exact numbers stay exact (Rust)

## New signatures

- `pub const fn exact::fraction(num: i64, den: i64) -> Option<f64>` (`src/exact.rs`).
- `pub(crate) const fn exact::ratio(num: i64, den: i64) -> f64`: panics in a `const` for a refused fraction.
- `pub fn Settings::set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError>`.
- Private: `exact::parse_fraction` (the one reader of `p/q`, called by `parse_number` in `src/config.rs` for the `.yml` and the `.env` form) and `exact::text_fraction` (used by `yaml()`).

## Changed literals

None. The check `tools/check_exact_numbers.py` finds no refused literal in `src/`: each decimal literal is a number of `spec/constants.tsv`, exact in binary, or a power of ten. No result changed in any bit.

## Reference values

`tests/fixtures/exact_numbers.tsv` is made by `tools/oracle/exact_numbers.py`: 14 fractions and `stefan_boltzmann_constant` (mpmath, 60 digits). The value of `spec/constants.tsv` has the same bits as the generator (`3e6e714da26d017a`); no line was left out.

## Open

Nothing of the work list is open. `ratio` has no user yet in the library; it is covered by a unit test in `src/exact.rs`.
