<!-- user-page -->
# ricemath.geotech for MATLAB and GNU Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Formulas for soil mechanics: phase relations, effective stress, seepage, bearing capacity, earth pressure,
settlement, slopes, piles and liquefaction. The mathematics is the C library of `ricemath-geotech`; this package
calls it through one MEX file. Units are SI (m, kg, s, N, Pa, rad). Angles are in radians.

## Install from the source folder

You need `cargo` (to build the C library), a C compiler, and GNU Octave with `mkoctfile`.

```sh
sh matlab/build.sh matlab/build
```

Then, in Octave, add two folders to the path:

```matlab
addpath('matlab/build');   % the MEX file ricemath_geotech_mex
addpath('matlab');         % the package +ricemath/+geotech
```

Call each function as `ricemath.geotech.<name>(...)`.

## Example

<!-- example -->
```matlab
v = ricemath.geotech.unit_weight_saturated(2.7, 0.6);
printf('%.1f\n', v);
m = ricemath.geotech.measured(2.7, 0.02);
[v, u] = ricemath.geotech.unit_weight_saturated(m, ricemath.geotech.measured(0.6, 0.05));
printf('%.1f +- %.1f\n', v, u.std_dev);
printf('%.4f %.4f\n', ricemath.geotech.void_ratio_from_porosity([0.2 0.5]));
try
    ricemath.geotech.void_ratio_from_porosity(1.5);
catch err
    disp(err.identifier);
    disp(regexprep(err.message, '^\w+: ', ''));
end
```

Output:

```output
20226.2
20226.2 +- 347.9
0.2500 1.0000
ricemath:geotech:out_of_range
porosity: out_of_range
```

An argument that is an array gives an array: the function works on each element. A single number is used for every
element. All arrays must have the same size.

## How to read an error

An error has the identifier `ricemath:geotech:<kind>`. The message names the argument that is wrong (and the element
number when you gave an array). The kinds are `out_of_range`, `not_finite`, `bad_std_dev`, `bad_correlation`,
`unavailable`, `length` and, for settings, `unknown_key`, `unknown_set`, `bad_number`, `negative_std_dev`,
`bad_syntax`, `too_deep`, `duplicate_key`, `duplicate_section` and `not_supported`. A settings error from a file
also gives the line number.

## How to give an uncertainty

Make a measured number with `ricemath.geotech.measured(value, std_dev)` and give it in place of a plain number.
Ask for two outputs: the first is the value, the second is a struct with `std_dev`, `warning` (empty,
`near_limit` or `outside_calibration`) and `warning_input` (the input that caused the warning).

```matlab
[v, u] = ricemath.geotech.effective_vertical_stress( ...
    ricemath.geotech.measured(100e3, 3e3), ricemath.geotech.measured(40e3, 4e3));
```

Two outputs without a measured argument give a standard deviation of 0. To state that the inputs are
correlated, add the option `'correlation', R`, where R is the square matrix of correlations (one row and column for
each input, ones on the diagonal). Use single numbers in this form. The struct then has a field `gradient`: the
derivatives of the result with respect to each input. The rules are the rules of the library: standard
deviations are not negative, and R must be symmetric with values from -1 to 1.

## Settings

A function that uses a constant of a paper takes the option `'settings', s`. Without it, the function uses
`ricemath.geotech.settings()`, the current default.

| Call | What it does |
| --- | --- |
| `ricemath.geotech.settings_defaults()` | The settings as shipped. |
| `ricemath.geotech.settings()` | The settings that a call uses when it has no `'settings'` option. |
| `ricemath.geotech.settings(s)` | Make `s` the default. |
| `ricemath.geotech.settings_from_file(path)` | The defaults with the section `geotech` of a `.yml` file. |
| `ricemath.geotech.settings_from_env()` | The defaults with the variables `RICEMATH_GEOTECH_*`. |
| `ricemath.geotech.settings_apply_yaml(s, text)` | Apply the text of a `.yml` file. |
| `ricemath.geotech.settings_apply_env_text(s, text)` | Apply the lines of a `.env` file. |
| `ricemath.geotech.settings_set(s, key, value, std_dev)` | A new settings value with one number changed. A text instead of the number takes a named set. |
| `ricemath.geotech.settings_set_fraction(s, key, num, den)` | A new settings value with the exact fraction `num/den` and zero standard deviation. Use real scalar double integers or `int64`, at most 2^53 in magnitude, with a positive denominator. |
| `ricemath.geotech.settings_get(s, key)` | The value and standard deviation of a key. |
| `ricemath.geotech.settings_yaml(s)` | The settings as the text of a `.yml` file. |
| `ricemath.geotech.settings_fingerprint(s)` | A fingerprint of the settings (16 hex digits). |
| `ricemath.geotech.settings_validate(s)` | True when all settings are in range. |
| `ricemath.geotech.settings_describe(s)` | A struct array with key, value, std_dev, unit, citation, locator and text; with no output it prints them. |

