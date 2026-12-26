<!-- user-page -->
# ricemathgeotech (R)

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

## Functions

Each function and its units are in `?functions`. The functions that take arrays, text or structures
(`layered_vertical_stress`, `equivalent_permeability`, `rankine_lateral_force`, `retaining_wall_stability`,
`terzaghi_bearing_capacity`, `fellenius_slices`, `bishop_simplified_slices`, `circle_slices`,
`pile_total_capacity`, `magnitude_scaling_factor_set`) are not in the R package yet.
