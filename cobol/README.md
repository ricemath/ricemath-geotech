<!-- user-page -->
# ricemath-geotech for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#vb)

This package lets a COBOL program call the geotechnical functions of the ricemath-geotech C library.
The functions cover soil properties, bearing capacity, retaining walls, settlement, slope stability,
piles and liquefaction. All units are SI (m, kg, s, N, Pa, rad). Angles are in radians.

The package has copybooks (`cobol/copy/`) and one small C file (`cobol/src/geotech_cobol.c`). The
COBOL program calls the C functions directly with `CALL "rm_geotech_..."`.

## Install

You need GnuCOBOL 3.2 (`cobc`), a C compiler and a Rust toolchain. From the source folder:

```sh
cargo build --release -p ricemath-geotech-capi
cc -std=c99 -c cobol/src/geotech_cobol.c -o geotech_cobol.o
cobc -x -free -fstatic-call -I cobol/copy -o my_program my_program.cob geotech_cobol.o \
    -L target/release -lricemath_geotech_capi -ldl -lpthread -lm
```

In the program, add `COPY "geotech-const.cpy".`, `COPY "geotech-structs.cpy".` and
`COPY "geotech-args.cpy".` to WORKING-STORAGE SECTION. They give the status codes, one group for
each C structure and the work items for the arguments.

## Example

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "geotech-const.cpy".
COPY "geotech-structs.cpy".
COPY "geotech-args.cpy".
01 POROSITY COMP-2 VALUE 0.25.
01 BAD-POROSITY COMP-2 VALUE 2.0.
01 SG COMP-2 VALUE 2.65.
01 VOID-RATIO COMP-2 VALUE 0.6.
01 WATER-WEIGHT COMP-2 VALUE 9810.0.
01 KEY-TEXT PIC X(17) VALUE "unit_weight_water".
01 KEY-LEN PIC 9(18) COMP-5 VALUE 17.
01 SHOWN PIC Z(5)9.999999.
01 SHOWN-CODE PIC Z9.
01 SHOWN-SD PIC Z(5)9.999999.
PROCEDURE DIVISION.
MAIN.
*> A plain call: the void ratio of a soil with a porosity of 0.25.
    CALL "rm_geotech_void_ratio_from_porosity" USING
        BY VALUE POROSITY BY REFERENCE GT-OUT BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    COMPUTE SHOWN ROUNDED = GT-OUT
    DISPLAY "void ratio: " FUNCTION TRIM(SHOWN)
*> The same call with an uncertainty: a measured number has a value and a standard deviation.
    MOVE POROSITY TO GT-MEASURED-VALUE
    MOVE 0.01 TO GT-MEASURED-STD-DEV
    CALL "rm_geotech_cobol_void_ratio_from_porosity_u" USING
        BY REFERENCE GT-MEASURED BY REFERENCE GT-UNCERTAIN BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    COMPUTE SHOWN ROUNDED = GT-UNCERTAIN-VALUE
    COMPUTE SHOWN-SD ROUNDED = GT-UNCERTAIN-STD-DEV
    DISPLAY "void ratio: " FUNCTION TRIM(SHOWN) " +- " FUNCTION TRIM(SHOWN-SD)
*> A setting: change the unit weight of water, then give the settings to the call.
    CALL "rm_geotech_settings_default" USING
        BY REFERENCE GT-SETTINGS-BUF BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    CALL "rm_geotech_settings_set" USING
        BY REFERENCE GT-SETTINGS-BUF BY REFERENCE KEY-TEXT BY VALUE KEY-LEN
        BY VALUE WATER-WEIGHT BY VALUE GT-ZERO BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    CALL "rm_geotech_unit_weight_dry_with" USING
        BY REFERENCE GT-SETTINGS-BUF BY VALUE SG BY VALUE VOID-RATIO
        BY REFERENCE GT-OUT BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    COMPUTE SHOWN ROUNDED = GT-OUT
    DISPLAY "dry unit weight with another setting, N/m3: " FUNCTION TRIM(SHOWN)
