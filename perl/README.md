<!-- user-page -->
# Math::RiceMath::Geotech

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Formulas for soil mechanics (phase relations, effective stress, seepage, bearing capacity, earth pressure,
settlement, slopes, piles and liquefaction) for Perl. The mathematics is the Rust library `ricemath-geotech`,
which the package calls through its C interface with FFI::Platypus. Units are SI (m, kg, s, N, Pa, rad).

## Install

Install the Perl package with:

```sh
cpanm Math::RiceMath::Geotech
```

The package needs Perl 5.20 or newer, FFI::Platypus and FFI::CheckLib. The C library is installed separately.
Get the source from [ricemath-geotech](https://github.com/ricemath/ricemath-geotech), then build it:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-geotech-capi
```

Cargo dependencies must already be cached for this offline command. Set `RICEMATH_GEOTECH_LIB` to the full path
of the built library: `target/release/libricemath_geotech_capi.so` on Linux,
`target/release/libricemath_geotech_capi.dylib` on macOS, or `target/release/ricemath_geotech_capi.dll` on Windows.
Alternatively, install the C library in the system library folders, or use `Alien::RiceMath` when it provides
this library. Alien is optional. Discovery checks `RICEMATH_GEOTECH_LIB`, Alien, system folders through
FFI::CheckLib, then the repository target release and debug folders (`CARGO_TARGET_DIR` is respected).
An explicit library path takes precedence; a wrong path produces a load error.

From the source checkout, run `perl Makefile.PL`, `make`, and `make test` in `perl/`.
Repository replay and header checks run in the project gate and skip with a reason in the CPAN archive.

## Example

<!-- example -->
```perl
use strict;
use warnings;
use Math::RiceMath::Geotech qw(unit_weight_saturated);

# A plain call: plain numbers in, a number out.
print unit_weight_saturated( 2.7, 0.6 ), "\n";

# The option std_dev gives an uncertain result.
my $u = unit_weight_saturated( 2.7, 0.6, { std_dev => [ 0.02, 0.05 ] } );
printf "%.1f %.1f\n", $u->value, $u->std_dev;

# An error is an exception object with kind, argument and reason.
eval { unit_weight_saturated( -1, 0.6 ) };
print $@->kind, q{ }, $@->argument, "\n";
```

Output:

<!-- output -->
```text
20226.215625
20226.2 347.9
OutOfRange specific_gravity
```

## How to read an error

A call that fails dies with an object of the class `Math::RiceMath::Geotech::Error`. It has the methods `kind`
(for example `OutOfRange`, `NotFinite`, `BadStdDev`, `UnknownKey`), `argument` (the name of the wrong input or
key), `reason` and `line` (the line of a settings text, or 0). Print the object to get one line of text.
A value that is not a number, or a wrong count of arguments, dies with a plain message.

## How to give an uncertainty

Put a hash as the last argument. The key `std_dev` is an array with one standard deviation for each input (0 for an
exact input), or a hash with the names of the inputs. The result is an object with `value`, `std_dev`, `warning`
(`undef` or a hash with `kind` and `input`) and `gradient`. The key `correlation` is a matrix, one row for each
input; without it the inputs are independent. The rules are in `spec/uncertainty.md`. A function without an
uncertain form dies with the kind `Unavailable`.

## Settings

A paper gives some constants of a formula. Each of them is a setting with its source. Use the class
`Math::RiceMath::Geotech::Settings`:

- `Settings->new` has the defaults. `Settings->from_file($path)` reads a `.yml` file with a section `geotech:`.
  `Settings->from_env` reads the variables `RICEMATH_GEOTECH_*` (a hash of variables is an optional argument).
- `get($key)` gives the value and the standard deviation. `set($key, $value)` takes a number, `[$value, $sd]`,
  `{ numerator => 1, denominator => 3 }` for an exact fraction, or the name of a set.
- `apply_yaml($text)`, `apply_env_text($text)` and `apply_environ` change the settings. After an error, nothing changes.
- `yaml` gives the settings as text. `fingerprint` gives a number for the state. `copy` gives a new object.
- `describe` says which number is in use, with its unit, source and origin (`default`, `file <path>`,
  `environment variable <NAME>` or `program`). `describe(1)` gives a hash.
- Give a call its own settings with `{ settings => $s }`. `set_default($key, $value)` changes the settings that
  each call without that option uses; `settings()` gives that object.

The library parses the text. The package does not parse it a second time.

## Functions

Each function takes plain numbers in SI units. A function with a result of more than one number gives a hash with
one key for each number. The option hash goes last. The functions with a list of layers, a list of slices, a
text or a choice are in the second table below.

<!-- functions -->
| Function | Arguments | Units | Uncertain form | What it does |
| --- | --- | --- | --- | --- |
| `void_ratio_from_porosity` | porosity | e (-), n (-) | yes | Void ratio from the porosity |
| `porosity_from_void_ratio` | void_ratio | n (-), e (-) | yes | Porosity from the void ratio |
| `void_ratio_from_volumes` | void_volume, solid_volume | Vv, Vs (m^3) | yes | Void ratio from the void and solid volumes, m3 |
| `porosity_from_volumes` | void_volume, total_volume | Vv, V (m^3) | yes | Porosity from the void and total volumes, m3 |
| `degree_of_saturation` | water_volume, void_volume | Vw, Vv (m^3) | yes | Degree of saturation from the water and void volumes, m3 |
| `water_content` | water_mass, solid_mass | mw, ms (kg) | yes | Water content from the water and solid masses, kg |
| `saturation_from_water_content` | water_content, specific_gravity, void_ratio | all (-) | yes | Degree of saturation from the water content, specific gravity and void ratio |
| `unit_weight_dry` | specific_gravity, void_ratio | N/m^3 | yes | Dry unit weight, N/m3 |
| `unit_weight_moist` | specific_gravity, void_ratio, saturation | N/m^3 | yes | Moist unit weight, N/m3 |
| `unit_weight_saturated` | specific_gravity, void_ratio | N/m^3 | yes | Saturated unit weight, N/m3 |
| `unit_weight_buoyant` | specific_gravity, void_ratio | N/m^3 | yes | Buoyant unit weight, N/m3 |
| `unit_weights` | gs, e, s | N/m^3 | no | The four unit weights from Gs, e and S |
| `relative_density_value` | void_ratio, e_max, e_min | see the docstring | no | Relative density as a number |
| `relative_density` | e, e_max, e_min | e (-) | yes | Relative density with the flag for a value outside 0 to 1 |
| `effective_vertical_stress` | total_stress, pore_pressure | Pa | yes | Effective vertical stress, Pa |
| `darcy_velocity` | permeability, gradient | m/s | yes | Darcy velocity, m/s |
| `darcy_flow` | permeability, gradient, area | m^3/s | yes | Darcy flow, m3/s |
| `seepage_velocity` | permeability, gradient, porosity | m/s | yes | Seepage velocity, m/s |
| `darcy_seepage` | k, i, area, porosity | m/s, m^3/s | no | Darcy velocity, flow and seepage velocity |
| `critical_hydraulic_gradient` | specific_gravity, void_ratio | - | yes | Critical hydraulic gradient |
| `exit_gradient_safety` | critical_gradient, exit_gradient | - | yes | Safety factor against the exit gradient |
| `mohr_coulomb_shear_strength` | cohesion, effective_stress, friction_angle | Pa, rad | yes | Mohr-Coulomb shear strength, Pa |
| `mohr_coulomb_safety` | major_stress, minor_stress, cohesion, friction_angle | Pa, rad | yes | Mohr-Coulomb safety factor |
| `rankine_ka` | phi, beta | dimensionless | yes | Rankine active coefficient (phi and beta in rad) |
| `rankine_kp` | phi, beta | dimensionless | yes | Rankine passive coefficient (phi and beta in rad) |
| `rankine_coefficients` | phi, beta | dimensionless | no | Rankine active and passive coefficients (phi and beta in rad) |
| `rankine_tension_crack_depth` | c, gamma, ka | m | yes | Depth of the tension crack, m |
| `coulomb_ka` | phi, delta, beta, theta | dimensionless | yes | Coulomb active coefficient (angles in rad) |
| `coulomb_kp` | phi, delta, beta, theta | dimensionless | yes | Coulomb passive coefficient (angles in rad) |
| `coulomb_coefficients` | phi, delta, beta, theta | dimensionless | no | Coulomb active and passive coefficients (angles in rad) |
| `at_rest_coefficient` | phi, ocr | dimensionless | yes | At-rest coefficient from the friction angle (rad) and the OCR |
| `mononobe_okabe_ka` | phi, delta, beta, theta, kh, kv | dimensionless | yes | Mononobe-Okabe active coefficient (angles in rad) |
| `mononobe_okabe_kp` | phi, delta, beta, theta, kh, kv | dimensionless | yes | Mononobe-Okabe passive coefficient (angles in rad) |
| `mononobe_okabe_force` | phi, delta, beta, theta, kh, kv, gamma, h | N/m | yes | Mononobe-Okabe active force, N/m |
| `overturning_safety_factor` | resisting_moment, overturning_moment | dimensionless | yes | Safety factor against overturning |
| `sliding_safety_factor` | vertical, base_friction, adhesion, b, passive, horizontal | dimensionless | yes | Safety factor against sliding |
| `eccentricity` | b, resisting_moment, overturning_moment, vertical | m | yes | Eccentricity of the base resultant, m |
| `base_pressure_max` | vertical, b, e | Pa | yes | Largest base pressure, Pa |
| `base_pressure_min` | vertical, b, e | Pa | yes | Smallest base pressure, Pa |
| `meyerhof_bearing_capacity` | c, q, gamma, b, l, df, phi, theta | Pa, N/m^3, m, rad | yes | Meyerhof bearing capacity (theta in rad) |
| `hansen_bearing_capacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Pa, N/m^3, m, N, rad | yes | Hansen bearing capacity (angles in rad) |
| `general_bearing_capacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | Pa, N/m^3, m | yes | General bearing capacity from the factors nc, nq, ng and the shape terms pc, pq, pg |
| `groundwater_bearing_correction` | gamma, gamma_sat, df, b, dw | N/m^3, m, Pa | no | Surcharge and unit weight for a water table at depth dw (m) |
| `effective_footing` | b, l, e_b, e_l | m | no | Effective footing dimensions B - 2 `e_b` and L - 2 `e_l` (m) |
| `gross_factor_of_safety` | q_ult, q_applied | Pa | yes | Gross factor of safety |
| `net_factor_of_safety` | q_ult, q_applied, q0 | Pa | yes | Net factor of safety |
| `point_load_stress` | load, r, z | load (N), r, z (m); result Pa | yes | Stress under a point load, Pa (load in N; r and z in m) |
| `line_load_stress` | load, x, z | load (N/m), x, z (m); result Pa | yes | Stress under a line load, Pa (load in N/m; x and z in m) |
| `strip_load_stress` | q, x, z, b | q (Pa), x, z, b (m); result Pa | yes | Stress at the distance x from the centre line of a strip of width b, Pa |
| `circular_load_stress` | q, z, a | q (Pa), z, a (m); result Pa | yes | Stress under the centre of a circular load of radius a, Pa |
| `circular_load_stress_at` | q, z, r, a | q (Pa), z, r, a (m); result Pa | yes | Stress at the distance r from the centre of a circular load of radius a, Pa |
| `rectangular_corner_stress` | q, b, l, z | q (Pa), b, l, z (m); result Pa | yes | Stress under the corner of a rectangular load b by l, Pa |
| `rectangular_load_stress` | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa | yes | Stress under the point (x, y) of a rectangular load b by l, Pa |
| `primary_consolidation_settlement` | h, e0, cc, cr, sigma0, d_sigma, pc | h (m), stresses (Pa) | yes | Primary consolidation settlement, m (h in m; sigma0, `d_sigma` and pc in Pa) |
| `consolidation_time_factor` | cv, t, h_dr | cv (m^2/s), t (s), h_dr (m) | yes | Time factor cv t / `h_dr^2` (cv in m2/s, t in s, `h_dr` in m) |
| `degree_of_consolidation` | tv | tv (no unit) | yes | Average degree of consolidation from the time factor (Terzaghi series) |
| `time_factor_from_degree` | u | u (no unit) | yes | Time factor from the average degree of consolidation |
| `degree_of_consolidation_at_depth` | z_over_h, tv | z/H, tv (no unit) | yes | Degree of consolidation at the depth ratio `z_over_h` (0 to 2) and the time factor |
| `degree_of_consolidation_hand` | tv | tv (no unit) | yes | Degree of consolidation by the two short hand forms |
| `immediate_elastic_settlement` | q, b, es, nu, influence | q (Pa), b (m), es (Pa) | yes | Immediate elastic settlement, m (q and es in Pa; b in m) |
| `corner_influence_factor` | l_over_b | m (no unit) | yes | Influence factor at the corner of a flexible rectangle on a deep layer |
| `centre_influence_factor` | l_over_b | m (no unit) | yes | Influence factor at the centre of a flexible rectangle on a deep layer |
| `secondary_compression_settlement` | c_alpha, e_p, h, t1, t2 | h (m), t1, t2 (same unit) | yes | Secondary compression settlement, m (h in m; t1 and t2 in the same time unit) |
| `infinite_slope_safety` | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | yes | Safety factor of an infinite slope (beta and phi in rad; h in m; gamma in N/m3; c in Pa) |
| `infinite_slope_safety_water` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | yes | Safety factor of an infinite slope with a water table at the part m of the depth |
| `pile_alpha_side` | alpha, cu, p, l | N; cu in Pa, p and l in m | yes | Side resistance by the alpha method, N (cu in Pa; p and l in m) |
| `pile_beta` | k, delta | dimensionless; delta in rad | yes | The beta factor from the earth pressure coefficient k and the friction angle delta (rad) |
| `pile_beta_side` | beta, sigma_v_eff, p, l | N; sigma_v_eff in Pa, p and l in m | yes | Side resistance by the beta method, N (`sigma_v_eff` in Pa; p and l in m) |
| `pile_tip` | area, c, nc, sigma_v_eff, nq | N; area in m^2, stresses in Pa | yes | Tip resistance, N (area in m2; c and `sigma_v_eff` in Pa) |
| `pile_allowable_load` | q_ult, fs | N | yes | Allowable load from the ultimate load and the factor of safety |
| `pile_alpha_transition` | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit | yes | The alpha factor from su and the atmospheric pressure pa (both in Pa), Eq. 6-9 |
| `pile_block_capacity` | b, l, z, side_shear, base_resistance | N; lengths in m, stresses in Pa | yes | Capacity of the block of a pile group, N (b, l and z in m) |
| `pile_group_capacity` | n, single, efficiency, block | N | yes | Capacity of a pile group of n piles, N (the smaller of the single piles and the block) |
| `cyclic_stress_ratio` | a_max_over_g, sigma_v, sigma_v_eff, r_d | dimensionless; stresses in Pa | no | Cyclic stress ratio (`sigma_v` and `sigma_v_eff` in Pa), the default `equivalent_stress_fraction` |
| `magnitude_scaling_factor` | m, n | dimensionless | yes | Magnitude scaling factor (M/7.5)^n |
| `liquefaction_safety` | crr75, msf, csr | dimensionless | yes | Factor of safety against liquefaction crr75 msf / csr |
<!-- /functions -->

### Functions with lists, slices, texts and records

A list of layers or slices is one array reference for each column, in the order of the table. The arrays have
the same length and at least one element; if not, the call throws a `Math::RiceMath::Geotech::Error` (kind
`Length` or `OutOfRange`). A choice is a text. The result of more than one number is a hash with one key for each
number. The option hash goes last.

| Function | Inputs | Units | Result |
| --- | --- | --- | --- |
| `layered_vertical_stress` | `\@thickness`, `\@unit_weight`, water_depth, z; option `settings` | m, N/m3, m, m | hash: total, pore, effective (Pa) |
| `equivalent_permeability` | `\@thickness`, `\@k` | m, m/s | hash: along, across (m/s) |
| `rankine_lateral_force` | k, gamma, h, c, surcharge, active (1 active, 0 passive) | -, N/m3, m, Pa, Pa | hash: top_pressure, bottom_pressure (Pa), force_kept, force_cut (N/m), arm_kept, arm_cut (m; undef when not defined) |
| `retaining_wall_stability` | `\@vertical`, `\@horizontal`, `\@arm_x`, `\@arm_y`, b, base_friction, adhesion, passive | N/m, m, rad, Pa, N/m | hash: vertical, horizontal, resisting_moment, overturning_moment, overturning, sliding, eccentricity, q_max, q_min |
| `terzaghi_bearing_capacity` | c, q, gamma, b, phi; options `shape` (`continuous`, `square`, `circular`), `local_shear`, `settings`, `calibration` (key of a table, for example `ufc_table_5_2`), `std_dev`, `correlation` | Pa, Pa, N/m3, m, rad | hash: q_ult, term_c, term_q, term_g, nc, nq, ng, pc, pq, pg; with `std_dev` an uncertain object for q_ult |
| `fellenius_slices` | `\@weight`, `\@width`, `\@alpha`, `\@u`, `\@c`, `\@phi` | N/m, m, rad, Pa, Pa, rad | safety factor |
| `bishop_simplified_slices` | the six slice arrays; options `max_iterations` (50), `tolerance` (1e-9) | as above | hash: factor, iterations, converged, low_m_a |
| `circle_slices` | height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, n | m, rad, N/m3, Pa | hash of six arrays (the slice columns) |
| `pile_total_capacity` | `\@side`, tip | N | total capacity (N) |
| `magnitude_scaling_factor_set` | m, key (`nceer_msf_lower`, `nceer_msf_upper`) | - | factor |

The `_batch` functions (`darcy_velocity_batch`, `critical_hydraulic_gradient_batch`, `effective_vertical_stress_batch`, `mohr_coulomb_shear_strength_batch`, `unit_weight_dry_batch`, `unit_weight_saturated_batch`, `void_ratio_from_porosity_batch`) take one array reference for each input and give an array reference; the settings forms go with the option `settings`. `Settings->validate` checks that all settings are in range.

```perl
use Math::RiceMath::Geotech qw(circle_slices fellenius_slices bishop_simplified_slices);
my $s = circle_slices(5.0, 0.5, 2.0, 8.0, 8.0, -2.0, 6.0, 18000.0, 5000.0, 0.5, 0.0, 6);
my @cols = @{$s}{qw(weight width alpha u c phi)};
my $ordinary = fellenius_slices(@cols);
my $bishop   = bishop_simplified_slices(@cols)->{factor};
```

## Release notes

- 0.001: first version. The functions with plain number inputs, uncertain results, settings, errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
