<!-- user-page -->
# ricemath_geotech (Fortran)

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#vb)

Fortran interface of `ricemath-geotech`: formulas of soil mechanics (phase relations, seepage, bearing
capacity, earth pressure, settlement, slopes, piles, liquefaction). The Fortran module calls the same
compiled C library as the Python and JavaScript packages, so all languages give the same numbers.
All units are SI (m, kg, s, N, Pa, rad, K). An angle is in radians.

## Install from the source folder

You need a Fortran 2018 compiler (for example gfortran), the Fortran package manager `fpm`, and a Rust
toolchain to build the C library one time.

1. Build the C library from the main folder of the source: `cargo build --release -p ricemath-geotech-capi`.
2. Copy the file `target/release/libricemath_geotech_capi.a` into a new empty folder, for example `rmlib`.
3. In the folder `fortran`, build with `fpm build --flag "-std=f2018" --link-flag "-L/path/to/rmlib"`.
4. Run the tests with `fpm test --flag "-std=f2018" --link-flag "-L/path/to/rmlib"`.

To use the library in your own `fpm` project, add this folder as a path dependency in your `fpm.toml`
(`ricemath_geotech = { path = "/path/to/fortran" }`) and give the same `--link-flag` to `fpm`.
In your code, write `use ricemath_geotech`.

## A complete example

The file `fortran/example/example.f90`:

```fortran
program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_geotech
  implicit none
  real(c_double) :: e, dry
  type(uncertain) :: u
  type(geotech_settings) :: s
  integer(c_int32_t) :: st
  character(len=120) :: msg

  ! A plain call: the void ratio of a soil with a porosity of 0.25.
  call void_ratio_from_porosity(0.25_c_double, e)
  print '(a,f8.6)', 'void ratio: ', e

  ! The same call with an uncertainty: a measured number has a value and a standard deviation.
  call void_ratio_from_porosity(measured(0.25_c_double, 0.01_c_double), u)
  print '(a,f8.6,a,f8.6)', 'void ratio: ', u%value, ' +- ', u%std_dev

  ! A setting: the unit weight of water is 9806.65 N/m3 until the caller changes it.
  call unit_weight_dry(2.65_c_double, 0.6_c_double, dry)
  print '(a,f9.2)', 'dry unit weight, N/m3: ', dry
  call settings_default(s)
  call settings_set(s, 'unit_weight_water', 9810.0_c_double)
  call unit_weight_dry(2.65_c_double, 0.6_c_double, dry, settings=s)
  print '(a,f9.2)', 'with another setting: ', dry

  ! An error: a porosity of 2 is not possible. Without `stat` the program would stop.
  call void_ratio_from_porosity(2.0_c_double, e, stat=st, errmsg=msg)
  print '(a,i0)', 'status: ', st
  print '(a)', trim(msg)
end program example
```

Run it with `fpm run --example example --flag "-std=f2018" --link-flag "-L/path/to/rmlib"`. It prints:

```text
void ratio: 0.333333
void ratio: 0.333333 +- 0.017778
dry unit weight, N/m3:  16242.26
with another setting:  16247.81
status: 3
void_ratio_from_porosity: porosity: out of range
```

## How to read an error

Each call is a subroutine. The last two arguments are `stat` and `errmsg`, and both are optional.

- With `stat`, the call does not stop. `stat` is 0 when the call is good. Else it is a status code, and
  `errmsg` holds the name of the call, the argument that caused the error and the reason.
- Without `stat`, an error stops the program (`error stop`) with the same text.

The status codes are the integer constants `geotech_err_*` (for example `geotech_err_out_of_range` for an
input outside its range, `geotech_err_not_finite` for NaN or infinity, `geotech_err_length` for arrays of
different sizes). The codes of the settings text are `geotech_err_cfg_*`. A call that cannot read a file gives
`geotech_err_file`.

## How to give an uncertainty

Give the type `measured(value, std_dev)` for each number. The result is a `uncertain` with `value`,
`std_dev` and `warning_kind` (`geotech_warn_none`, `geotech_warn_near_limit` or
`geotech_warn_outside_calibration`). The function `warning_text(result)` gives the name of the input that
caused a warning. The name of the call is the same as for plain numbers: the compiler picks the form from the
type of the arguments.