*> An error: a porosity of 2 is not possible. The status is 3 and the detail names the argument.
    CALL "rm_geotech_void_ratio_from_porosity" USING
        BY VALUE BAD-POROSITY BY REFERENCE GT-OUT BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    INSPECT GT-DETAIL-ARGUMENT CONVERTING X"00" TO SPACE
    INSPECT GT-DETAIL-REASON CONVERTING X"00" TO SPACE
    MOVE GT-STATUS TO SHOWN-CODE
    DISPLAY "status: " FUNCTION TRIM(SHOWN-CODE)
    DISPLAY "argument: " FUNCTION TRIM(GT-DETAIL-ARGUMENT)
    STOP RUN.
```

The program prints:

```text
void ratio: 0.333333
void ratio: 0.333333 +- 0.017778
dry unit weight with another setting, N/m3: 16247.812500
status: 3
argument: porosity
```

## How to read an error

Each function returns a status in `RETURNING`. Status 0 (`GT-OK`) means success. Any other status is an
error: the names are in `geotech-const.cpy` (for example `GT-ERR-OUT-OF-RANGE` is 3,
`GT-ERR-NULL-POINTER` is 1). The group `GT-DETAIL` holds the kind of the error and the name of the
argument. Give its address to the last argument of each call. The text fields end with a zero byte:
change it to a space before you display the text, as the example does.

## How to give an uncertainty

A measured number has a value and a standard deviation (group `GT-MEASURED`). The form `_u` of a
function takes one measured number for each real input and gives a `GT-UNCERTAIN` group (value,
standard deviation and a warning). COBOL cannot pass a group by value, so call the C wrapper
`rm_geotech_cobol_<name>_u` with the address of each measured number (`GT-M1`, `GT-M2` and so on are
ready for this). The form `_propagate` takes arrays of values and standard deviations, a
correlation matrix and gives the gradient. The rules are in
`spec/uncertainty.md`.

## Settings

A function that uses a constant of a paper has a form `_with`. Its first argument is the settings
block (`GT-SETTINGS-BUF`). Use these calls:

- `rm_geotech_settings_default`: write the default settings.
- `rm_geotech_settings_set`, `_set_fraction`, `_set_named`: change one setting.
- `rm_geotech_settings_get`: read one setting.
- `rm_geotech_settings_apply_yaml`: apply the text of a YAML file that you read.
- `rm_geotech_settings_apply_env_text` and `_apply_env_var`: apply the variables `RICEMATH_GEOTECH_*`.
- `rm_geotech_settings_yaml`: write the settings as YAML.
- `rm_geotech_settings_info_count` and `rm_geotech_settings_info`: describe each setting (key, unit, citation, text).

The parser is the one of the C library. The settings are in [docs/pages/settings.md](../docs/pages/settings.md).

## Functions

The call is `rm_geotech_<function>`. The list shows the inputs in the order of the call, the result,
its unit and the forms: plain, `with` (settings), `u` (uncertain), `propagate`, `batch`.

<!-- functions -->
| Function | Inputs | Result | Unit | Forms |
| --- | --- | --- | --- | --- |
| `void_ratio_from_porosity` | porosity | Void ratio from the porosity | e (-), n (-) | batch, plain, u, propagate |
| `effective_vertical_stress` | total_stress, pore_pressure | Effective vertical stress, Pa | Pa | batch, plain, u, propagate |
| `darcy_velocity` | permeability, gradient | Darcy velocity, m/s | m/s | batch, plain, u, propagate |
| `critical_hydraulic_gradient` | specific_gravity, void_ratio | Critical hydraulic gradient | - | batch, plain, u, propagate |
| `unit_weight_dry` | specific_gravity, void_ratio | Dry unit weight, N/m3 | N/m^3 | batch, plain, with, u, propagate |
| `unit_weight_saturated` | specific_gravity, void_ratio | Saturated unit weight, N/m3 | N/m^3 | batch, plain, with, u, propagate |
| `mohr_coulomb_shear_strength` | cohesion, effective_stress, friction_angle | Mohr-Coulomb shear strength, Pa | Pa, rad | batch, plain, u, propagate |
| `layered_vertical_stress` | thickness, unit_weight, n, water_depth, z | Stresses at depth `z` in `n` layers (`thickness` m, `unit_weight` N/m3), water table at `water_depth` m | m, N/m^3, Pa | plain, with |
| `equivalent_permeability` | thickness, k, n | Permeability along and across `n` layers (`thickness` m, `k` m/s) | m, m/s | plain |
| `rankine_lateral_force` | k, gamma, h, c, surcharge, active | Rankine lateral pressures and forces | Pa, N/m, m | plain |
| `retaining_wall_stability` | forces, n, b, base_friction, adhesion, passive | Stability of a retaining wall from `n` forces, the base width `b` (m), the base friction, the adhesion and the passive force | N/m, N m/m, Pa | plain |
| `terzaghi_bearing_capacity` | c, q, gamma, b, phi, shape, local_shear | Terzaghi bearing capacity | Pa, N/m^3, m, rad | plain, with, u, propagate |
| `terzaghi_bearing_capacity_table` | set_key, set_key_len, c, q, gamma, b, phi, shape, local_shear | Terzaghi bearing capacity with the settings and a calibration set of Table 5-2 given by its key (a text) | - | plain |
| `fellenius_slices` | slices, n | Safety factor of the ordinary method of slices (Fellenius) for `n` slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa | plain |
| `bishop_simplified_slices` | slices, n, max_iterations, tolerance | Safety factor of the simplified Bishop method for `n` slices (iteration limit and tolerance) | dimensionless; as fellenius_slices | plain |
| `circle_slices` | height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, n | Cut a circle under a straight slope into `n` slices in the buffer of the caller (angles in rad) | lengths in m, gamma in N/m^3, c in Pa, angles in rad | plain |
| `pile_total_capacity` | side, n, tip | Total capacity: the sum of `n` side resistances (N) and the tip resistance (N) | N | plain |
| `magnitude_scaling_factor_set` | m, set_key, set_key_len | Magnitude scaling factor with a named exponent set given by its key (a text) | - | plain |
| `porosity_from_void_ratio` | void_ratio | Porosity from the void ratio | n (-), e (-) | plain, u, propagate |
| `void_ratio_from_volumes` | void_volume, solid_volume | Void ratio from the void and solid volumes, m3 | Vv, Vs (m^3) | plain, u, propagate |
| `porosity_from_volumes` | void_volume, total_volume | Porosity from the void and total volumes, m3 | Vv, V (m^3) | plain, u, propagate |
| `degree_of_saturation` | water_volume, void_volume | Degree of saturation from the water and void volumes, m3 | Vw, Vv (m^3) | plain, u, propagate |
| `water_content` | water_mass, solid_mass | Water content from the water and solid masses, kg | mw, ms (kg) | plain, u, propagate |
| `saturation_from_water_content` | water_content, specific_gravity, void_ratio | Degree of saturation from the water content, specific gravity and void ratio | all (-) | plain, u, propagate |
| `unit_weight_moist` | specific_gravity, void_ratio, saturation | Moist unit weight, N/m3 | N/m^3 | plain, with, u, propagate |
| `unit_weight_buoyant` | specific_gravity, void_ratio | Buoyant unit weight, N/m3 | N/m^3 | plain, with, u, propagate |
| `unit_weights` | gs, e, s | The four unit weights from Gs, e and S | N/m^3 | plain, with |
| `relative_density_value` | void_ratio, e_max, e_min | Relative density as a number | - | plain |
| `relative_density` | e, e_max, e_min | Relative density with the flag for a value outside 0 to 1 | e (-) | plain, u, propagate |
| `darcy_flow` | permeability, gradient, area | Darcy flow, m3/s | m^3/s | plain, u, propagate |
| `seepage_velocity` | permeability, gradient, porosity | Seepage velocity, m/s | m/s | plain, u, propagate |
| `darcy_seepage` | k, i, area, porosity | Darcy velocity, flow and seepage velocity | m/s, m^3/s | plain |
| `exit_gradient_safety` | critical_gradient, exit_gradient | Safety factor against the exit gradient | - | plain, u, propagate |
| `mohr_coulomb_safety` | major_stress, minor_stress, cohesion, friction_angle | Mohr-Coulomb safety factor | Pa, rad | plain, u, propagate |
| `rankine_ka` | phi, beta | Rankine active coefficient (phi and beta in rad) | dimensionless | plain, u, propagate |
| `rankine_kp` | phi, beta | Rankine passive coefficient (phi and beta in rad) | dimensionless | plain, u, propagate |
| `rankine_coefficients` | phi, beta | Rankine active and passive coefficients (phi and beta in rad) | dimensionless | plain |
| `rankine_tension_crack_depth` | c, gamma, ka | Depth of the tension crack, m | m | plain, u, propagate |
| `coulomb_ka` | phi, delta, beta, theta | Coulomb active coefficient (angles in rad) | dimensionless | plain, u, propagate |
| `coulomb_kp` | phi, delta, beta, theta | Coulomb passive coefficient (angles in rad) | dimensionless | plain, u, propagate |
| `coulomb_coefficients` | phi, delta, beta, theta | Coulomb active and passive coefficients (angles in rad) | dimensionless | plain |
| `at_rest_coefficient` | phi, ocr | At-rest coefficient from the friction angle (rad) and the OCR | dimensionless | plain, u, propagate |
| `mononobe_okabe_ka` | phi, delta, beta, theta, kh, kv | Mononobe-Okabe active coefficient (angles in rad) | dimensionless | plain, u, propagate |
| `mononobe_okabe_kp` | phi, delta, beta, theta, kh, kv | Mononobe-Okabe passive coefficient (angles in rad) | dimensionless | plain, u, propagate |
| `mononobe_okabe_force` | phi, delta, beta, theta, kh, kv, gamma, h | Mononobe-Okabe active force, N/m | N/m | plain, u, propagate |
| `overturning_safety_factor` | resisting_moment, overturning_moment | Safety factor against overturning | dimensionless | plain, u, propagate |
| `sliding_safety_factor` | vertical, base_friction, adhesion, b, passive, horizontal | Safety factor against sliding | dimensionless | plain, u, propagate |
| `eccentricity` | b, resisting_moment, overturning_moment, vertical | Eccentricity of the base resultant, m | m | plain, u, propagate |
| `base_pressure_max` | vertical, b, e | Largest base pressure, Pa | Pa | plain, u, propagate |
| `base_pressure_min` | vertical, b, e | Smallest base pressure, Pa | Pa | plain, u, propagate |
| `meyerhof_bearing_capacity` | c, q, gamma, b, l, df, phi, theta | Meyerhof bearing capacity (theta in rad) | Pa, N/m^3, m, rad | plain, u, propagate |
| `hansen_bearing_capacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Hansen bearing capacity (angles in rad) | Pa, N/m^3, m, N, rad | plain, u, propagate |
| `general_bearing_capacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | General bearing capacity from the factors nc, nq, ng and the shape terms pc, pq, pg | Pa, N/m^3, m | plain, u, propagate |
| `groundwater_bearing_correction` | gamma, gamma_sat, df, b, dw | Surcharge and unit weight for a water table at depth dw (m) | N/m^3, m, Pa | plain, with |
| `effective_footing` | b, l, e_b, e_l | Effective footing dimensions B - 2 e_b and L - 2 e_l (m) | m | plain |
| `gross_factor_of_safety` | q_ult, q_applied | Gross factor of safety | Pa | plain, u, propagate |
| `net_factor_of_safety` | q_ult, q_applied, q0 | Net factor of safety | Pa | plain, u, propagate |
| `point_load_stress` | load, r, z | Stress under a point load, Pa (load in N; r and z in m) | load (N), r, z (m); result Pa | plain, u, propagate |
| `line_load_stress` | load, x, z | Stress under a line load, Pa (load in N/m; x and z in m) | load (N/m), x, z (m); result Pa | plain, u, propagate |
| `strip_load_stress` | q, x, z, b | Stress at the distance x from the centre line of a strip of width b, Pa | q (Pa), x, z, b (m); result Pa | plain, u, propagate |
| `circular_load_stress` | q, z, a | Stress under the centre of a circular load of radius a, Pa | q (Pa), z, a (m); result Pa | plain, u, propagate |
| `circular_load_stress_at` | q, z, r, a | Stress at the distance r from the centre of a circular load of radius a, Pa | q (Pa), z, r, a (m); result Pa | plain, u, propagate |
| `rectangular_corner_stress` | q, b, l, z | Stress under the corner of a rectangular load b by l, Pa | q (Pa), b, l, z (m); result Pa | plain, u, propagate |
| `rectangular_load_stress` | q, b, l, x, y, z | Stress under the point (x, y) of a rectangular load b by l, Pa | q (Pa), b, l, x, y, z (m); result Pa | plain, u, propagate |
| `primary_consolidation_settlement` | h, e0, cc, cr, sigma0, d_sigma, pc | Primary consolidation settlement, m (h in m; sigma0, d_sigma and pc in Pa) | h (m), stresses (Pa) | plain, u, propagate |
| `consolidation_time_factor` | cv, t, h_dr | Time factor cv t / h_dr^2 (cv in m2/s, t in s, h_dr in m) | cv (m^2/s), t (s), h_dr (m) | plain, u, propagate |
| `degree_of_consolidation` | tv | Average degree of consolidation from the time factor (Terzaghi series) | tv (no unit) | plain, u, propagate |
| `time_factor_from_degree` | u | Time factor from the average degree of consolidation | u (no unit) | plain, u, propagate |
| `degree_of_consolidation_at_depth` | z_over_h, tv | Degree of consolidation at the depth ratio z_over_h (0 to 2) and the time factor | z/H, tv (no unit) | plain, u, propagate |
| `degree_of_consolidation_hand` | tv | Degree of consolidation by the two short hand forms | tv (no unit) | plain, u, propagate |
| `immediate_elastic_settlement` | q, b, es, nu, influence | Immediate elastic settlement, m (q and es in Pa; b in m) | q (Pa), b (m), es (Pa) | plain, u, propagate |
| `corner_influence_factor` | l_over_b | Influence factor at the corner of a flexible rectangle on a deep layer | m (no unit) | plain, u, propagate |
| `centre_influence_factor` | l_over_b | Influence factor at the centre of a flexible rectangle on a deep layer | m (no unit) | plain, u, propagate |
| `secondary_compression_settlement` | c_alpha, e_p, h, t1, t2 | Secondary compression settlement, m (h in m; t1 and t2 in the same time unit) | h (m), t1, t2 (same unit) | plain, u, propagate |
| `infinite_slope_safety` | beta, h, gamma, c, phi | Safety factor of an infinite slope (beta and phi in rad; h in m; gamma in N/m3; c in Pa) | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | plain, u, propagate |
| `infinite_slope_safety_water` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m | Safety factor of an infinite slope with a water table at the part m of the depth | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | plain, u, propagate |
| `pile_alpha_side` | alpha, cu, p, l | Side resistance by the alpha method, N (cu in Pa; p and l in m) | N; cu in Pa, p and l in m | plain, u, propagate |
| `pile_beta` | k, delta | The beta factor from the earth pressure coefficient k and the friction angle delta (rad) | dimensionless; delta in rad | plain, u, propagate |
| `pile_beta_side` | beta, sigma_v_eff, p, l | Side resistance by the beta method, N (sigma_v_eff in Pa; p and l in m) | N; sigma_v_eff in Pa, p and l in m | plain, u, propagate |
| `pile_tip` | area, c, nc, sigma_v_eff, nq | Tip resistance, N (area in m2; c and sigma_v_eff in Pa) | N; area in m^2, stresses in Pa | plain, u, propagate |
| `pile_allowable_load` | q_ult, fs | Allowable load from the ultimate load and the factor of safety | N | plain, u, propagate |
| `pile_alpha_transition` | su, pa, coefficient, exponent | The alpha factor from su and the atmospheric pressure pa (both in Pa), Eq | dimensionless; su, pa in the same unit | plain, u, propagate |
| `pile_block_capacity` | b, l, z, side_shear, base_resistance | Capacity of the block of a pile group, N (b, l and z in m) | N; lengths in m, stresses in Pa | plain, u, propagate |
| `pile_group_capacity` | n, single, efficiency, block | Capacity of a pile group of n piles, N (the smaller of the single piles and the block) | N | plain, u, propagate |
| `cyclic_stress_ratio` | a_max_over_g, sigma_v, sigma_v_eff, r_d | Cyclic stress ratio (sigma_v and sigma_v_eff in Pa), the default equivalent_stress_fraction | dimensionless; stresses in Pa | plain, with, u, with u, propagate |
| `magnitude_scaling_factor` | m, n | Magnitude scaling factor (M/7.5)^n | dimensionless | plain, u, propagate |
| `liquefaction_safety` | crr75, msf, csr | Factor of safety against liquefaction crr75 msf / csr | dimensionless | plain, u, propagate |
<!-- /functions -->

The full text for each function is in [docs/pages/functions.md](../docs/pages/functions.md).

## Release notes

- Version 0.1.0: first COBOL package. All functions of the C header, the settings, the uncertain
  forms, the generator `tools/gen_cobol.py` and the tests in `cobol/tests/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
