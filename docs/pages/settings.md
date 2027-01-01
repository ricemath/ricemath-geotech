# Settings

A number that a paper measured or chose is a setting with a citation. The library has the physical constants of
CODATA 2022 (`constants.gravitational_constant`, `speed_of_light`, `planck_constant`, `boltzmann_constant`,
`elementary_charge`, `stefan_boltzmann_constant`). You can change each of them in three ways.

The library has one more setting: `unit_weight_water`, in N/m^3 (default 9806.65: 1000 kg/m^3 times the standard
gravity, exact by choice, above 0). It is a field of `Settings`, a line of a `.yml` file under `geotech:`
(`unit_weight_water: 9810`, with `unit_weight_water_sd` for a standard deviation) and the variable
`RICEMATH_GEOTECH_UNIT_WEIGHT_WATER`.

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

## Fractions in config text and `set_fraction`

An exact number can be written as a fraction `p/q` (rule file: `spec/exact.md`). The form is an optional sign, digits, `/`, digits, with no space, no point and no exponent. `q` is 1 or more, and `p` and `q` are at most 2^53. The value is the `f64` nearest to the fraction. A `_sd` line can be a fraction too. Each other text with a `/` is `BadNumber`.

In the `.yml` form:

```yaml
geotech:
  constants.gravitational_constant: 1/3
```

In the `.env` form:

```
RICEMATH_GEOTECH_CONSTANTS__GRAVITATIONAL_CONSTANT=1/3
```

In code, `Settings::set_fraction` sets a value with a standard deviation of 0:

```rust
use ricemath_geotech::settings::Settings;
let mut s = Settings::DEFAULT;
s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
assert_eq!(s.get("constants.gravitational_constant").unwrap().value(), 1.0 / 3.0);
```

`Settings::yaml()` writes an exact value as `p/q` when its decimal text has more than 15 significant digits and a fraction with `q` of at most 100000 gives the same `f64`.

## `local_shear_fraction`

Fraction of the cohesion and of tan(phi) that the Terzaghi function keeps for local shear (its argument
`local_shear`). Default 2/3 (exact, standard deviation 0). Range: above 0 and at most 1. Source: UFC 3-220-20
(16 January 2025), Table 5-4, which prints 0.67; the library keeps the fraction 2/3. Used by
`terzaghi_bearing_capacity_with`, `_u` and `_propagate`; no other bearing function uses it.

```rust
use ricemath_geotech::settings::Settings;
use ricemath_geotech::uncertain::Measured;
let mut s = Settings::DEFAULT;
s.set("local_shear_fraction", Measured::exact(0.67)).unwrap();
```

## Module `wall`

The functions of the module `wall` use no setting. The numbers in them (such as the factor 6 in the base pressure
`(V/B)(1 + 6e/B)`) are exact parts of a formula, not measured values.

## Module `settlement`

The functions of the module `settlement` use no setting. The numbers in them (the limits of the series, the two
constants of the hand form of the degree of consolidation) are parts of a formula, written as exact fractions.
The Ada library has the module `settlement` with no setting (see `ada/README.md`).

## Module `liquefaction`

`cyclic_stress_ratio_with` uses the setting `equivalent_stress_fraction` (default 0.65, exact, above 0 and at most
1): the ratio of the equivalent uniform shear stress to the peak shear stress (NIST GCR 99-777 Eq. 2.1). The key is
a field of `Settings`, a line of a `.yml` file and an environment variable like the others.

## Python

The package `pyrmathgeotech` (python/) has the same settings. `Settings()` gives the defaults;
`settings.speed_of_light`-style attributes work as `s.constants.speed_of_light = 3e8` and
`s.unit_weight_water = 9810.0`. `Settings.from_file(path)` reads a `.yml` file, `load_env_file(path)` a `.env` file,
`apply_environ()` the variables `RICEMATH_GEOTECH_*`; `RICEMATH_CONFIG=<path>` loads a file for `pyrmathgeotech.settings`.
A function takes `settings=` for one call.

`s.describe()` says which numbers are in use: for each key the value, the standard deviation, the unit, the
citation and the origin (`default`, `file <path>, line <n>`, `environment variable <NAME>` or `program`).
`s.describe(as_dict=True)` gives `{key: {"value", "std_dev", "unit", "citation", "origin"}}`. The origin of a key
that a source set to its default value stays `default`. See python/README.md.

## Excel (Office.js)

The package in `excel/` has the same settings. A function takes the optional argument `settings`: the text of a
settings file, or rows of key, value and standard deviation. `SETTINGS_DEFAULT()` gives the defaults,
`SETTINGS_FROM_FILE(text)` the settings after a file, `SETTINGS_FROM_ENV(text)` the settings after lines
`RICEMATH_GEOTECH_NAME=value`, `SETTINGS_SET_DEFAULT(settings)` sets the default of the workbook,
`SETTINGS_YAML(settings)` writes the settings as text and `SETTINGS_DESCRIBE(settings)` gives one row for each key.
The parser is the one of the C library. See excel/README.md.

## Perl

The package `Math::RiceMath::Geotech` (perl/) has the same settings in the class
`Math::RiceMath::Geotech::Settings`: `new`, `from_file`, `from_env`, `get`, `set`, `apply_yaml`, `apply_env_text`,
`yaml`, `describe` and `set_default`. The C library parses the text. See perl/README.md.

