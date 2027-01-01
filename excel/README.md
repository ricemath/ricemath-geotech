<!-- user-page -->
# ricemath geotech for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

This package gives the formulas of `ricemath-geotech` as Excel functions. The functions are in the
namespace `RICEMATH.GEOTECH`. They cover soil mechanics: phase relations, seepage, bearing capacity,
earth pressure, settlement, slopes, piles and liquefaction. The functions call the same compiled
code as the other languages of the library, so the numbers are the same. All units are SI (m, kg, s,
N, Pa, rad, K). An angle is in radians.

## Install

The package uses Office.js custom functions. It needs Node.js 22 or newer and the TypeScript compiler.

1. Get the source folder of the library. Keep the folders `excel/` and `wasm/js/` together.
2. In the folder `excel/`, run `npm run check`. This checks the types and runs the tests.
3. Bundle `excel/src/index.ts` into the file `functions.js` of your add-in. Call
   `register(CustomFunctions)` once at load time, and put `wasm/js/ricemath_geotech.wasm` next to
   `functions.js`. Use `setWasmSource` to change where the file is loaded from.
4. Use `excel/generated/functions.json` as the metadata file and `excel/generated/manifest.xml` as the
   manifest of the add-in. Change the three addresses in the manifest to the address of your server.

The functions run in the cell. They read no file and no environment variable.

## A first call

Write this formula in a cell:

```excel
=RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY(0.25)
```
```output
0.3333333333333333
```

A range gives an array. A function that takes a list of numbers takes a range of cells.

## How to read an error

A call that fails gives an error in the cell. The message names the argument.

- `#NUM!`: a number is not finite or is outside the range of the formula, or a standard deviation or
  a correlation is not valid.
- `#VALUE!`: an argument has the wrong type, the lengths of two ranges differ, or a settings text is
  not valid.

```excel
=RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY(2)
```
```output
#NUM! OutOfRange (porosity):
```

## How to give an uncertainty

A function with the ending `_U` takes the standard deviation of each input after the inputs. It gives
one row: value, std_dev and note. The note is empty, or it says that an input is near a limit or
outside the calibration of a formula.

```excel
=RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY_U(0.25, 0.01)
```
```output
0.3333333333333333	0.017777777777777778
```

A function with the ending `_PROPAGATE` takes a range of values, a range of standard deviations and,
if you have one, a range with the correlation matrix (row by row). It gives value, std_dev, note and
then the gradient of each input. The rules are in `spec/uncertainty.md`.

## Settings

A function that uses a constant of a paper has an optional last argument `settings`. Give it as the
text of a settings file, or as a range of rows with key, value and standard deviation (a text value
selects a named set). Without it, the function uses the default of the workbook, and then the
defaults of the library. The text of the file is the format of `docs/pages/settings.md`.

| Function | What it does |
| --- | --- |
| `RICEMATH.GEOTECH.SETTINGS_DEFAULT()` | The defaults of the library as text. |
| `RICEMATH.GEOTECH.SETTINGS_FROM_FILE(file_text)` | The settings after the text of a settings file. |
| `RICEMATH.GEOTECH.SETTINGS_FROM_ENV(env_text)` | The settings after lines `RICEMATH_GEOTECH_NAME=value`. |
| `RICEMATH.GEOTECH.SETTINGS_SET_DEFAULT(settings)` | Use these settings when a call has none. Without an argument: the defaults of the library. |
| `RICEMATH.GEOTECH.SETTINGS_YAML(settings)` | The settings in use, written as text. |
| `RICEMATH.GEOTECH.SETTINGS_DESCRIBE(settings)` | One row for each key: key, value, std_dev and source. |

The functions `SETTINGS_SET`, `SETTINGS_SET_FRACTION`, `SETTINGS_SET_NAMED` and
`SETTINGS_APPLY_YAML` take the starting settings as their first argument and return new YAML text.
They leave the supplied settings and the workbook default unchanged. Give that returned text to
another settings function or to a formula's optional `settings` argument. `SETTINGS_GET` returns
one row with value and standard deviation. `SETTINGS_FINGERPRINT` returns hexadecimal text to keep
all 64 bits. `SETTINGS_VALIDATE` returns `valid`, or a cell error. `SETTINGS_INFO` takes a zero-based
index below `SETTINGS_INFO_COUNT()` and returns the entry's text fields and exact flag in two rows.

The C functions whose names end in `_with` use the base Excel function name and its optional last
`settings` argument; for example, `unit_weight_dry_with` is `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY`.

An add-in cannot read a file or the environment. Give the text of the file or the lines of the
variables to the function. In Node.js, `settingsFromFile(path)` and `settingsFromEnvironment()` of
`excel/src/node.mjs` read them for you.

