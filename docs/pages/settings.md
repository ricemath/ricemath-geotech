# Settings

A number that a paper measured or chose is a setting with a citation. The library has the physical constants of
CODATA 2022 (`constants.gravitational_constant`, `speed_of_light`, `planck_constant`, `boltzmann_constant`,
`elementary_charge`, `stefan_boltzmann_constant`). You can change each of them in three ways.

## 1. An attribute

```rust
use ricemath_geotech::{settings::Settings, uncertain::Measured};
let mut s = Settings::DEFAULT;
s.constants.speed_of_light = Measured::exact(3.0e8);
assert!(s.validate().is_ok());
```

`s.set("constants.speed_of_light", value)` and `s.get(key)` do the same by name. The key `name_sd` is the standard
deviation of `name`. `s.set_named("constants", "codata2022")` selects a named set.

## 2. A `.yml` file

```yaml
geotech:
  constants: codata2022                      # a named set
  constants.gravitational_constant: 6.7e-11  # a number; without a _sd line it is exact
  constants.gravitational_constant_sd: 1e-14
  constants:                                 # the same with a block
    set: codata2022
    speed_of_light: 3e8
```

Call `settings.apply_yaml(&text)`. Other sections of the file are ignored. A file without the section `geotech`
sets nothing. Lists, `{a: 1}`, anchors and tags are not accepted.

## 3. `.env` lines and environment variables

```sh
RICEMATH_GEOTECH_CONSTANTS__SPEED_OF_LIGHT=3e8
RICEMATH_GEOTECH_CONSTANTS__GRAVITATIONAL_CONSTANT_SD=1e-14
```

Use `apply_env_text` for a file and `apply_env_var(name, value)` for one variable. Two underscores are a dot.

## The errors

Each error has a kind, a line (first line 1) and a byte range. Nothing changes when a call gives an error.

| Kind | Meaning |
|---|---|
| `UnknownKey` | the key is not a setting |
| `UnknownSet` | the name is not a named set of that field |
| `BadNumber` | the value is not a finite number |
| `OutOfRange` | the number is outside the range (a constant is above 0) |
| `NegativeStdDev` | a standard deviation is below 0 |
| `BadSyntax` | the line is not in the accepted form (a tab in the indent, no colon) |
| `TooDeep` | a block is deeper than two levels below the section |
| `DuplicateKey` | a key occurs two times in a `.yml` text |
| `DuplicateSection` | the section occurs two times |
| `NotSupported` | correct YAML outside the accepted subset |

`settings.yaml()` writes the settings as text and `settings.fingerprint()` gives a 64-bit FNV-1a number of that
text, to name a set of settings in a paper or a log.
