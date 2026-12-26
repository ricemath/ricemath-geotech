<!-- user-page -->
# ricemath.geotech for MATLAB and GNU Octave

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
| `cyclic_stress_ratio` | a_max_over_g, sigma_v, sigma_v_eff, r_d | dimensionless; stresses in Pa | settings, u |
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

Not yet in this package: the functions with an array, text or record input or result
(`layered_vertical_stress`, `equivalent_permeability`, `rankine_lateral_force`, `retaining_wall_stability`,
`terzaghi_bearing_capacity` and its variants, `fellenius_slices`, `bishop_simplified_slices`, `circle_slices`,
`pile_total_capacity`, `magnitude_scaling_factor_set`) and the functions with a record result
(`unit_weights`, `relative_density`, and similar). Use the C library for them.

## Release notes

- First version: the functions above with arrays, uncertain numbers and settings.
  The package is not in any registry; build it from the source folder.