For inputs that are not independent, use the `_propagate` form. Give the values and the standard deviations
as arrays, and the optional `correlation` (a square matrix with 1 on the diagonal). The optional `gradient`
gives the derivative of the result with respect to each input. A standard deviation below 0 gives
`geotech_err_bad_std_dev`, and a matrix that is not a correlation matrix gives
`geotech_err_bad_correlation`.

## Settings

A number that a paper measured or chose is a setting with a citation. The calls that use such a number take
the optional argument `settings` of type `geotech_settings`. The meaning of each key is in
`docs/pages/settings.md`. Without the argument, a call uses the default settings of the library.

| Call | What it does |
| --- | --- |
| `settings_default(s)` | Write the default settings into `s`. |
| `settings_get(s, key, value, std_dev)` | Read a number and its standard deviation. |
| `settings_set(s, key, value, std_dev)` | Set a number. `std_dev` is optional. |
| `settings_set_fraction(s, key, num, den)` | Set an exact number from the fraction `num/den`. |
| `settings_set_named(s, key, set_key)` | Set a field from a named set, for example `'constants'` from `'codata2022'`. |
| `settings_apply_yaml(s, text, applied)` | Read the section `geotech` of the text of a `.yml` file. |
| `settings_apply_env_text(s, text, applied)` | Read the lines `RICEMATH_GEOTECH_*` of the text of a `.env` file. |
| `settings_apply_env_var(s, name, value, used)` | Read one environment variable. |
| `settings_apply_file(s, path, applied)` | Read a file (a `.env` file when the name ends in `.env`, else `.yml`). |
| `settings_from_file(s, path)` | The default settings with a file on top. |
| `settings_apply_environment(s, applied)` | Read the variables `RICEMATH_GEOTECH_<KEY>` and `RICEMATH_GEOTECH_<KEY>_SD` of the environment for each key that the library knows. |
| `settings_to_yaml(s, text)` | Write the settings as text (`.yml` form). |
| `settings_fingerprint(s, value)` | A 64-bit number for the text of the settings. |
| `settings_validate(s)` | Check that all settings are in their ranges. |
| `settings_describe(entries)` | Key, unit, citation, locator and text of each setting. |
| `set_default_settings(s)` | Use `s` for each call that has no `settings` argument. |
| `reset_default_settings()` | Go back to the default settings of the library. |

Each of these calls has the optional `stat` and `errmsg`. The text of a file is read by the parser of the C
library, so the Fortran package gives the same results as the other languages for each text.
The environment is read only for the keys of the library: a variable with an unknown name is not an error here.

## Functions

Each row is one call. `x` and `x_u` are one name: give `measured` arguments to get an `uncertain` result.
The forms `x_propagate` take arrays (see "How to give an uncertainty"). Arrays are `real(c_double)` and
their sizes must be equal. A result of a type with more than one number is a derived type of the package
(for example `bearing` or `stress_profile`). For `bad_index` of the batch calls, the first element is 1.