The order is: shipped defaults, then a file, then the environment, then the program, then the option of one call.
A variable name is `RICEMATH_GEOTECH_` and the key in capitals, with `__` for each `.` of the key (for example
`RICEMATH_GEOTECH_CONSTANTS__SPEED_OF_LIGHT`); add `_SD` for the standard deviation.

## Functions

Each function takes plain numbers in the order shown, in the unit shown. The column Forms shows `settings`
(the option `'settings'`), `u` (two outputs with measured inputs) and `corr` (the option `'correlation'`).
The words for each module are in `docs/pages/functions.md`.

<!-- functions -->
| Function | Inputs | Unit of the result | Forms |
| --- | --- | --- | --- |
| `at_rest_coefficient` | phi, ocr | dimensionless | u, corr |
| `base_pressure_max` | vertical, b, e | Pa | u, corr |
| `base_pressure_min` | vertical, b, e | Pa | u, corr |
| `centre_influence_factor` | l_over_b | m (no unit) | u, corr |
| `circular_load_stress` | q, z, a | q (Pa), z, a (m); result Pa | u, corr |
| `circular_load_stress_at` | q, z, r, a | q (Pa), z, r, a (m); result Pa | u, corr |
| `consolidation_time_factor` | cv, t, h_dr | cv (m^2/s), t (s), h_dr (m) | u, corr |
| `corner_influence_factor` | l_over_b | m (no unit) | u, corr |
| `coulomb_ka` | phi, delta, beta, theta | dimensionless | u, corr |
| `coulomb_kp` | phi, delta, beta, theta | dimensionless | u, corr |
| `critical_hydraulic_gradient` | specific_gravity, void_ratio | - | u, corr |
| `cyclic_stress_ratio` | a_max_over_g, sigma_v, sigma_v_eff, r_d | dimensionless; stresses in Pa | settings, u, corr |
| `darcy_flow` | permeability, gradient, area | m^3/s | u, corr |
| `darcy_velocity` | permeability, gradient | m/s | u, corr |
| `degree_of_consolidation` | tv | tv (no unit) | u, corr |
| `degree_of_consolidation_at_depth` | z_over_h, tv | z/H, tv (no unit) | u, corr |
| `degree_of_consolidation_hand` | tv | tv (no unit) | u, corr |
| `degree_of_saturation` | water_volume, void_volume | Vw, Vv (m^3) | u, corr |
| `eccentricity` | b, resisting_moment, overturning_moment, vertical | m | u, corr |
| `effective_vertical_stress` | total_stress, pore_pressure | Pa | u, corr |
| `exit_gradient_safety` | critical_gradient, exit_gradient | - | u, corr |
| `gross_factor_of_safety` | q_ult, q_applied | Pa | u, corr |
| `immediate_elastic_settlement` | q, b, es, nu, influence | q (Pa), b (m), es (Pa) | u, corr |
| `infinite_slope_safety` | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | u, corr |
| `infinite_slope_safety_water` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | u, corr |
| `line_load_stress` | load, x, z | load (N/m), x, z (m); result Pa | u, corr |
| `liquefaction_safety` | crr75, msf, csr | dimensionless | u, corr |
| `magnitude_scaling_factor` | m, n | dimensionless | u, corr |
| `mohr_coulomb_safety` | major_stress, minor_stress, cohesion, friction_angle | Pa, rad | u, corr |
| `mohr_coulomb_shear_strength` | cohesion, effective_stress, friction_angle | Pa, rad | u, corr |
| `mononobe_okabe_force` | phi, delta, beta, theta, kh, kv, gamma, h | N/m | u, corr |
| `mononobe_okabe_ka` | phi, delta, beta, theta, kh, kv | dimensionless | u, corr |
| `mononobe_okabe_kp` | phi, delta, beta, theta, kh, kv | dimensionless | u, corr |
| `net_factor_of_safety` | q_ult, q_applied, q0 | Pa | u, corr |
| `overturning_safety_factor` | resisting_moment, overturning_moment | dimensionless | u, corr |
| `pile_allowable_load` | q_ult, fs | N | u, corr |
| `pile_alpha_side` | alpha, cu, p, l | N; cu in Pa, p and l in m | u, corr |
| `pile_alpha_transition` | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit | u, corr |
| `pile_beta` | k, delta | dimensionless; delta in rad | u, corr |
| `pile_beta_side` | beta, sigma_v_eff, p, l | N; sigma_v_eff in Pa, p and l in m | u, corr |
| `pile_block_capacity` | b, l, z, side_shear, base_resistance | N; lengths in m, stresses in Pa | u, corr |
| `pile_group_capacity` | n, single, efficiency, block | N | u, corr |
| `pile_tip` | area, c, nc, sigma_v_eff, nq | N; area in m^2, stresses in Pa | u, corr |
| `point_load_stress` | load, r, z | load (N), r, z (m); result Pa | u, corr |
| `porosity_from_void_ratio` | void_ratio | n (-), e (-) | u, corr |
| `porosity_from_volumes` | void_volume, total_volume | Vv, V (m^3) | u, corr |
| `primary_consolidation_settlement` | h, e0, cc, cr, sigma0, d_sigma, pc | h (m), stresses (Pa) | u, corr |
| `rankine_ka` | phi, beta | dimensionless | u, corr |
| `rankine_kp` | phi, beta | dimensionless | u, corr |
| `rankine_tension_crack_depth` | c, gamma, ka | m | u, corr |
| `rectangular_corner_stress` | q, b, l, z | q (Pa), b, l, z (m); result Pa | u, corr |
| `rectangular_load_stress` | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa | u, corr |
| `relative_density_value` | void_ratio, e_max, e_min | see the help text | - |
| `saturation_from_water_content` | water_content, specific_gravity, void_ratio | all (-) | u, corr |
| `secondary_compression_settlement` | c_alpha, e_p, h, t1, t2 | h (m), t1, t2 (same unit) | u, corr |
| `seepage_velocity` | permeability, gradient, porosity | m/s | u, corr |
| `sliding_safety_factor` | vertical, base_friction, adhesion, b, passive, horizontal | dimensionless | u, corr |
| `strip_load_stress` | q, x, z, b | q (Pa), x, z, b (m); result Pa | u, corr |
| `time_factor_from_degree` | u | u (no unit) | u, corr |
| `unit_weight_buoyant` | specific_gravity, void_ratio | N/m^3 | settings, u, corr |
| `unit_weight_dry` | specific_gravity, void_ratio | N/m^3 | settings, u, corr |
| `unit_weight_moist` | specific_gravity, void_ratio, saturation | N/m^3 | settings, u, corr |
| `unit_weight_saturated` | specific_gravity, void_ratio | N/m^3 | settings, u, corr |
| `void_ratio_from_porosity` | porosity | e (-), n (-) | u, corr |
| `void_ratio_from_volumes` | void_volume, solid_volume | Vv, Vs (m^3) | u, corr |
| `water_content` | water_mass, solid_mass | mw, ms (kg) | u, corr |
<!-- /functions -->

