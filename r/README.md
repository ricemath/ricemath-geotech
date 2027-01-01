<!-- user-page -->
# ricemathgeotech (R)

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Formulas for soil mechanics (phase relations, effective stress, seepage, bearing capacity, earth pressure,
settlement, slopes, piles and liquefaction) for R. Each function takes numeric vectors (recycled) in SI units
(m, kg, s, N, Pa, rad) and the arguments `settings` and `std_dev`. The mathematics is the Rust crate
`ricemath-geotech`, called through its C library.

## Install

The package is not published. Build the C library, then install from the folder `r/`:

```sh
cargo build -p ricemath-geotech-capi
RICEMATH_CAPI_DIR=$PWD/target/debug RICEMATH_CAPI_INCLUDE=$PWD/capi/include R CMD INSTALL r
```

## Start

<!-- example -->
```r
library(ricemathgeotech)

# Vectors: the shorter inputs are recycled.
print(unit_weight_saturated(2.7, c(0.5, 0.6)))

# An uncertain result: `std_dev` is a list with one standard deviation for each input.
print(unit_weight_saturated(2.7, 0.6, std_dev = list(0.02, 0.03)))

# Settings: a new object; the default of the package stays.
s <- settings_set(settings(), "unit_weight_water", 9800)
print(unit_weight_saturated(2.7, 0.6, settings = s))

# An error is a condition of class `ricemath_geotech_error` with kind, argument and reason.
e <- tryCatch(unit_weight_saturated(2.7, NaN), ricemath_geotech_error = function(e) e)
cat(e$kind, e$argument, sep = " ", fill = TRUE)
```

Output:

<!-- output -->
```text
[1] 20920.85 20226.22
20226.22 +- 230.64
[1] 20212.5
OutOfRange void_ratio
```

## Settings

When the package loads, it reads the file of `RICEMATH_CONFIG` (a `.yml` file, section `geotech`) and the
variables `RICEMATH_GEOTECH_*`, and no other file. The parser is the one of the C library.

- `settings()` gives the defaults; `settings(default = TRUE)` gives the default of the package.
- `settings_from_file(path)` and `settings_from_env(environ)` read a file or variables on top of the defaults.
- `set_default_settings(x)` replaces the default of the package; it gives back the old one.
- `settings_get(x, key)`, `settings_set(x, key, value, std_dev)` and `settings_yaml(x)` read, change and write.
- `describe_settings(x)` says which number is in use, with unit, citation and origin.
- `settings_set_fraction(x, key, num, den)` returns a changed copy with an exact fraction and zero
  standard deviation. Both integers must have absolute value at most `2^53`; the denominator must be positive.
- `settings_validate(x)` checks every setting and returns invisible `TRUE`, or signals a settings error.
- `settings_fingerprint(x)` returns the C library's FNV-1a fingerprint as 16 lowercase hexadecimal digits,
  preserving all 64 bits. It identifies settings and is not a security hash.

## Functions

Each function and its units are in `?functions` (plain numbers, recycled) and `?arrays` (arrays, slices, texts and
records).

### Functions with arrays, slices, texts and records

A list of layers or slices is one numeric vector for each column, in the order of the table. The vectors have the
same length and at least one element; if not, the call signals a `ricemath_geotech_error` of kind `Length` or
`OutOfRange`. A choice is a text. A result of more than one number is a named list with one field for each number.

| Function | Inputs | Units | Result |
| --- | --- | --- | --- |
| `layered_vertical_stress` | `thickness`, `unit_weight`, `water_depth`, `z`, `settings` | m, N/m3, m, m | list: total, pore, effective (Pa) |
| `equivalent_permeability` | `thickness`, `k` | m, m/s | list: along, across (m/s) |
| `rankine_lateral_force` | `k`, `gamma`, `h`, `c`, `surcharge`, `active` (TRUE active, FALSE passive) | -, N/m3, m, Pa, Pa | list: top_pressure, bottom_pressure (Pa), force_kept, force_cut (N/m), arm_kept, arm_cut (m; NA when not defined) |
| `retaining_wall_stability` | `vertical`, `horizontal`, `arm_x`, `arm_y`, `b`, `base_friction`, `adhesion`, `passive` | N/m, m, rad, Pa, N/m | list: vertical, horizontal, resisting_moment, overturning_moment, overturning, sliding, eccentricity, q_max, q_min |
| `terzaghi_bearing_capacity` | `c`, `q`, `gamma`, `b`, `phi`, `shape` ("continuous", "square", "circular"), `local_shear`, `settings`, `calibration` (key of a table, for example "ufc_table_5_2"), `std_dev`, `correlation` | Pa, Pa, N/m3, m, rad | list: q_ult, term_c, term_q, term_g, nc, nq, ng, pc, pq, pg; with `std_dev` an uncertain result for q_ult |
| `fellenius_slices` | `weight`, `width`, `alpha`, `u`, `c`, `phi` | N/m, m, rad, Pa, Pa, rad | safety factor |
| `bishop_simplified_slices` | the six slice vectors, `max_iterations` (50), `tolerance` (1e-9) | as above | list: factor, iterations, converged, low_m_a |
| `circle_slices` | `height`, `beta`, `xc`, `yc`, `radius`, `x_left`, `x_right`, `gamma`, `c`, `phi`, `ru`, `n` | m, rad, N/m3, Pa | list of six vectors (the slice columns) |
| `pile_total_capacity` | `side`, `tip` | N | total capacity (N) |
| `magnitude_scaling_factor_set` | `m`, `set_key` ("nceer_msf_lower", "nceer_msf_upper") | - | factor |

The `_batch` calls of the C library have these R names. Each takes numeric vectors and recycles shorter inputs;
an empty input gives an empty result. The first invalid row signals a condition with its 1-based `index`.

| C function without prefix | R function |
| --- | --- |
| `critical_hydraulic_gradient_batch` | `critical_hydraulic_gradient` |
| `darcy_velocity_batch` | `darcy_velocity` |
| `effective_vertical_stress_batch` | `effective_vertical_stress` |
| `mohr_coulomb_shear_strength_batch` | `mohr_coulomb_shear_strength` |
| `unit_weight_dry_batch` | `unit_weight_dry` |
| `unit_weight_saturated_batch` | `unit_weight_saturated` |
| `void_ratio_from_porosity_batch` | `void_ratio_from_porosity` |

```r
s <- circle_slices(5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 6)
fellenius_slices(s$weight, s$width, s$alpha, s$u, s$c, s$phi)
bishop_simplified_slices(s$weight, s$width, s$alpha, s$u, s$c, s$phi)$factor
```

## Release notes

- 0.1.0: first version. Each function of the C library, the settings and the uncertain forms.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