<!-- functions -->
| Call | Arguments | Result | Unit |
| --- | --- | --- | --- |
| `void_ratio_from_porosity_batch` | porosity, out, bad_index | Void ratio from the porosity for `len` elements | as the plain function |
| `effective_vertical_stress_batch` | total_stress, pore_pressure, out, bad_index | Effective vertical stress for `len` elements | as the plain function |
| `darcy_velocity_batch` | permeability, gradient, out, bad_index | Darcy velocity for `len` elements | as the plain function |
| `critical_hydraulic_gradient_batch` | specific_gravity, void_ratio, out, bad_index | Critical hydraulic gradient for `len` elements | as the plain function |
| `unit_weight_dry_batch` | specific_gravity, void_ratio, out, settings, bad_index | Dry unit weight for `len` elements, with settings | as the plain function |
| `unit_weight_saturated_batch` | specific_gravity, void_ratio, out, settings, bad_index | Saturated unit weight for `len` elements, with settings | as the plain function |
| `mohr_coulomb_shear_strength_batch` | cohesion, effective_stress, friction_angle, out, bad_index | Mohr-Coulomb shear strength for `len` elements | as the plain function |
| `layered_vertical_stress` | thickness, unit_weight, water_depth, z, out, settings | The same with the settings of the caller | m, N/m^3, Pa |
| `equivalent_permeability` | thickness, k, out | Permeability along and across `n` layers (`thickness` m, `k` m/s) | m, m/s |
| `rankine_lateral_force` | k, gamma, h, c, surcharge, active, out | Rankine lateral pressures and forces | Pa, N/m, m |
| `retaining_wall_stability` | forces, b, base_friction, adhesion, passive, out | Stability of a retaining wall from `n` forces, the base width `b` (m), the base friction, the adhesion and the passive force | N/m, N m/m, Pa |
| `terzaghi_bearing_capacity` | c, q, gamma, b, phi, shape, local_shear, out, settings | Terzaghi bearing capacity with the settings (`local_shear_fraction`) | Pa, N/m^3, m, rad |
| `terzaghi_bearing_capacity_table` | set_key, c, q, gamma, b, phi, shape, local_shear, out, settings | Terzaghi bearing capacity with the settings and a calibration set of Table 5-2 given by its key (a text) | - |
| `fellenius_slices` | slices, out | Safety factor of the ordinary method of slices (Fellenius) for `n` slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa |
| `bishop_simplified_slices` | slices, max_iterations, tolerance, out | Safety factor of the simplified Bishop method for `n` slices (iteration limit and tolerance) | dimensionless; as fellenius_slices |
| `circle_slices` | height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, out | Cut a circle under a straight slope into `n` slices in the buffer of the caller (angles in rad) | lengths in m, gamma in N/m^3, c in Pa, angles in rad |
| `pile_total_capacity` | side, tip, out | Total capacity: the sum of `n` side resistances (N) and the tip resistance (N) | N |
| `magnitude_scaling_factor_set` | m, set_key, out | Magnitude scaling factor with a named exponent set given by its key (a text) | - |
| `terzaghi_bearing_capacity_propagate` | values, std_devs, shape, local_shear, out, correlation, gradient, settings | `_propagate` form of `terzaghi_bearing_capacity`: 5 inputs (c, q, gamma, b, phi); `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null | Pa, N/m^3, m, rad |
| `void_ratio_from_porosity` | porosity, out | Void ratio from the porosity | e (-), n (-) |
| `porosity_from_void_ratio` | void_ratio, out | Porosity from the void ratio | n (-), e (-) |
| `void_ratio_from_volumes` | void_volume, solid_volume, out | Void ratio from the void and solid volumes, m3 | Vv, Vs (m^3) |
| `porosity_from_volumes` | void_volume, total_volume, out | Porosity from the void and total volumes, m3 | Vv, V (m^3) |
| `degree_of_saturation` | water_volume, void_volume, out | Degree of saturation from the water and void volumes, m3 | Vw, Vv (m^3) |
| `water_content` | water_mass, solid_mass, out | Water content from the water and solid masses, kg | mw, ms (kg) |
| `saturation_from_water_content` | water_content, specific_gravity, void_ratio, out | Degree of saturation from the water content, specific gravity and void ratio | all (-) |
| `unit_weight_dry` | specific_gravity, void_ratio, out, settings | Dry unit weight, N/m3, with the settings | N/m^3 |
| `unit_weight_moist` | specific_gravity, void_ratio, saturation, out, settings | Moist unit weight, N/m3, with the settings | N/m^3 |
| `unit_weight_saturated` | specific_gravity, void_ratio, out, settings | Saturated unit weight, N/m3, with the settings | N/m^3 |
| `unit_weight_buoyant` | specific_gravity, void_ratio, out, settings | Buoyant unit weight, N/m3, with the settings | N/m^3 |
| `unit_weights` | gs, e, s, out, settings | The four unit weights with the settings | N/m^3 |
| `relative_density_value` | void_ratio, e_max, e_min, out | Relative density as a number | - |
| `relative_density` | e, e_max, e_min, out | Relative density with the flag for a value outside 0 to 1 | e (-) |
| `effective_vertical_stress` | total_stress, pore_pressure, out | Effective vertical stress, Pa | Pa |
| `darcy_velocity` | permeability, gradient, out | Darcy velocity, m/s | m/s |
| `darcy_flow` | permeability, gradient, area, out | Darcy flow, m3/s | m^3/s |
| `seepage_velocity` | permeability, gradient, porosity, out | Seepage velocity, m/s | m/s |
| `darcy_seepage` | k, i, area, porosity, out | Darcy velocity, flow and seepage velocity | m/s, m^3/s |
| `critical_hydraulic_gradient` | specific_gravity, void_ratio, out | Critical hydraulic gradient | - |
| `exit_gradient_safety` | critical_gradient, exit_gradient, out | Safety factor against the exit gradient | - |
| `mohr_coulomb_shear_strength` | cohesion, effective_stress, friction_angle, out | Mohr-Coulomb shear strength, Pa | Pa, rad |
| `mohr_coulomb_safety` | major_stress, minor_stress, cohesion, friction_angle, out | Mohr-Coulomb safety factor | Pa, rad |
| `rankine_ka` | phi, beta, out | Rankine active coefficient (phi and beta in rad) | dimensionless |
| `rankine_kp` | phi, beta, out | Rankine passive coefficient (phi and beta in rad) | dimensionless |
| `rankine_coefficients` | phi, beta, out | Rankine active and passive coefficients (phi and beta in rad) | dimensionless |
| `rankine_tension_crack_depth` | c, gamma, ka, out | Depth of the tension crack, m | m |
| `coulomb_ka` | phi, delta, beta, theta, out | Coulomb active coefficient (angles in rad) | dimensionless |
| `coulomb_kp` | phi, delta, beta, theta, out | Coulomb passive coefficient (angles in rad) | dimensionless |
| `coulomb_coefficients` | phi, delta, beta, theta, out | Coulomb active and passive coefficients (angles in rad) | dimensionless |
| `at_rest_coefficient` | phi, ocr, out | At-rest coefficient from the friction angle (rad) and the OCR | dimensionless |
| `mononobe_okabe_ka` | phi, delta, beta, theta, kh, kv, out | Mononobe-Okabe active coefficient (angles in rad) | dimensionless |
| `mononobe_okabe_kp` | phi, delta, beta, theta, kh, kv, out | Mononobe-Okabe passive coefficient (angles in rad) | dimensionless |
| `mononobe_okabe_force` | phi, delta, beta, theta, kh, kv, gamma, h, out | Mononobe-Okabe active force, N/m | N/m |
| `overturning_safety_factor` | resisting_moment, overturning_moment, out | Safety factor against overturning | dimensionless |
| `sliding_safety_factor` | vertical, base_friction, adhesion, b, passive, horizontal, out | Safety factor against sliding | dimensionless |
| `eccentricity` | b, resisting_moment, overturning_moment, vertical, out | Eccentricity of the base resultant, m | m |
| `base_pressure_max` | vertical, b, e, out | Largest base pressure, Pa | Pa |
| `base_pressure_min` | vertical, b, e, out | Smallest base pressure, Pa | Pa |
| `meyerhof_bearing_capacity` | c, q, gamma, b, l, df, phi, theta, out | Meyerhof bearing capacity (theta in rad) | Pa, N/m^3, m, rad |
| `hansen_bearing_capacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta, out | Hansen bearing capacity (angles in rad) | Pa, N/m^3, m, N, rad |
| `general_bearing_capacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg, out | General bearing capacity from the factors nc, nq, ng and the shape terms pc, pq, pg | Pa, N/m^3, m |
| `groundwater_bearing_correction` | gamma, gamma_sat, df, b, dw, out, settings | The same with the settings | N/m^3, m, Pa |
| `effective_footing` | b, l, e_b, e_l, out | Effective footing dimensions B - 2 e_b and L - 2 e_l (m) | m |
| `gross_factor_of_safety` | q_ult, q_applied, out | Gross factor of safety | Pa |
| `net_factor_of_safety` | q_ult, q_applied, q0, out | Net factor of safety | Pa |
| `point_load_stress` | load, r, z, out | Stress under a point load, Pa (load in N; r and z in m) | load (N), r, z (m); result Pa |
| `line_load_stress` | load, x, z, out | Stress under a line load, Pa (load in N/m; x and z in m) | load (N/m), x, z (m); result Pa |
| `strip_load_stress` | q, x, z, b, out | Stress at the distance x from the centre line of a strip of width b, Pa | q (Pa), x, z, b (m); result Pa |
| `circular_load_stress` | q, z, a, out | Stress under the centre of a circular load of radius a, Pa | q (Pa), z, a (m); result Pa |
| `circular_load_stress_at` | q, z, r, a, out | Stress at the distance r from the centre of a circular load of radius a, Pa | q (Pa), z, r, a (m); result Pa |
| `rectangular_corner_stress` | q, b, l, z, out | Stress under the corner of a rectangular load b by l, Pa | q (Pa), b, l, z (m); result Pa |
| `rectangular_load_stress` | q, b, l, x, y, z, out | Stress under the point (x, y) of a rectangular load b by l, Pa | q (Pa), b, l, x, y, z (m); result Pa |
| `primary_consolidation_settlement` | h, e0, cc, cr, sigma0, d_sigma, pc, out | Primary consolidation settlement, m (h in m; sigma0, d_sigma and pc in Pa) | h (m), stresses (Pa) |
| `consolidation_time_factor` | cv, t, h_dr, out | Time factor cv t / h_dr^2 (cv in m2/s, t in s, h_dr in m) | cv (m^2/s), t (s), h_dr (m) |
| `degree_of_consolidation` | tv, out | Average degree of consolidation from the time factor (Terzaghi series) | tv (no unit) |
| `time_factor_from_degree` | u, out | Time factor from the average degree of consolidation | u (no unit) |
| `degree_of_consolidation_at_depth` | z_over_h, tv, out | Degree of consolidation at the depth ratio z_over_h (0 to 2) and the time factor | z/H, tv (no unit) |
| `degree_of_consolidation_hand` | tv, out | Degree of consolidation by the two short hand forms | tv (no unit) |
| `immediate_elastic_settlement` | q, b, es, nu, influence, out | Immediate elastic settlement, m (q and es in Pa; b in m) | q (Pa), b (m), es (Pa) |
| `corner_influence_factor` | l_over_b, out | Influence factor at the corner of a flexible rectangle on a deep layer | m (no unit) |
| `centre_influence_factor` | l_over_b, out | Influence factor at the centre of a flexible rectangle on a deep layer | m (no unit) |
| `secondary_compression_settlement` | c_alpha, e_p, h, t1, t2, out | Secondary compression settlement, m (h in m; t1 and t2 in the same time unit) | h (m), t1, t2 (same unit) |
| `infinite_slope_safety` | beta, h, gamma, c, phi, out | Safety factor of an infinite slope (beta and phi in rad; h in m; gamma in N/m3; c in Pa) | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa |
| `infinite_slope_safety_water` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m, out | Safety factor of an infinite slope with a water table at the part m of the depth | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless |
| `pile_alpha_side` | alpha, cu, p, l, out | Side resistance by the alpha method, N (cu in Pa; p and l in m) | N; cu in Pa, p and l in m |
| `pile_beta` | k, delta, out | The beta factor from the earth pressure coefficient k and the friction angle delta (rad) | dimensionless; delta in rad |
| `pile_beta_side` | beta, sigma_v_eff, p, l, out | Side resistance by the beta method, N (sigma_v_eff in Pa; p and l in m) | N; sigma_v_eff in Pa, p and l in m |
| `pile_tip` | area, c, nc, sigma_v_eff, nq, out | Tip resistance, N (area in m2; c and sigma_v_eff in Pa) | N; area in m^2, stresses in Pa |
| `pile_allowable_load` | q_ult, fs, out | Allowable load from the ultimate load and the factor of safety | N |
| `pile_alpha_transition` | su, pa, coefficient, exponent, out | The alpha factor from su and the atmospheric pressure pa (both in Pa), Eq | dimensionless; su, pa in the same unit |
| `pile_block_capacity` | b, l, z, side_shear, base_resistance, out | Capacity of the block of a pile group, N (b, l and z in m) | N; lengths in m, stresses in Pa |
| `pile_group_capacity` | n, single, efficiency, block, out | Capacity of a pile group of n piles, N (the smaller of the single piles and the block) | N |
| `cyclic_stress_ratio` | a_max_over_g, sigma_v, sigma_v_eff, r_d, out, settings | Cyclic stress ratio with the settings (equivalent_stress_fraction) | dimensionless; stresses in Pa |
| `magnitude_scaling_factor` | m, n, out | Magnitude scaling factor (M/7.5)^n | dimensionless |
| `liquefaction_safety` | crr75, msf, csr, out | Factor of safety against liquefaction crr75 msf / csr | dimensionless |
| `void_ratio_from_porosity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::void_ratio_from_porosity_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null | e (-), n (-) |
| `porosity_from_void_ratio_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::porosity_from_void_ratio_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null | n (-), e (-) |
| `void_ratio_from_volumes_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::void_ratio_from_volumes_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | Vv, Vs (m^3) |
| `porosity_from_volumes_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::porosity_from_volumes_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | Vv, V (m^3) |
| `degree_of_saturation_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::degree_of_saturation_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | Vw, Vv (m^3) |
| `water_content_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::water_content_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | mw, ms (kg) |
| `saturation_from_water_content_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::saturation_from_water_content_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | all (-) |
| `relative_density_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::relative_density_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | e (-) |
| `effective_vertical_stress_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::effective_vertical_stress_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | Pa |
| `darcy_velocity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::darcy_velocity_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | m/s |
| `darcy_flow_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::darcy_flow_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | m^3/s |
| `seepage_velocity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::seepage_velocity_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | m/s |
| `critical_hydraulic_gradient_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::critical_hydraulic_gradient_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | - |
| `exit_gradient_safety_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::exit_gradient_safety_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | - |
| `mohr_coulomb_shear_strength_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::mohr_coulomb_shear_strength_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | Pa, rad |
| `mohr_coulomb_safety_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `soil::mohr_coulomb_safety_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | Pa, rad |
| `rankine_ka_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::rankine_ka_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | dimensionless |
| `rankine_kp_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::rankine_kp_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | dimensionless |
| `rankine_tension_crack_depth_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::rankine_tension_crack_depth_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | m |
| `coulomb_ka_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::coulomb_ka_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | dimensionless |
| `coulomb_kp_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::coulomb_kp_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | dimensionless |
| `at_rest_coefficient_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::at_rest_coefficient_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | dimensionless |
| `mononobe_okabe_ka_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::mononobe_okabe_ka_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null | dimensionless |
| `mononobe_okabe_kp_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::mononobe_okabe_kp_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null | dimensionless |
| `mononobe_okabe_force_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::mononobe_okabe_force_propagate`: 8 inputs; `correlation` has 8x8 numbers row by row or is null; `gradient` has 8 numbers or is null | N/m |
| `overturning_safety_factor_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::overturning_safety_factor_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | dimensionless |
| `sliding_safety_factor_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::sliding_safety_factor_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null | dimensionless |
| `eccentricity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::eccentricity_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | m |
| `base_pressure_max_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::base_pressure_max_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | Pa |
| `base_pressure_min_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `wall::base_pressure_min_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | Pa |
| `point_load_stress_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::point_load_stress_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | load (N), r, z (m); result Pa |
| `line_load_stress_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::line_load_stress_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | load (N/m), x, z (m); result Pa |
| `strip_load_stress_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::strip_load_stress_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | q (Pa), x, z, b (m); result Pa |
| `circular_load_stress_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::circular_load_stress_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | q (Pa), z, a (m); result Pa |
| `circular_load_stress_at_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::circular_load_stress_at_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | q (Pa), z, r, a (m); result Pa |
| `rectangular_corner_stress_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::rectangular_corner_stress_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | q (Pa), b, l, z (m); result Pa |
| `rectangular_load_stress_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::rectangular_load_stress_propagate`: 6 inputs; `correlation` has 6x6 numbers row by row or is null; `gradient` has 6 numbers or is null | q (Pa), b, l, x, y, z (m); result Pa |
| `primary_consolidation_settlement_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::primary_consolidation_settlement_propagate`: 7 inputs; `correlation` has 7x7 numbers row by row or is null; `gradient` has 7 numbers or is null | h (m), stresses (Pa) |
| `consolidation_time_factor_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::consolidation_time_factor_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | cv (m^2/s), t (s), h_dr (m) |
| `degree_of_consolidation_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::degree_of_consolidation_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null | tv (no unit) |
| `time_factor_from_degree_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::time_factor_from_degree_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null | u (no unit) |
| `degree_of_consolidation_at_depth_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::degree_of_consolidation_at_depth_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | z/H, tv (no unit) |
| `degree_of_consolidation_hand_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::degree_of_consolidation_hand_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null | tv (no unit) |
| `immediate_elastic_settlement_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::immediate_elastic_settlement_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null | q (Pa), b (m), es (Pa) |
| `corner_influence_factor_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::corner_influence_factor_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null | m (no unit) |
| `centre_influence_factor_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::centre_influence_factor_propagate`: 1 inputs; `correlation` has 1x1 numbers row by row or is null; `gradient` has 1 numbers or is null | m (no unit) |
| `secondary_compression_settlement_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `settlement::secondary_compression_settlement_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null | h (m), t1, t2 (same unit) |
| `infinite_slope_safety_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `slope::infinite_slope_safety_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa |
| `infinite_slope_safety_water_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `slope::infinite_slope_safety_water_propagate`: 8 inputs; `correlation` has 8x8 numbers row by row or is null; `gradient` has 8 numbers or is null | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless |
| `pile_alpha_side_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_alpha_side_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | N; cu in Pa, p and l in m |
| `pile_beta_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_beta_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | dimensionless; delta in rad |
| `pile_beta_side_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_beta_side_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | N; sigma_v_eff in Pa, p and l in m |
| `pile_tip_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_tip_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null | N; area in m^2, stresses in Pa |
| `pile_allowable_load_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_allowable_load_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | N |
| `pile_alpha_transition_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_alpha_transition_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | dimensionless; su, pa in the same unit |
| `pile_block_capacity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_block_capacity_propagate`: 5 inputs; `correlation` has 5x5 numbers row by row or is null; `gradient` has 5 numbers or is null | N; lengths in m, stresses in Pa |
| `pile_group_capacity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `pile::pile_group_capacity_propagate`: 4 inputs; `correlation` has 4x4 numbers row by row or is null; `gradient` has 4 numbers or is null | N |
| `magnitude_scaling_factor_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `liquefaction::magnitude_scaling_factor_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | dimensionless |
| `liquefaction_safety_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `liquefaction::liquefaction_safety_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | dimensionless |
| `meyerhof_bearing_capacity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `bearing::meyerhof_bearing_capacity_propagate`: 8 inputs; `correlation` has 8x8 numbers row by row or is null; `gradient` has 8 numbers or is null | Pa, N/m^3, m, rad |
| `hansen_bearing_capacity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `bearing::hansen_bearing_capacity_propagate`: 12 inputs; `correlation` has 12x12 numbers row by row or is null; `gradient` has 12 numbers or is null | Pa, N/m^3, m, N, rad |
| `general_bearing_capacity_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `bearing::general_bearing_capacity_propagate`: 10 inputs; `correlation` has 10x10 numbers row by row or is null; `gradient` has 10 numbers or is null | Pa, N/m^3, m |
| `gross_factor_of_safety_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `bearing::gross_factor_of_safety_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | Pa |
| `net_factor_of_safety_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `bearing::net_factor_of_safety_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | Pa |
| `unit_weight_dry_propagate` | values, std_devs, out, correlation, gradient, settings | `_propagate` form of `soil::unit_weight_dry_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | N/m^3 |
| `unit_weight_moist_propagate` | values, std_devs, out, correlation, gradient, settings | `_propagate` form of `soil::unit_weight_moist_propagate`: 3 inputs; `correlation` has 3x3 numbers row by row or is null; `gradient` has 3 numbers or is null | N/m^3 |
| `unit_weight_saturated_propagate` | values, std_devs, out, correlation, gradient, settings | `_propagate` form of `soil::unit_weight_saturated_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | N/m^3 |
| `unit_weight_buoyant_propagate` | values, std_devs, out, correlation, gradient, settings | `_propagate` form of `soil::unit_weight_buoyant_propagate`: 2 inputs; `correlation` has 2x2 numbers row by row or is null; `gradient` has 2 numbers or is null | N/m^3 |
| `cyclic_stress_ratio_propagate` | values, std_devs, out, correlation, gradient | `_propagate` form of `cyclic_stress_ratio`: 5 inputs, the first is `equivalent_stress_fraction`; `correlation` has 5x5 numbers or is null; `gradient` has 5 numbers or is null | dimensionless; stresses in Pa |
<!-- /functions -->

## Release notes

- First version: all functions of the C library of the modules soil, bearing, wall, settlement, slope, pile
  and liquefaction; plain, uncertain (`measured`) and `_propagate` forms; settings from a file, from the
  environment and from text; the default settings of the program; the list of the settings.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