### Functions with arrays, texts, choices and records

These functions take a list of layers or slices as one array for each column, as `python/` takes a list of
objects. The arrays of one call have the same length; the error kind is `length` when they differ, and an empty
array is an error. A choice is a name in text (`'continuous'`, `'square'`, `'circular'`; `'active'`, `'passive'`).
A function with a record result gives a struct with one named field for each number. Errors, the option
`'settings'` and uncertain numbers are as above; the option `'calibration'` takes the key of a calibration set.
With measured inputs and two outputs, the first output is the first number of the record (`q_ult`, or `value`
for `relative_density`) and the second is the uncertain result.

<!-- records -->
| Function | Inputs and units | Result | Forms |
| --- | --- | --- | --- |
| `bishop_simplified_slices` | weight, width, alpha, u, c, phi, max_iterations, tolerance: as fellenius_slices; max_iterations (default 50), tolerance (default 1e-9) | record: factor (1), iterations, converged (0 or 1), low_m_a (0 or 1) | - |
| `circle_slices` | height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, n: m, rad, N/m3, Pa; n is the number of slices | record of n-by-1 arrays: weight, width, alpha, u, c, phi (the inputs of fellenius_slices) | - |
| `coulomb_coefficients` | phi, delta, beta, theta: rad | record: ka, kp (1) | - |
| `darcy_seepage` | k, i, area, porosity: k m/s, i 1, area m2, porosity 1 | record: velocity (m/s), flow (m3/s), seepage_velocity (m/s) | - |
| `effective_footing` | b, l, e_b, e_l: m | record: b, l (m) | - |
| `equivalent_permeability` | thickness, k: thickness m, k m/s (one array each) | record: along, across (m/s) | - |
| `fellenius_slices` | weight, width, alpha, u, c, phi: weight N/m, width m, alpha rad, u Pa, c Pa, phi rad (one array each, one row for each slice) | number: the safety factor (1) | - |
| `general_bearing_capacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg: Pa, N/m3, m, factors 1 | record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1) | u, corr |
| `groundwater_bearing_correction` | gamma, gamma_sat, df, b, dw: N/m3, m | record: surcharge (Pa), weight (N/m3) | settings |
| `hansen_bearing_capacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta: Pa, N/m3, m, rad | record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1) | u, corr |
| `layered_vertical_stress` | thickness, unit_weight, water_depth, z: thickness m, unit_weight N/m3 (one array each), water_depth m, z m | record: total, pore, effective (Pa) | settings |
| `magnitude_scaling_factor_set` | m, calibration: m 1, calibration: key of the set (text) | number: factor (1) | - |
| `meyerhof_bearing_capacity` | c, q, gamma, b, l, df, phi, theta: Pa, N/m3, m, rad | record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1) | u, corr |
| `pile_total_capacity` | side, tip: side N (an array), tip N | number: total capacity (N) | - |
| `rankine_coefficients` | phi, beta: rad | record: ka, kp (1) | - |
| `rankine_lateral_force` | k, gamma, h, c, surcharge, state: k 1, gamma N/m3, h m, c Pa, surcharge Pa, state 'active' or 'passive' | record: top_pressure, bottom_pressure (Pa), force_kept, force_cut (N/m), arm_kept, arm_cut (m, NaN when not defined) | - |
| `relative_density` | e, e_max, e_min: 1 | record: value (1), outside_limits (0 or 1) | u, corr |
| `retaining_wall_stability` | vertical, horizontal, arm_x, arm_y, b, base_friction, adhesion, passive: vertical, horizontal N/m and arm_x, arm_y m (one array each, one row for each force), b m, base_friction 1, adhesion Pa, passive N/m | record: vertical, horizontal (N/m), resisting_moment, overturning_moment (N m/m), overturning, sliding (1), eccentricity (m), q_max, q_min (Pa) | - |
| `terzaghi_bearing_capacity` | c, q, gamma, b, phi, shape, local_shear: c Pa, q Pa, gamma N/m3, b m, phi rad, shape 'continuous', 'square' or 'circular', local_shear 0 or 1 | record: q_ult, term_c, term_q, term_g (Pa), nc, nq, ng, pc, pq, pg (1) | settings, u, corr, calibration |
| `unit_weights` | gs, e, s: gs, e, s: 1 | record: dry, moist, saturated, buoyant (N/m3) | settings |
<!-- /records -->

Example with three slices (one array for each column):

<!-- example-slices -->
```matlab
w = [5e4; 8e4; 6e4];  b = [2; 2; 2];  a = [0.698; 0.436; 0.140];
u = [5e3; 1.2e4; 9e3];  c = [4e3; 4e3; 6e3];  phi = [0.489; 0.489; 0.524];
printf('%.4f\n', ricemath.geotech.fellenius_slices(w, b, a, u, c, phi));
r = ricemath.geotech.bishop_simplified_slices(w, b, a, u, c, phi);
printf('%.4f %d\n', r.factor, r.converged);
s = ricemath.geotech.layered_vertical_stress([2; 3], [18000; 19000], 1.5, 4);
printf('%.1f %.1f %.1f\n', s.total, s.pore, s.effective);
```

Output:

```output
1.2538
1.3217 1
74000.0 24516.6 49483.4
```

The `_batch` forms of the C library are not in this package: an array argument of any function already works on each
element.

## Release notes

- First version: the functions above with arrays, uncertain numbers and settings.
  The package is not in any registry; build it from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