## C#

The assembly `Ricemath.Geotech` (csharp/) has the same settings. `new Settings()` gives the defaults;
`Get`, `Set`, `SetFraction`, `SetNamed`, `ApplyYaml`, `ApplyEnvText`, `Settings.FromFile`,
`Settings.FromEnvironment`, `Settings.SetDefault`, `Yaml`, `Fingerprint`, `Validate` and `Settings.Describe` are
the calls of the C library. A function that uses a setting takes an optional last argument `Settings? settings`.
See csharp/README.md.

## Java

The package `com.ricemath.geotech` (java/) has the same settings. `Settings.defaults()` gives the defaults,
`Settings.fromFile(path)` reads a `.yml` file, `Settings.fromEnvironment()` reads the variables `RICEMATH_GEOTECH_*`,
`Settings.setDefault(settings)` sets the default, `settings.yaml()` writes the settings as text and `Settings.describe()`
lists the keys with unit and source. A function takes a `Settings` as its first argument for one call. See java/README.md.

## Fortran

The Fortran package `ricemath_geotech` (`fortran/`) has the same settings. `settings_default(s)` gives the
defaults. A call that uses a setting takes the optional argument `settings=s`. `settings_get`, `settings_set`,
`settings_set_fraction` and `settings_set_named` change one key. `settings_apply_yaml`, `settings_apply_env_text`
and `settings_apply_file` read config text, `settings_apply_environment` reads the environment, and
`settings_to_yaml`, `settings_fingerprint` and `settings_describe` write the settings. `set_default_settings(s)`
sets the settings for each call without the argument. The C library parses the text, so the cases of
`spec/config_cases.tsv` give the same results as in the other languages. See fortran/README.md.

Go: `geotech.DefaultSettings()` gives the defaults. `s.ApplyYAML(text)`, `s.ApplyEnvText(text)` and `s.ApplyEnvVar(name, value)` read config text (the program reads the file and the environment), `geotech.SettingsFromYAML(text)` makes settings from text, `s.Get`, `s.Set`, `s.SetFraction` and `s.SetNamed` change one key, `s.YAML()` writes the settings, `s.Fingerprint()` identifies them and `geotech.Info()` describes them. The setting `equivalent_stress_fraction` is used by `CyclicStressRatioWith`. No wall or settlement function uses a setting. A function takes the settings in its `With` form (and the `U` and `Propagate` forms of a function that uses a setting). Go has no global default to set: pass the settings you want. `TerzaghiBearingCapacityWith` uses `local_shear_fraction` and `GroundwaterBearingCorrectionWith` uses `unit_weight_water`. See `go/README.md`.

## MATLAB and GNU Octave

The package `ricemath.geotech` (matlab/) has the same settings. `ricemath.geotech.settings_defaults()` gives the
defaults, `settings_from_file(path)` reads a `.yml` file, `settings_from_env()` the variables `RICEMATH_GEOTECH_*`,
`settings_set(s, key, value, std_dev)` changes a number and `settings(s)` makes `s` the default. A function takes the
option `'settings', s` for one call. `settings_yaml(s)` writes the settings and `settings_describe(s)` describes
them. The C library parses the text; the package opens the file. See matlab/README.md.

In Ada, `Ricemath_Geotech.Settings.Settings_Type` has the fields `Unit_Weight_Water`, `Local_Shear_Fraction` and
`Equivalent_Stress_Fraction`; `Settings.Default` has the defaults and a `_With` function takes the record first.
`Settings.Get`, `Set`, `Set_Fraction`, `Set_Named` and `Validate` give named access and validation.
`Settings.Apply_Yaml` reads caller-supplied YAML text; `Yaml` writes canonical text and `Fingerprint`
gives its FNV-1a fingerprint. `Info_Count`, `Info` and `Info_Exact` describe the settings.
The `Constants` array contains the CODATA 2022 physical constants. Metadata indices start at one.
File and environment loaders are not provided. See ada/README.md.
Excel XLL: the add-in gives the default settings, `SETTINGS_FROM_FILE`, `SETTINGS_FROM_ENV`, `SETTINGS_SET_DEFAULT`, `SETTINGS_YAML` and `SETTINGS_DESCRIBE`; it uses the parser of the C library.

## COBOL

The COBOL package (`cobol/`) has the same settings. A program calls `rm_geotech_settings_default`,
`_set`, `_get`, `_apply_yaml`, `_apply_env_text`, `_apply_env_var`, `_yaml` and `_info` of the C library
with the settings block `GT-SETTINGS-BUF`; the parser is the one of the C library. The cases of
`spec/config_cases.tsv` give the same results as in the other languages. See cobol/README.md.
`rm_geotech_settings_set_fraction` sets an exact ratio with signed 64-bit numerator and denominator;
`rm_geotech_settings_set_named` selects a named set. `rm_geotech_settings_validate` checks the block,
and `rm_geotech_settings_fingerprint` writes its unsigned 64-bit fingerprint. The
[COBOL CALL forms](../../cobol/README.md#explicit-settings-and-batch-calls) show argument order,
storage types and passing modes for these calls and the functions that take explicit settings.