## Functions

Each function takes numbers and gives numbers. A function with `?` after an input takes it as an
option. The units are those of `docs/pages/functions.md`; where the table has no unit, it shows the
words of the function.

<!-- functions -->
| Excel function | Inputs | Units of the result | Result |
| --- | --- | --- | --- |
| `RICEMATH.GEOTECH.AT_REST_COEFFICIENT` | phi, ocr | dimensionless | one number |
| `RICEMATH.GEOTECH.AT_REST_COEFFICIENT_U` | phi, ocr, phi_std_dev, ocr_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.AT_REST_COEFFICIENT_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MAX` | vertical, b, e | Pa | one number |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MAX_U` | vertical, b, e, vertical_std_dev, b_std_dev, e_std_dev | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MAX_PROPAGATE` | values, std_devs, correlation? | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MIN` | vertical, b, e | Pa | one number |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MIN_U` | vertical, b, e, vertical_std_dev, b_std_dev, e_std_dev | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MIN_PROPAGATE` | values, std_devs, correlation? | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.BISHOP_SIMPLIFIED_SLICES` | slices, max_iterations, tolerance | dimensionless; as fellenius_slices | two rows: names, values |
| `RICEMATH.GEOTECH.CENTRE_INFLUENCE_FACTOR` | l_over_b | m (no unit) | one number |
| `RICEMATH.GEOTECH.CENTRE_INFLUENCE_FACTOR_U` | l_over_b, l_over_b_std_dev | m (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CENTRE_INFLUENCE_FACTOR_PROPAGATE` | values, std_devs, correlation? | m (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CIRCLE_SLICES` | height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, n | lengths in m, gamma in N/m^3, c in Pa, angles in rad | a header row and one row for each record |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS` | q, z, a | q (Pa), z, a (m); result Pa | one number |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_U` | q, z, a, q_std_dev, z_std_dev, a_std_dev | q (Pa), z, a (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_AT` | q, z, r, a | q (Pa), z, r, a (m); result Pa | one number |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_AT_U` | q, z, r, a, q_std_dev, z_std_dev, r_std_dev, a_std_dev | q (Pa), z, r, a (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_AT_PROPAGATE` | values, std_devs, correlation? | q (Pa), z, r, a (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_PROPAGATE` | values, std_devs, correlation? | q (Pa), z, a (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CONSOLIDATION_TIME_FACTOR` | cv, t, h_dr | cv (m^2/s), t (s), h_dr (m) | one number |
| `RICEMATH.GEOTECH.CONSOLIDATION_TIME_FACTOR_U` | cv, t, h_dr, cv_std_dev, t_std_dev, h_dr_std_dev | cv (m^2/s), t (s), h_dr (m) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CONSOLIDATION_TIME_FACTOR_PROPAGATE` | values, std_devs, correlation? | cv (m^2/s), t (s), h_dr (m) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CORNER_INFLUENCE_FACTOR` | l_over_b | m (no unit) | one number |
| `RICEMATH.GEOTECH.CORNER_INFLUENCE_FACTOR_U` | l_over_b, l_over_b_std_dev | m (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CORNER_INFLUENCE_FACTOR_PROPAGATE` | values, std_devs, correlation? | m (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.COULOMB_COEFFICIENTS` | phi, delta, beta, theta | dimensionless | two rows: names, values |
| `RICEMATH.GEOTECH.COULOMB_KA` | phi, delta, beta, theta | dimensionless | one number |
| `RICEMATH.GEOTECH.COULOMB_KA_U` | phi, delta, beta, theta, phi_std_dev, delta_std_dev, beta_std_dev, theta_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.COULOMB_KA_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.COULOMB_KP` | phi, delta, beta, theta | dimensionless | one number |
| `RICEMATH.GEOTECH.COULOMB_KP_U` | phi, delta, beta, theta, phi_std_dev, delta_std_dev, beta_std_dev, theta_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.COULOMB_KP_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT` | specific_gravity, void_ratio | Critical hydraulic gradient. | one number |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT_U` | specific_gravity, void_ratio, specific_gravity_std_dev, void_ratio_std_dev | Critical hydraulic gradient. | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT_BATCH` | specific_gravity, void_ratio | Critical hydraulic gradient for `len` elements. | a column of numbers |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT_PROPAGATE` | values, std_devs, correlation? | `_propagate` form of `soil::critical_hydraulic_gradient_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null. | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO` | a_max_over_g, sigma_v, sigma_v_eff, r_d, settings? | dimensionless; stresses in Pa | one number |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO_U` | a_max_over_g, sigma_v, sigma_v_eff, r_d, a_max_over_g_std_dev, sigma_v_std_dev, sigma_v_eff_std_dev, r_d_std_dev | dimensionless; stresses in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO_PROPAGATE` | values, std_devs, correlation? | dimensionless; stresses in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO_WITH_U` | a_max_over_g, sigma_v, sigma_v_eff, r_d, a_max_over_g_std_dev, sigma_v_std_dev, sigma_v_eff_std_dev, r_d_std_dev, settings? | `_u` form of `cyclic_stress_ratio_with`; the standard deviation of the setting counts. | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DARCY_FLOW` | permeability, gradient, area | m^3/s | one number |
| `RICEMATH.GEOTECH.DARCY_FLOW_U` | permeability, gradient, area, permeability_std_dev, gradient_std_dev, area_std_dev | m^3/s | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DARCY_FLOW_PROPAGATE` | values, std_devs, correlation? | m^3/s | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DARCY_SEEPAGE` | k, i, area, porosity | m/s, m^3/s | two rows: names, values |
| `RICEMATH.GEOTECH.DARCY_VELOCITY` | permeability, gradient | m/s | one number |
| `RICEMATH.GEOTECH.DARCY_VELOCITY_U` | permeability, gradient, permeability_std_dev, gradient_std_dev | m/s | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DARCY_VELOCITY_BATCH` | permeability, gradient | m/s | a column of numbers |
| `RICEMATH.GEOTECH.DARCY_VELOCITY_PROPAGATE` | values, std_devs, correlation? | m/s | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION` | tv | tv (no unit) | one number |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_U` | tv, tv_std_dev | tv (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_AT_DEPTH` | z_over_h, tv | z/H, tv (no unit) | one number |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_AT_DEPTH_U` | z_over_h, tv, z_over_h_std_dev, tv_std_dev | z/H, tv (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_AT_DEPTH_PROPAGATE` | values, std_devs, correlation? | z/H, tv (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_HAND` | tv | tv (no unit) | one number |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_HAND_U` | tv, tv_std_dev | tv (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_HAND_PROPAGATE` | values, std_devs, correlation? | tv (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_PROPAGATE` | values, std_devs, correlation? | tv (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_SATURATION` | water_volume, void_volume | Vw, Vv (m^3) | one number |
| `RICEMATH.GEOTECH.DEGREE_OF_SATURATION_U` | water_volume, void_volume, water_volume_std_dev, void_volume_std_dev | Vw, Vv (m^3) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.DEGREE_OF_SATURATION_PROPAGATE` | values, std_devs, correlation? | Vw, Vv (m^3) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.ECCENTRICITY` | b, resisting_moment, overturning_moment, vertical | m | one number |
| `RICEMATH.GEOTECH.ECCENTRICITY_U` | b, resisting_moment, overturning_moment, vertical, b_std_dev, resisting_moment_std_dev, overturning_moment_std_dev, vertical_std_dev | m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.ECCENTRICITY_PROPAGATE` | values, std_devs, correlation? | m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.EFFECTIVE_FOOTING` | b, l, e_b, e_l | m | two rows: names, values |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS` | total_stress, pore_pressure | Pa | one number |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_U` | total_stress, pore_pressure, total_stress_std_dev, pore_pressure_std_dev | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_BATCH` | total_stress, pore_pressure | Pa | a column of numbers |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_PROPAGATE` | values, std_devs, correlation? | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.EQUIVALENT_PERMEABILITY` | thickness, k | m, m/s | two rows: names, values |
| `RICEMATH.GEOTECH.EXIT_GRADIENT_SAFETY` | critical_gradient, exit_gradient | Safety factor against the exit gradient. | one number |
| `RICEMATH.GEOTECH.EXIT_GRADIENT_SAFETY_U` | critical_gradient, exit_gradient, critical_gradient_std_dev, exit_gradient_std_dev | Safety factor against the exit gradient. | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.EXIT_GRADIENT_SAFETY_PROPAGATE` | values, std_devs, correlation? | `_propagate` form of `soil::exit_gradient_safety_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null. | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.FELLENIUS_SLICES` | slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa | one number |
| `RICEMATH.GEOTECH.GENERAL_BEARING_CAPACITY` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | Pa, N/m^3, m | two rows: names, values |
| `RICEMATH.GEOTECH.GENERAL_BEARING_CAPACITY_U` | c, q, gamma, b, nc, nq, ng, pc, pq, pg, c_std_dev, q_std_dev, gamma_std_dev, b_std_dev, nc_std_dev, nq_std_dev, ng_std_dev, pc_std_dev, pq_std_dev, pg_std_dev | Pa, N/m^3, m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.GENERAL_BEARING_CAPACITY_PROPAGATE` | values, std_devs, correlation? | Pa, N/m^3, m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.GROSS_FACTOR_OF_SAFETY` | q_ult, q_applied | Pa | one number |
| `RICEMATH.GEOTECH.GROSS_FACTOR_OF_SAFETY_U` | q_ult, q_applied, q_ult_std_dev, q_applied_std_dev | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.GROSS_FACTOR_OF_SAFETY_PROPAGATE` | values, std_devs, correlation? | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.GROUNDWATER_BEARING_CORRECTION` | gamma, gamma_sat, df, b, dw, settings? | N/m^3, m, Pa | two rows: names, values |
| `RICEMATH.GEOTECH.HANSEN_BEARING_CAPACITY` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Pa, N/m^3, m, N, rad | two rows: names, values |
| `RICEMATH.GEOTECH.HANSEN_BEARING_CAPACITY_U` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta, c_std_dev, q_std_dev, gamma_std_dev, b_std_dev, l_std_dev, df_std_dev, phi_std_dev, v_std_dev, h_std_dev, ca_std_dev, eta_std_dev, beta_std_dev | Pa, N/m^3, m, N, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.HANSEN_BEARING_CAPACITY_PROPAGATE` | values, std_devs, correlation? | Pa, N/m^3, m, N, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.IMMEDIATE_ELASTIC_SETTLEMENT` | q, b, es, nu, influence | q (Pa), b (m), es (Pa) | one number |
| `RICEMATH.GEOTECH.IMMEDIATE_ELASTIC_SETTLEMENT_U` | q, b, es, nu, influence, q_std_dev, b_std_dev, es_std_dev, nu_std_dev, influence_std_dev | q (Pa), b (m), es (Pa) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.IMMEDIATE_ELASTIC_SETTLEMENT_PROPAGATE` | values, std_devs, correlation? | q (Pa), b (m), es (Pa) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY` | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | one number |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_U` | beta, h, gamma, c, phi, beta_std_dev, h_std_dev, gamma_std_dev, c_std_dev, phi_std_dev | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_PROPAGATE` | values, std_devs, correlation? | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_WATER` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | one number |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_WATER_U` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m, beta_std_dev, h_std_dev, gamma_std_dev, gamma_sat_std_dev, gamma_w_std_dev, c_std_dev, phi_std_dev, m_std_dev | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_WATER_PROPAGATE` | values, std_devs, correlation? | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.LAYERED_VERTICAL_STRESS` | thickness, unit_weight, water_depth, z, settings? | m, N/m^3, Pa | two rows: names, values |
| `RICEMATH.GEOTECH.LINE_LOAD_STRESS` | load, x, z | load (N/m), x, z (m); result Pa | one number |
| `RICEMATH.GEOTECH.LINE_LOAD_STRESS_U` | load, x, z, load_std_dev, x_std_dev, z_std_dev | load (N/m), x, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.LINE_LOAD_STRESS_PROPAGATE` | values, std_devs, correlation? | load (N/m), x, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.LIQUEFACTION_SAFETY` | crr75, msf, csr | dimensionless | one number |
| `RICEMATH.GEOTECH.LIQUEFACTION_SAFETY_U` | crr75, msf, csr, crr75_std_dev, msf_std_dev, csr_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.LIQUEFACTION_SAFETY_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR` | m, n | dimensionless | one number |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR_U` | m, n, m_std_dev, n_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR_SET` | m, set_key | Magnitude scaling factor with a named exponent set given by its key (a text). An unknown key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`. | one number |
| `RICEMATH.GEOTECH.MEYERHOF_BEARING_CAPACITY` | c, q, gamma, b, l, df, phi, theta | Pa, N/m^3, m, rad | two rows: names, values |
| `RICEMATH.GEOTECH.MEYERHOF_BEARING_CAPACITY_U` | c, q, gamma, b, l, df, phi, theta, c_std_dev, q_std_dev, gamma_std_dev, b_std_dev, l_std_dev, df_std_dev, phi_std_dev, theta_std_dev | Pa, N/m^3, m, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MEYERHOF_BEARING_CAPACITY_PROPAGATE` | values, std_devs, correlation? | Pa, N/m^3, m, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SAFETY` | major_stress, minor_stress, cohesion, friction_angle | Pa, rad | one number |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SAFETY_U` | major_stress, minor_stress, cohesion, friction_angle, major_stress_std_dev, minor_stress_std_dev, cohesion_std_dev, friction_angle_std_dev | Pa, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SAFETY_PROPAGATE` | values, std_devs, correlation? | Pa, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH` | cohesion, effective_stress, friction_angle | Pa, rad | one number |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH_U` | cohesion, effective_stress, friction_angle, cohesion_std_dev, effective_stress_std_dev, friction_angle_std_dev | Pa, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH_BATCH` | cohesion, effective_stress, friction_angle | Pa, rad | a column of numbers |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH_PROPAGATE` | values, std_devs, correlation? | Pa, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_FORCE` | phi, delta, beta, theta, kh, kv, gamma, h | N/m | one number |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_FORCE_U` | phi, delta, beta, theta, kh, kv, gamma, h, phi_std_dev, delta_std_dev, beta_std_dev, theta_std_dev, kh_std_dev, kv_std_dev, gamma_std_dev, h_std_dev | N/m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_FORCE_PROPAGATE` | values, std_devs, correlation? | N/m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KA` | phi, delta, beta, theta, kh, kv | dimensionless | one number |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KA_U` | phi, delta, beta, theta, kh, kv, phi_std_dev, delta_std_dev, beta_std_dev, theta_std_dev, kh_std_dev, kv_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KA_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KP` | phi, delta, beta, theta, kh, kv | dimensionless | one number |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KP_U` | phi, delta, beta, theta, kh, kv, phi_std_dev, delta_std_dev, beta_std_dev, theta_std_dev, kh_std_dev, kv_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KP_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.NET_FACTOR_OF_SAFETY` | q_ult, q_applied, q0 | Pa | one number |
| `RICEMATH.GEOTECH.NET_FACTOR_OF_SAFETY_U` | q_ult, q_applied, q0, q_ult_std_dev, q_applied_std_dev, q0_std_dev | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.NET_FACTOR_OF_SAFETY_PROPAGATE` | values, std_devs, correlation? | Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.OVERTURNING_SAFETY_FACTOR` | resisting_moment, overturning_moment | dimensionless | one number |
| `RICEMATH.GEOTECH.OVERTURNING_SAFETY_FACTOR_U` | resisting_moment, overturning_moment, resisting_moment_std_dev, overturning_moment_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.OVERTURNING_SAFETY_FACTOR_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_ALLOWABLE_LOAD` | q_ult, fs | N | one number |
| `RICEMATH.GEOTECH.PILE_ALLOWABLE_LOAD_U` | q_ult, fs, q_ult_std_dev, fs_std_dev | N | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_ALLOWABLE_LOAD_PROPAGATE` | values, std_devs, correlation? | N | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_ALPHA_SIDE` | alpha, cu, p, l | N; cu in Pa, p and l in m | one number |
| `RICEMATH.GEOTECH.PILE_ALPHA_SIDE_U` | alpha, cu, p, l, alpha_std_dev, cu_std_dev, p_std_dev, l_std_dev | N; cu in Pa, p and l in m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_ALPHA_SIDE_PROPAGATE` | values, std_devs, correlation? | N; cu in Pa, p and l in m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_ALPHA_TRANSITION` | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit | one number |
| `RICEMATH.GEOTECH.PILE_ALPHA_TRANSITION_U` | su, pa, coefficient, exponent, su_std_dev, pa_std_dev, coefficient_std_dev, exponent_std_dev | dimensionless; su, pa in the same unit | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_ALPHA_TRANSITION_PROPAGATE` | values, std_devs, correlation? | dimensionless; su, pa in the same unit | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_BETA` | k, delta | dimensionless; delta in rad | one number |
| `RICEMATH.GEOTECH.PILE_BETA_U` | k, delta, k_std_dev, delta_std_dev | dimensionless; delta in rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_BETA_PROPAGATE` | values, std_devs, correlation? | dimensionless; delta in rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_BETA_SIDE` | beta, sigma_v_eff, p, l | N; sigma_v_eff in Pa, p and l in m | one number |
| `RICEMATH.GEOTECH.PILE_BETA_SIDE_U` | beta, sigma_v_eff, p, l, beta_std_dev, sigma_v_eff_std_dev, p_std_dev, l_std_dev | N; sigma_v_eff in Pa, p and l in m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_BETA_SIDE_PROPAGATE` | values, std_devs, correlation? | N; sigma_v_eff in Pa, p and l in m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_BLOCK_CAPACITY` | b, l, z, side_shear, base_resistance | N; lengths in m, stresses in Pa | one number |
| `RICEMATH.GEOTECH.PILE_BLOCK_CAPACITY_U` | b, l, z, side_shear, base_resistance, b_std_dev, l_std_dev, z_std_dev, side_shear_std_dev, base_resistance_std_dev | N; lengths in m, stresses in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_BLOCK_CAPACITY_PROPAGATE` | values, std_devs, correlation? | N; lengths in m, stresses in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_GROUP_CAPACITY` | n, single, efficiency, block | N | one number |
| `RICEMATH.GEOTECH.PILE_GROUP_CAPACITY_U` | n, single, efficiency, block, n_std_dev, single_std_dev, efficiency_std_dev, block_std_dev | N | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_GROUP_CAPACITY_PROPAGATE` | values, std_devs, correlation? | N | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_TIP` | area, c, nc, sigma_v_eff, nq | N; area in m^2, stresses in Pa | one number |
| `RICEMATH.GEOTECH.PILE_TIP_U` | area, c, nc, sigma_v_eff, nq, area_std_dev, c_std_dev, nc_std_dev, sigma_v_eff_std_dev, nq_std_dev | N; area in m^2, stresses in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_TIP_PROPAGATE` | values, std_devs, correlation? | N; area in m^2, stresses in Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PILE_TOTAL_CAPACITY` | side, tip | N | one number |
| `RICEMATH.GEOTECH.POINT_LOAD_STRESS` | load, r, z | load (N), r, z (m); result Pa | one number |
| `RICEMATH.GEOTECH.POINT_LOAD_STRESS_U` | load, r, z, load_std_dev, r_std_dev, z_std_dev | load (N), r, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.POINT_LOAD_STRESS_PROPAGATE` | values, std_devs, correlation? | load (N), r, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOID_RATIO` | void_ratio | n (-), e (-) | one number |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOID_RATIO_U` | void_ratio, void_ratio_std_dev | n (-), e (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOID_RATIO_PROPAGATE` | values, std_devs, correlation? | n (-), e (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOLUMES` | void_volume, total_volume | Vv, V (m^3) | one number |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOLUMES_U` | void_volume, total_volume, void_volume_std_dev, total_volume_std_dev | Vv, V (m^3) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOLUMES_PROPAGATE` | values, std_devs, correlation? | Vv, V (m^3) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PRIMARY_CONSOLIDATION_SETTLEMENT` | h, e0, cc, cr, sigma0, d_sigma, pc | h (m), stresses (Pa) | one number |
| `RICEMATH.GEOTECH.PRIMARY_CONSOLIDATION_SETTLEMENT_U` | h, e0, cc, cr, sigma0, d_sigma, pc, h_std_dev, e0_std_dev, cc_std_dev, cr_std_dev, sigma0_std_dev, d_sigma_std_dev, pc_std_dev | h (m), stresses (Pa) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.PRIMARY_CONSOLIDATION_SETTLEMENT_PROPAGATE` | values, std_devs, correlation? | h (m), stresses (Pa) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RANKINE_COEFFICIENTS` | phi, beta | dimensionless | two rows: names, values |
| `RICEMATH.GEOTECH.RANKINE_KA` | phi, beta | dimensionless | one number |
| `RICEMATH.GEOTECH.RANKINE_KA_U` | phi, beta, phi_std_dev, beta_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RANKINE_KA_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RANKINE_KP` | phi, beta | dimensionless | one number |
| `RICEMATH.GEOTECH.RANKINE_KP_U` | phi, beta, phi_std_dev, beta_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RANKINE_KP_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RANKINE_LATERAL_FORCE` | k, gamma, h, c, surcharge, active | Pa, N/m, m | two rows: names, values |
| `RICEMATH.GEOTECH.RANKINE_TENSION_CRACK_DEPTH` | c, gamma, ka | m | one number |
| `RICEMATH.GEOTECH.RANKINE_TENSION_CRACK_DEPTH_U` | c, gamma, ka, c_std_dev, gamma_std_dev, ka_std_dev | m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RANKINE_TENSION_CRACK_DEPTH_PROPAGATE` | values, std_devs, correlation? | m | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RECTANGULAR_CORNER_STRESS` | q, b, l, z | q (Pa), b, l, z (m); result Pa | one number |
| `RICEMATH.GEOTECH.RECTANGULAR_CORNER_STRESS_U` | q, b, l, z, q_std_dev, b_std_dev, l_std_dev, z_std_dev | q (Pa), b, l, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RECTANGULAR_CORNER_STRESS_PROPAGATE` | values, std_devs, correlation? | q (Pa), b, l, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RECTANGULAR_LOAD_STRESS` | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa | one number |
| `RICEMATH.GEOTECH.RECTANGULAR_LOAD_STRESS_U` | q, b, l, x, y, z, q_std_dev, b_std_dev, l_std_dev, x_std_dev, y_std_dev, z_std_dev | q (Pa), b, l, x, y, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RECTANGULAR_LOAD_STRESS_PROPAGATE` | values, std_devs, correlation? | q (Pa), b, l, x, y, z (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY` | e, e_max, e_min | e (-) | two rows: names, values |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY_U` | void_ratio, e_max, e_min, void_ratio_std_dev, e_max_std_dev, e_min_std_dev | e (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY_PROPAGATE` | values, std_devs, correlation? | e (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY_VALUE` | void_ratio, e_max, e_min | Relative density as a number. | one number |
| `RICEMATH.GEOTECH.RETAINING_WALL_STABILITY` | forces, b, base_friction, adhesion, passive | N/m, N m/m, Pa | two rows: names, values |
| `RICEMATH.GEOTECH.SATURATION_FROM_WATER_CONTENT` | water_content, specific_gravity, void_ratio | all (-) | one number |
| `RICEMATH.GEOTECH.SATURATION_FROM_WATER_CONTENT_U` | water_content, specific_gravity, void_ratio, water_content_std_dev, specific_gravity_std_dev, void_ratio_std_dev | all (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.SATURATION_FROM_WATER_CONTENT_PROPAGATE` | values, std_devs, correlation? | all (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.SECONDARY_COMPRESSION_SETTLEMENT` | c_alpha, e_p, h, t1, t2 | h (m), t1, t2 (same unit) | one number |
| `RICEMATH.GEOTECH.SECONDARY_COMPRESSION_SETTLEMENT_U` | c_alpha, e_p, h, t1, t2, c_alpha_std_dev, e_p_std_dev, h_std_dev, t1_std_dev, t2_std_dev | h (m), t1, t2 (same unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.SECONDARY_COMPRESSION_SETTLEMENT_PROPAGATE` | values, std_devs, correlation? | h (m), t1, t2 (same unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.SEEPAGE_VELOCITY` | permeability, gradient, porosity | m/s | one number |
| `RICEMATH.GEOTECH.SEEPAGE_VELOCITY_U` | permeability, gradient, porosity, permeability_std_dev, gradient_std_dev, porosity_std_dev | m/s | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.SEEPAGE_VELOCITY_PROPAGATE` | values, std_devs, correlation? | m/s | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.SLIDING_SAFETY_FACTOR` | vertical, base_friction, adhesion, b, passive, horizontal | dimensionless | one number |
| `RICEMATH.GEOTECH.SLIDING_SAFETY_FACTOR_U` | vertical, base_friction, adhesion, b, passive, horizontal, vertical_std_dev, base_friction_std_dev, adhesion_std_dev, b_std_dev, passive_std_dev, horizontal_std_dev | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.SLIDING_SAFETY_FACTOR_PROPAGATE` | values, std_devs, correlation? | dimensionless | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.STRIP_LOAD_STRESS` | q, x, z, b | q (Pa), x, z, b (m); result Pa | one number |
| `RICEMATH.GEOTECH.STRIP_LOAD_STRESS_U` | q, x, z, b, q_std_dev, x_std_dev, z_std_dev, b_std_dev | q (Pa), x, z, b (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.STRIP_LOAD_STRESS_PROPAGATE` | values, std_devs, correlation? | q (Pa), x, z, b (m); result Pa | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY` | c, q, gamma, b, phi, shape, local_shear, settings? | Pa, N/m^3, m, rad | two rows: names, values |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY_U` | c, q, gamma, b, phi, shape, local_shear, c_std_dev, q_std_dev, gamma_std_dev, b_std_dev, phi_std_dev, settings? | Pa, N/m^3, m, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY_PROPAGATE` | values, std_devs, correlation?, shape, local_shear, settings? | Pa, N/m^3, m, rad | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY_TABLE` | set_key, c, q, gamma, b, phi, shape, local_shear, settings? | Terzaghi bearing capacity with the settings and a calibration set of Table 5-2 given by its key (a text). An unknown key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`. | two rows: names, values |
| `RICEMATH.GEOTECH.TIME_FACTOR_FROM_DEGREE` | u | u (no unit) | one number |
| `RICEMATH.GEOTECH.TIME_FACTOR_FROM_DEGREE_U` | u, u_std_dev | u (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.TIME_FACTOR_FROM_DEGREE_PROPAGATE` | values, std_devs, correlation? | u (no unit) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT` | specific_gravity, void_ratio, settings? | N/m^3 | one number |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT_U` | specific_gravity, void_ratio, specific_gravity_std_dev, void_ratio_std_dev, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT_PROPAGATE` | values, std_devs, correlation?, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY` | specific_gravity, void_ratio, settings? | N/m^3 | one number |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY_U` | specific_gravity, void_ratio, specific_gravity_std_dev, void_ratio_std_dev, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY_BATCH` | specific_gravity, void_ratio, settings? | N/m^3 | a column of numbers |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY_PROPAGATE` | values, std_devs, correlation?, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST` | specific_gravity, void_ratio, saturation, settings? | N/m^3 | one number |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST_U` | specific_gravity, void_ratio, saturation, specific_gravity_std_dev, void_ratio_std_dev, saturation_std_dev, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST_PROPAGATE` | values, std_devs, correlation?, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED` | specific_gravity, void_ratio, settings? | N/m^3 | one number |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED_U` | specific_gravity, void_ratio, specific_gravity_std_dev, void_ratio_std_dev, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED_BATCH` | specific_gravity, void_ratio, settings? | N/m^3 | a column of numbers |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED_PROPAGATE` | values, std_devs, correlation?, settings? | N/m^3 | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.UNIT_WEIGHTS` | gs, e, s, settings? | N/m^3 | two rows: names, values |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY` | porosity | e (-), n (-) | one number |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY_U` | porosity, porosity_std_dev | e (-), n (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY_BATCH` | porosity | e (-), n (-) | a column of numbers |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY_PROPAGATE` | values, std_devs, correlation? | e (-), n (-) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_VOLUMES` | void_volume, solid_volume | Vv, Vs (m^3) | one number |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_VOLUMES_U` | void_volume, solid_volume, void_volume_std_dev, solid_volume_std_dev | Vv, Vs (m^3) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_VOLUMES_PROPAGATE` | values, std_devs, correlation? | Vv, Vs (m^3) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.WATER_CONTENT` | water_mass, solid_mass | mw, ms (kg) | one number |
| `RICEMATH.GEOTECH.WATER_CONTENT_U` | water_mass, solid_mass, water_mass_std_dev, solid_mass_std_dev | mw, ms (kg) | one row: value, std_dev, note (a propagate row adds the gradient) |
| `RICEMATH.GEOTECH.WATER_CONTENT_PROPAGATE` | values, std_devs, correlation? | mw, ms (kg) | one row: value, std_dev, note (a propagate row adds the gradient) |

- `RICEMATH.GEOTECH.SETTINGS_DEFAULT()`: The settings of the library as config text (YAML), without a default of the workbook.
- `RICEMATH.GEOTECH.SETTINGS_YAML(settings)`: The settings in use as config text (YAML).
- `RICEMATH.GEOTECH.SETTINGS_FROM_FILE(file_text)`: The settings after the text of a settings file, as config text (YAML).
- `RICEMATH.GEOTECH.SETTINGS_FROM_ENV(env_text)`: The settings after the variables RICEMATH_GEOTECH_*, as config text (YAML).
- `RICEMATH.GEOTECH.SETTINGS_SET_DEFAULT(settings)`: Use these settings for each later call that has no settings argument. Empty: back to the library defaults.
- `RICEMATH.GEOTECH.SETTINGS_DESCRIBE(settings)`: One row for each key: key, value, standard deviation and source.
- `RICEMATH.GEOTECH.SETTINGS_APPLY_YAML(settings, text)`: Apply YAML text to the supplied settings; return the resulting settings text.
- `RICEMATH.GEOTECH.SETTINGS_FINGERPRINT(settings)`: The 64-bit settings fingerprint as hexadecimal text, without rounding.
- `RICEMATH.GEOTECH.SETTINGS_GET(settings, key)`: One row: value and standard deviation of a numeric key.
- `RICEMATH.GEOTECH.SETTINGS_SET(settings, key, value, std_dev)`: Set a numeric key and return settings text; omitted standard deviation means zero.
- `RICEMATH.GEOTECH.SETTINGS_SET_FRACTION(settings, key, numerator, denominator)`: Set an exact fraction and return settings text; integer magnitudes are at most 2^53 and the denominator is positive.
- `RICEMATH.GEOTECH.SETTINGS_SET_NAMED(settings, key, set_key)`: Select a named set and return settings text.
- `RICEMATH.GEOTECH.SETTINGS_VALIDATE(settings)`: Return valid when the settings pass validation; otherwise return a cell error.
- `RICEMATH.GEOTECH.SETTINGS_INFO_COUNT()`: The number of settings description entries.
- `RICEMATH.GEOTECH.SETTINGS_INFO(index)`: A zero-based settings description entry: header row then key, unit, citation, locator, text and exact flag.
<!-- /functions -->

## Release notes

- 0.1.0: first version. Custom functions for each function of the C library, the forms `_U` and
  `_PROPAGATE`, the batch forms, and the settings functions. A function with a range of records
  (the slices of a slope) takes one row for each record.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
