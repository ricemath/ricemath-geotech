<!-- user-page -->
# ricemath geotech for Excel (XLL add-in)

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

This add-in gives the formulas of `ricemath-geotech` as Excel functions in the namespace `RICEMATH.GEOTECH`.
It is a native add-in (a file `.xll`) over the C library of this repository, so the numbers are the same as in the
other languages. All units are SI (m, kg, s, N, Pa, rad, K). An angle is in radians.

## Install

1. Get the source folder of the library.
2. Run `sh excel-xll/build.sh`. It needs `cargo`, a C compiler and the cross compiler `x86_64-w64-mingw32-gcc`.
   It writes `excel-xll/build/ricemath_geotech.xll`.
3. In Excel for Windows (64 bit), open File, Options, Add-ins, Go, Browse, and choose the file.

## A first call

```excel
=RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY(0.25)
```
```output
0.3333333333333333
```

## How to read an error

- `#NUM!`: a number is not finite or is outside the range of the formula, or a standard deviation or a
  correlation is not valid.
- `#VALUE!`: an argument has the wrong type, the lengths of two ranges differ, or a settings text is not valid.

The function `RICEMATH.GEOTECH.LAST_ERROR()` gives the kind, the argument and the reason of the last error.

## Uncertain numbers

A function with the ending `_U` takes each uncertain input as two arguments: the value and its standard deviation.
It gives the value, the standard deviation, the warning kind and the warning input. A function with the ending
`_PROPAGATE` takes a range of values, a range of standard deviations and, optionally, the correlation matrix
(row by row). It gives a first row with the result and a second row with the gradient.

## Batch ranges

The seven `_BATCH` functions take one range per input. Ranges must have the same number of cells;
values are read row by row and returned as a single column. A single number is a one-cell range.
The maximum result length is 1,048,576 cells. Empty ranges, larger ranges and unequal lengths give
`#VALUE!`. If any element is invalid, the call gives `#NUM!`; no partial result is returned.
`UNIT_WEIGHT_DRY_BATCH` and `UNIT_WEIGHT_SATURATED_BATCH` take an optional last settings text.

## Settings

A function that uses a constant of a paper takes an optional last argument: a settings text (YAML). Without it,
the function uses the default settings. `SETTINGS_FROM_FILE(path)`, `SETTINGS_FROM_ENV()` (the variables
`RICEMATH_GEOTECH_*`) and `SETTINGS_SET_DEFAULT(text)` change the default. `SETTINGS_YAML()` writes the default as
text and `SETTINGS_DESCRIBE()` lists each setting with its unit and source.

## Functions

| Function | Inputs | Result |
| --- | --- | --- |
| `RICEMATH.GEOTECH.AT_REST_COEFFICIENT` | - | At-rest coefficient from the friction angle (rad) and the OCR. |
| `RICEMATH.GEOTECH.AT_REST_COEFFICIENT_PROPAGATE` | - | _propagate form of wall::at_rest_coefficient_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.AT_REST_COEFFICIENT_U` | - | _u form of wall::at_rest_coefficient_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MAX` | - | Largest base pressure, Pa. |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MAX_PROPAGATE` | - | _propagate form of wall::base_pressure_max_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MAX_U` | - | _u form of wall::base_pressure_max_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MIN` | - | Smallest base pressure, Pa. |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MIN_PROPAGATE` | - | _propagate form of wall::base_pressure_min_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.BASE_PRESSURE_MIN_U` | - | _u form of wall::base_pressure_min_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.BISHOP_SIMPLIFIED_SLICES` | - | Safety factor of the simplified Bishop method for n slices (iteration limit and tolerance). |
| `RICEMATH.GEOTECH.CENTRE_INFLUENCE_FACTOR` | - | Influence factor at the centre of a flexible rectangle on a deep layer. |
| `RICEMATH.GEOTECH.CENTRE_INFLUENCE_FACTOR_PROPAGATE` | - | _propagate form of settlement::centre_influence_factor_propagate: 1 inputs; correlation has 1x1 numbers row by row or is null; gradient has 1 numbers or is null. |
| `RICEMATH.GEOTECH.CENTRE_INFLUENCE_FACTOR_U` | - | _u form of settlement::centre_influence_factor_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.CIRCLE_SLICES` | - | Cut a circle under a straight slope into n slices in the buffer of the caller (angles in rad). |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS` | - | Stress under the centre of a circular load of radius a, Pa. |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_AT` | - | Stress at the distance r from the centre of a circular load of radius a, Pa. |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_AT_PROPAGATE` | - | _propagate form of settlement::circular_load_stress_at_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_AT_U` | - | _u form of settlement::circular_load_stress_at_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_PROPAGATE` | - | _propagate form of settlement::circular_load_stress_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.CIRCULAR_LOAD_STRESS_U` | - | _u form of settlement::circular_load_stress_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.CONSOLIDATION_TIME_FACTOR` | - | Time factor cv t / h_dr^2 (cv in m2/s, t in s, h_dr in m). |
| `RICEMATH.GEOTECH.CONSOLIDATION_TIME_FACTOR_PROPAGATE` | - | _propagate form of settlement::consolidation_time_factor_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.CONSOLIDATION_TIME_FACTOR_U` | - | _u form of settlement::consolidation_time_factor_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.CORNER_INFLUENCE_FACTOR` | - | Influence factor at the corner of a flexible rectangle on a deep layer. |
| `RICEMATH.GEOTECH.CORNER_INFLUENCE_FACTOR_PROPAGATE` | - | _propagate form of settlement::corner_influence_factor_propagate: 1 inputs; correlation has 1x1 numbers row by row or is null; gradient has 1 numbers or is null. |
| `RICEMATH.GEOTECH.CORNER_INFLUENCE_FACTOR_U` | - | _u form of settlement::corner_influence_factor_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.COULOMB_COEFFICIENTS` | - | Coulomb active and passive coefficients (angles in rad). |
| `RICEMATH.GEOTECH.COULOMB_KA` | - | Coulomb active coefficient (angles in rad). |
| `RICEMATH.GEOTECH.COULOMB_KA_PROPAGATE` | - | _propagate form of wall::coulomb_ka_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.COULOMB_KA_U` | - | _u form of wall::coulomb_ka_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.COULOMB_KP` | - | Coulomb passive coefficient (angles in rad). |
| `RICEMATH.GEOTECH.COULOMB_KP_PROPAGATE` | - | _propagate form of wall::coulomb_kp_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.COULOMB_KP_U` | - | _u form of wall::coulomb_kp_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT` | - | Critical hydraulic gradient. |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT_BATCH` | specific_gravity, void_ratio (ranges) | Critical hydraulic gradients, dimensionless. |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT_PROPAGATE` | - | _propagate form of soil::critical_hydraulic_gradient_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.CRITICAL_HYDRAULIC_GRADIENT_U` | - | _u form of soil::critical_hydraulic_gradient_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO` | - | Cyclic stress ratio with the settings (equivalent_stress_fraction). |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO_PROPAGATE` | - | _propagate form of cyclic_stress_ratio: 5 inputs, the first is equivalent_stress_fraction; correlation has 5x5 numbers or is null; gradient has 5 numbers or is null. |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO_U` | - | _u form of cyclic_stress_ratio with the default setting. |
| `RICEMATH.GEOTECH.CYCLIC_STRESS_RATIO_WITH_U` | - | _u form of cyclic_stress_ratio_with; the standard deviation of the setting counts. |
| `RICEMATH.GEOTECH.DARCY_FLOW` | - | Darcy flow, m3/s. |
| `RICEMATH.GEOTECH.DARCY_FLOW_PROPAGATE` | - | _propagate form of soil::darcy_flow_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.DARCY_FLOW_U` | - | _u form of soil::darcy_flow_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.DARCY_SEEPAGE` | - | Darcy velocity, flow and seepage velocity. |
| `RICEMATH.GEOTECH.DARCY_VELOCITY` | - | Darcy velocity, m/s. |
| `RICEMATH.GEOTECH.DARCY_VELOCITY_BATCH` | permeability, gradient (ranges) | Darcy velocities, m/s. |
| `RICEMATH.GEOTECH.DARCY_VELOCITY_PROPAGATE` | - | _propagate form of soil::darcy_velocity_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.DARCY_VELOCITY_U` | - | _u form of soil::darcy_velocity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION` | - | Average degree of consolidation from the time factor (Terzaghi series). |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_AT_DEPTH` | - | Degree of consolidation at the depth ratio z_over_h (0 to 2) and the time factor. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_AT_DEPTH_PROPAGATE` | - | _propagate form of settlement::degree_of_consolidation_at_depth_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_AT_DEPTH_U` | - | _u form of settlement::degree_of_consolidation_at_depth_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_HAND` | - | Degree of consolidation by the two short hand forms. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_HAND_PROPAGATE` | - | _propagate form of settlement::degree_of_consolidation_hand_propagate: 1 inputs; correlation has 1x1 numbers row by row or is null; gradient has 1 numbers or is null. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_HAND_U` | - | _u form of settlement::degree_of_consolidation_hand_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_PROPAGATE` | - | _propagate form of settlement::degree_of_consolidation_propagate: 1 inputs; correlation has 1x1 numbers row by row or is null; gradient has 1 numbers or is null. |
| `RICEMATH.GEOTECH.DEGREE_OF_CONSOLIDATION_U` | - | _u form of settlement::degree_of_consolidation_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.DEGREE_OF_SATURATION` | - | Degree of saturation from the water and void volumes, m3. |
| `RICEMATH.GEOTECH.DEGREE_OF_SATURATION_PROPAGATE` | - | _propagate form of soil::degree_of_saturation_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.DEGREE_OF_SATURATION_U` | - | _u form of soil::degree_of_saturation_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.ECCENTRICITY` | - | Eccentricity of the base resultant, m. |
| `RICEMATH.GEOTECH.ECCENTRICITY_PROPAGATE` | - | _propagate form of wall::eccentricity_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.ECCENTRICITY_U` | - | _u form of wall::eccentricity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.EFFECTIVE_FOOTING` | - | Effective footing dimensions B - 2 e_b and L - 2 e_l (m). |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS` | - | Effective vertical stress, Pa. |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_BATCH` | total_stress, pore_pressure (ranges) | Effective vertical stresses, Pa. |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_PROPAGATE` | - | _propagate form of soil::effective_vertical_stress_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_U` | - | _u form of soil::effective_vertical_stress_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.EQUIVALENT_PERMEABILITY` | - | Permeability along and across n layers (thickness m, k m/s). |
| `RICEMATH.GEOTECH.EXIT_GRADIENT_SAFETY` | - | Safety factor against the exit gradient. |
| `RICEMATH.GEOTECH.EXIT_GRADIENT_SAFETY_PROPAGATE` | - | _propagate form of soil::exit_gradient_safety_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.EXIT_GRADIENT_SAFETY_U` | - | _u form of soil::exit_gradient_safety_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.FELLENIUS_SLICES` | - | Safety factor of the ordinary method of slices (Fellenius) for n slices. |
| `RICEMATH.GEOTECH.GENERAL_BEARING_CAPACITY` | - | General bearing capacity from the factors nc, nq, ng and the shape terms pc, pq, pg. |
| `RICEMATH.GEOTECH.GENERAL_BEARING_CAPACITY_PROPAGATE` | - | _propagate form of bearing::general_bearing_capacity_propagate: 10 inputs; correlation has 10x10 numbers row by row or is null; gradient has 10 numbers or is null. |
| `RICEMATH.GEOTECH.GENERAL_BEARING_CAPACITY_U` | - | _u form of bearing::general_bearing_capacity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.GROSS_FACTOR_OF_SAFETY` | - | Gross factor of safety. |
| `RICEMATH.GEOTECH.GROSS_FACTOR_OF_SAFETY_PROPAGATE` | - | _propagate form of bearing::gross_factor_of_safety_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.GROSS_FACTOR_OF_SAFETY_U` | - | _u form of bearing::gross_factor_of_safety_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.GROUNDWATER_BEARING_CORRECTION` | - | The same with the settings. |
| `RICEMATH.GEOTECH.HANSEN_BEARING_CAPACITY` | - | Hansen bearing capacity (angles in rad). |
| `RICEMATH.GEOTECH.HANSEN_BEARING_CAPACITY_PROPAGATE` | - | _propagate form of bearing::hansen_bearing_capacity_propagate: 12 inputs; correlation has 12x12 numbers row by row or is null; gradient has 12 numbers or is null. |
| `RICEMATH.GEOTECH.HANSEN_BEARING_CAPACITY_U` | - | _u form of bearing::hansen_bearing_capacity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.IMMEDIATE_ELASTIC_SETTLEMENT` | - | Immediate elastic settlement, m (q and es in Pa; b in m). |
| `RICEMATH.GEOTECH.IMMEDIATE_ELASTIC_SETTLEMENT_PROPAGATE` | - | _propagate form of settlement::immediate_elastic_settlement_propagate: 5 inputs; correlation has 5x5 numbers row by row or is null; gradient has 5 numbers or is null. |
| `RICEMATH.GEOTECH.IMMEDIATE_ELASTIC_SETTLEMENT_U` | - | _u form of settlement::immediate_elastic_settlement_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY` | - | Safety factor of an infinite slope (beta and phi in rad; h in m; gamma in N/m3; c in Pa). |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_PROPAGATE` | - | _propagate form of slope::infinite_slope_safety_propagate: 5 inputs; correlation has 5x5 numbers row by row or is null; gradient has 5 numbers or is null. |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_U` | - | _u form of slope::infinite_slope_safety_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_WATER` | - | Safety factor of an infinite slope with a water table at the part m of the depth. |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_WATER_PROPAGATE` | - | _propagate form of slope::infinite_slope_safety_water_propagate: 8 inputs; correlation has 8x8 numbers row by row or is null; gradient has 8 numbers or is null. |
| `RICEMATH.GEOTECH.INFINITE_SLOPE_SAFETY_WATER_U` | - | _u form of slope::infinite_slope_safety_water_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.LAST_ERROR` | - | The kind, the argument and the reason of the last error. |
| `RICEMATH.GEOTECH.LAYERED_VERTICAL_STRESS` | - | The same with the settings of the caller. |
| `RICEMATH.GEOTECH.LINE_LOAD_STRESS` | - | Stress under a line load, Pa (load in N/m; x and z in m). |
| `RICEMATH.GEOTECH.LINE_LOAD_STRESS_PROPAGATE` | - | _propagate form of settlement::line_load_stress_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.LINE_LOAD_STRESS_U` | - | _u form of settlement::line_load_stress_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.LIQUEFACTION_SAFETY` | - | Factor of safety against liquefaction crr75 msf / csr. |
| `RICEMATH.GEOTECH.LIQUEFACTION_SAFETY_PROPAGATE` | - | _propagate form of liquefaction::liquefaction_safety_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.LIQUEFACTION_SAFETY_U` | - | _u form of liquefaction::liquefaction_safety_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR` | - | Magnitude scaling factor (M/7.5)^n. |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR_PROPAGATE` | - | _propagate form of liquefaction::magnitude_scaling_factor_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR_SET` | - | Magnitude scaling factor with a named exponent set given by its key (a text). |
| `RICEMATH.GEOTECH.MAGNITUDE_SCALING_FACTOR_U` | - | _u form of liquefaction::magnitude_scaling_factor_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.MEYERHOF_BEARING_CAPACITY` | - | Meyerhof bearing capacity (theta in rad). |
| `RICEMATH.GEOTECH.MEYERHOF_BEARING_CAPACITY_PROPAGATE` | - | _propagate form of bearing::meyerhof_bearing_capacity_propagate: 8 inputs; correlation has 8x8 numbers row by row or is null; gradient has 8 numbers or is null. |
| `RICEMATH.GEOTECH.MEYERHOF_BEARING_CAPACITY_U` | - | _u form of bearing::meyerhof_bearing_capacity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SAFETY` | - | Mohr-Coulomb safety factor. |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SAFETY_PROPAGATE` | - | _propagate form of soil::mohr_coulomb_safety_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SAFETY_U` | - | _u form of soil::mohr_coulomb_safety_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH` | - | Mohr-Coulomb shear strength, Pa. |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH_BATCH` | cohesion, effective_stress, friction_angle (ranges) | Shear strengths, Pa; friction angles in rad. |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH_PROPAGATE` | - | _propagate form of soil::mohr_coulomb_shear_strength_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.MOHR_COULOMB_SHEAR_STRENGTH_U` | - | _u form of soil::mohr_coulomb_shear_strength_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_FORCE` | - | Mononobe-Okabe active force, N/m. |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_FORCE_PROPAGATE` | - | _propagate form of wall::mononobe_okabe_force_propagate: 8 inputs; correlation has 8x8 numbers row by row or is null; gradient has 8 numbers or is null. |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_FORCE_U` | - | _u form of wall::mononobe_okabe_force_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KA` | - | Mononobe-Okabe active coefficient (angles in rad). |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KA_PROPAGATE` | - | _propagate form of wall::mononobe_okabe_ka_propagate: 6 inputs; correlation has 6x6 numbers row by row or is null; gradient has 6 numbers or is null. |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KA_U` | - | _u form of wall::mononobe_okabe_ka_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KP` | - | Mononobe-Okabe passive coefficient (angles in rad). |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KP_PROPAGATE` | - | _propagate form of wall::mononobe_okabe_kp_propagate: 6 inputs; correlation has 6x6 numbers row by row or is null; gradient has 6 numbers or is null. |
| `RICEMATH.GEOTECH.MONONOBE_OKABE_KP_U` | - | _u form of wall::mononobe_okabe_kp_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.NET_FACTOR_OF_SAFETY` | - | Net factor of safety. |
| `RICEMATH.GEOTECH.NET_FACTOR_OF_SAFETY_PROPAGATE` | - | _propagate form of bearing::net_factor_of_safety_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.NET_FACTOR_OF_SAFETY_U` | - | _u form of bearing::net_factor_of_safety_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.OVERTURNING_SAFETY_FACTOR` | - | Safety factor against overturning. |
| `RICEMATH.GEOTECH.OVERTURNING_SAFETY_FACTOR_PROPAGATE` | - | _propagate form of wall::overturning_safety_factor_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.OVERTURNING_SAFETY_FACTOR_U` | - | _u form of wall::overturning_safety_factor_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_ALLOWABLE_LOAD` | - | Allowable load from the ultimate load and the factor of safety. |
| `RICEMATH.GEOTECH.PILE_ALLOWABLE_LOAD_PROPAGATE` | - | _propagate form of pile::pile_allowable_load_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_ALLOWABLE_LOAD_U` | - | _u form of pile::pile_allowable_load_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_ALPHA_SIDE` | - | Side resistance by the alpha method, N (cu in Pa; p and l in m). |
| `RICEMATH.GEOTECH.PILE_ALPHA_SIDE_PROPAGATE` | - | _propagate form of pile::pile_alpha_side_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_ALPHA_SIDE_U` | - | _u form of pile::pile_alpha_side_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_ALPHA_TRANSITION` | - | The alpha factor from su and the atmospheric pressure pa (both in Pa), Eq. |
| `RICEMATH.GEOTECH.PILE_ALPHA_TRANSITION_PROPAGATE` | - | _propagate form of pile::pile_alpha_transition_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_ALPHA_TRANSITION_U` | - | _u form of pile::pile_alpha_transition_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_BETA` | - | The beta factor from the earth pressure coefficient k and the friction angle delta (rad). |
| `RICEMATH.GEOTECH.PILE_BETA_PROPAGATE` | - | _propagate form of pile::pile_beta_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_BETA_SIDE` | - | Side resistance by the beta method, N (sigma_v_eff in Pa; p and l in m). |
| `RICEMATH.GEOTECH.PILE_BETA_SIDE_PROPAGATE` | - | _propagate form of pile::pile_beta_side_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_BETA_SIDE_U` | - | _u form of pile::pile_beta_side_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_BETA_U` | - | _u form of pile::pile_beta_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_BLOCK_CAPACITY` | - | Capacity of the block of a pile group, N (b, l and z in m). |
| `RICEMATH.GEOTECH.PILE_BLOCK_CAPACITY_PROPAGATE` | - | _propagate form of pile::pile_block_capacity_propagate: 5 inputs; correlation has 5x5 numbers row by row or is null; gradient has 5 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_BLOCK_CAPACITY_U` | - | _u form of pile::pile_block_capacity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_GROUP_CAPACITY` | - | Capacity of a pile group of n piles, N (the smaller of the single piles and the block). |
| `RICEMATH.GEOTECH.PILE_GROUP_CAPACITY_PROPAGATE` | - | _propagate form of pile::pile_group_capacity_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_GROUP_CAPACITY_U` | - | _u form of pile::pile_group_capacity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_TIP` | - | Tip resistance, N (area in m2; c and sigma_v_eff in Pa). |
| `RICEMATH.GEOTECH.PILE_TIP_PROPAGATE` | - | _propagate form of pile::pile_tip_propagate: 5 inputs; correlation has 5x5 numbers row by row or is null; gradient has 5 numbers or is null. |
| `RICEMATH.GEOTECH.PILE_TIP_U` | - | _u form of pile::pile_tip_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PILE_TOTAL_CAPACITY` | - | Total capacity: the sum of n side resistances (N) and the tip resistance (N). |
| `RICEMATH.GEOTECH.POINT_LOAD_STRESS` | - | Stress under a point load, Pa (load in N; r and z in m). |
| `RICEMATH.GEOTECH.POINT_LOAD_STRESS_PROPAGATE` | - | _propagate form of settlement::point_load_stress_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.POINT_LOAD_STRESS_U` | - | _u form of settlement::point_load_stress_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOID_RATIO` | - | Porosity from the void ratio. |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOID_RATIO_PROPAGATE` | - | _propagate form of soil::porosity_from_void_ratio_propagate: 1 inputs; correlation has 1x1 numbers row by row or is null; gradient has 1 numbers or is null. |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOID_RATIO_U` | - | _u form of soil::porosity_from_void_ratio_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOLUMES` | - | Porosity from the void and total volumes, m3. |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOLUMES_PROPAGATE` | - | _propagate form of soil::porosity_from_volumes_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.POROSITY_FROM_VOLUMES_U` | - | _u form of soil::porosity_from_volumes_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.PRIMARY_CONSOLIDATION_SETTLEMENT` | - | Primary consolidation settlement, m (h in m; sigma0, d_sigma and pc in Pa). |
| `RICEMATH.GEOTECH.PRIMARY_CONSOLIDATION_SETTLEMENT_PROPAGATE` | - | _propagate form of settlement::primary_consolidation_settlement_propagate: 7 inputs; correlation has 7x7 numbers row by row or is null; gradient has 7 numbers or is null. |
| `RICEMATH.GEOTECH.PRIMARY_CONSOLIDATION_SETTLEMENT_U` | - | _u form of settlement::primary_consolidation_settlement_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.RANKINE_COEFFICIENTS` | - | Rankine active and passive coefficients (phi and beta in rad). |
| `RICEMATH.GEOTECH.RANKINE_KA` | - | Rankine active coefficient (phi and beta in rad). |
| `RICEMATH.GEOTECH.RANKINE_KA_PROPAGATE` | - | _propagate form of wall::rankine_ka_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.RANKINE_KA_U` | - | _u form of wall::rankine_ka_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.RANKINE_KP` | - | Rankine passive coefficient (phi and beta in rad). |
| `RICEMATH.GEOTECH.RANKINE_KP_PROPAGATE` | - | _propagate form of wall::rankine_kp_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.RANKINE_KP_U` | - | _u form of wall::rankine_kp_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.RANKINE_LATERAL_FORCE` | - | Rankine lateral pressures and forces. |
| `RICEMATH.GEOTECH.RANKINE_TENSION_CRACK_DEPTH` | - | Depth of the tension crack, m. |
| `RICEMATH.GEOTECH.RANKINE_TENSION_CRACK_DEPTH_PROPAGATE` | - | _propagate form of wall::rankine_tension_crack_depth_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.RANKINE_TENSION_CRACK_DEPTH_U` | - | _u form of wall::rankine_tension_crack_depth_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.RECTANGULAR_CORNER_STRESS` | - | Stress under the corner of a rectangular load b by l, Pa. |
| `RICEMATH.GEOTECH.RECTANGULAR_CORNER_STRESS_PROPAGATE` | - | _propagate form of settlement::rectangular_corner_stress_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.RECTANGULAR_CORNER_STRESS_U` | - | _u form of settlement::rectangular_corner_stress_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.RECTANGULAR_LOAD_STRESS` | - | Stress under the point (x, y) of a rectangular load b by l, Pa. |
| `RICEMATH.GEOTECH.RECTANGULAR_LOAD_STRESS_PROPAGATE` | - | _propagate form of settlement::rectangular_load_stress_propagate: 6 inputs; correlation has 6x6 numbers row by row or is null; gradient has 6 numbers or is null. |
| `RICEMATH.GEOTECH.RECTANGULAR_LOAD_STRESS_U` | - | _u form of settlement::rectangular_load_stress_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY` | - | Relative density with the flag for a value outside 0 to 1. |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY_PROPAGATE` | - | _propagate form of soil::relative_density_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY_U` | - | _u form of soil::relative_density_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.RELATIVE_DENSITY_VALUE` | - | Relative density as a number. |
| `RICEMATH.GEOTECH.RETAINING_WALL_STABILITY` | - | Stability of a retaining wall from n forces, the base width b (m), the base friction, the adhesion and the passive force. |
| `RICEMATH.GEOTECH.SATURATION_FROM_WATER_CONTENT` | - | Degree of saturation from the water content, specific gravity and void ratio. |
| `RICEMATH.GEOTECH.SATURATION_FROM_WATER_CONTENT_PROPAGATE` | - | _propagate form of soil::saturation_from_water_content_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.SATURATION_FROM_WATER_CONTENT_U` | - | _u form of soil::saturation_from_water_content_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.SECONDARY_COMPRESSION_SETTLEMENT` | - | Secondary compression settlement, m (h in m; t1 and t2 in the same time unit). |
| `RICEMATH.GEOTECH.SECONDARY_COMPRESSION_SETTLEMENT_PROPAGATE` | - | _propagate form of settlement::secondary_compression_settlement_propagate: 5 inputs; correlation has 5x5 numbers row by row or is null; gradient has 5 numbers or is null. |
| `RICEMATH.GEOTECH.SECONDARY_COMPRESSION_SETTLEMENT_U` | - | _u form of settlement::secondary_compression_settlement_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.SEEPAGE_VELOCITY` | - | Seepage velocity, m/s. |
| `RICEMATH.GEOTECH.SEEPAGE_VELOCITY_PROPAGATE` | - | _propagate form of soil::seepage_velocity_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.SEEPAGE_VELOCITY_U` | - | _u form of soil::seepage_velocity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.SETTINGS_ALIGN` | - | The alignment in bytes of the settings block of the caller. |
| `RICEMATH.GEOTECH.SETTINGS_APPLY_ENV_TEXT` | RICEMATH_GEOTECH_NO_SUCH_KEY=1\n | Apply the lines RICEMATH_GEOTECH_* of the text of a .env file. |
| `RICEMATH.GEOTECH.SETTINGS_APPLY_ENV_VAR` | RICEMATH_GEOTECH_NO_SUCH_KEY | Apply one environment variable. |
| `RICEMATH.GEOTECH.SETTINGS_DEFAULT` | - | Write the default settings into the block of the caller. |
| `RICEMATH.GEOTECH.SETTINGS_DESCRIBE` | - | One row for each setting: key, unit, citation, locator and text. |
| `RICEMATH.GEOTECH.SETTINGS_FINGERPRINT` | - | The fingerprint (FNV-1a, 64 bit) of the config text of the settings. |
| `RICEMATH.GEOTECH.SETTINGS_FROM_ENV` | - | Apply the variables RICEMATH_GEOTECH_* to the default settings; the result is the number used. |
| `RICEMATH.GEOTECH.SETTINGS_FROM_FILE` | - | Apply the config file at the path to the default settings; the result is the number of keys applied. |
| `RICEMATH.GEOTECH.SETTINGS_GET` | - | Read a number by key (name_sd gives the standard deviation as the value). |
| `RICEMATH.GEOTECH.SETTINGS_INFO` | - | One text of the entry index of the settings description (RM_GEOTECH_INFO_*), with a final zero byte. |
| `RICEMATH.GEOTECH.SETTINGS_INFO_COUNT` | - | The number of entries of the settings description. |
| `RICEMATH.GEOTECH.SETTINGS_SET` | - | Set a number (value and standard deviation) by key. |
| `RICEMATH.GEOTECH.SETTINGS_SET_DEFAULT` | - | Apply the section geotech of the text of a .yml file. |
| `RICEMATH.GEOTECH.SETTINGS_SET_FRACTION` | - | Set an exact number by key from the fraction num / den. |
| `RICEMATH.GEOTECH.SETTINGS_SET_NAMED` | - | Set a field from a named set (for example constants from codata2022). |
| `RICEMATH.GEOTECH.SETTINGS_SIZE` | - | The size in bytes of the settings block of the caller. |
| `RICEMATH.GEOTECH.SETTINGS_VALIDATE` | - | Check that all settings are in their ranges. |
| `RICEMATH.GEOTECH.SETTINGS_YAML` | - | Write the settings as config text into a buffer. |
| `RICEMATH.GEOTECH.SLIDING_SAFETY_FACTOR` | - | Safety factor against sliding. |
| `RICEMATH.GEOTECH.SLIDING_SAFETY_FACTOR_PROPAGATE` | - | _propagate form of wall::sliding_safety_factor_propagate: 6 inputs; correlation has 6x6 numbers row by row or is null; gradient has 6 numbers or is null. |
| `RICEMATH.GEOTECH.SLIDING_SAFETY_FACTOR_U` | - | _u form of wall::sliding_safety_factor_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.STRIP_LOAD_STRESS` | - | Stress at the distance x from the centre line of a strip of width b, Pa. |
| `RICEMATH.GEOTECH.STRIP_LOAD_STRESS_PROPAGATE` | - | _propagate form of settlement::strip_load_stress_propagate: 4 inputs; correlation has 4x4 numbers row by row or is null; gradient has 4 numbers or is null. |
| `RICEMATH.GEOTECH.STRIP_LOAD_STRESS_U` | - | _u form of settlement::strip_load_stress_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY` | - | Terzaghi bearing capacity with the settings (local_shear_fraction). |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY_PROPAGATE` | - | _propagate form of terzaghi_bearing_capacity: 5 inputs (c, q, gamma, b, phi); correlation has 5x5 numbers row by row or is null; gradient has 5 numbers or is null. |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY_TABLE` | - | Terzaghi bearing capacity with the settings and a calibration set of Table 5-2 given by its key (a text). |
| `RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY_U` | - | _u form of terzaghi_bearing_capacity: shape is 0 (continuous), 1 (square) or 2 (circular); local_shear is 0 or not 0. |
| `RICEMATH.GEOTECH.TIME_FACTOR_FROM_DEGREE` | - | Time factor from the average degree of consolidation. |
| `RICEMATH.GEOTECH.TIME_FACTOR_FROM_DEGREE_PROPAGATE` | - | _propagate form of settlement::time_factor_from_degree_propagate: 1 inputs; correlation has 1x1 numbers row by row or is null; gradient has 1 numbers or is null. |
| `RICEMATH.GEOTECH.TIME_FACTOR_FROM_DEGREE_U` | - | _u form of settlement::time_factor_from_degree_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.UNIT_WEIGHTS` | - | The four unit weights with the settings. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT` | - | Buoyant unit weight, N/m3, with the settings. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT_PROPAGATE` | - | _propagate form of soil::unit_weight_buoyant_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT_U` | - | _u form of soil::unit_weight_buoyant_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY` | - | Dry unit weight, N/m3, with the settings. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY_BATCH` | specific_gravity, void_ratio, [settings] (ranges) | Dry unit weights, N/m3. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY_PROPAGATE` | - | _propagate form of soil::unit_weight_dry_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_DRY_U` | - | _u form of soil::unit_weight_dry_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST` | - | Moist unit weight, N/m3, with the settings. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST_PROPAGATE` | - | _propagate form of soil::unit_weight_moist_propagate: 3 inputs; correlation has 3x3 numbers row by row or is null; gradient has 3 numbers or is null. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST_U` | - | _u form of soil::unit_weight_moist_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED` | - | Saturated unit weight, N/m3, with the settings. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED_BATCH` | specific_gravity, void_ratio, [settings] (ranges) | Saturated unit weights, N/m3. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED_PROPAGATE` | - | _propagate form of soil::unit_weight_saturated_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED_U` | - | _u form of soil::unit_weight_saturated_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY` | - | Void ratio from the porosity. |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY_BATCH` | porosity (ranges) | Void ratios, dimensionless. |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY_PROPAGATE` | - | _propagate form of soil::void_ratio_from_porosity_propagate: 1 inputs; correlation has 1x1 numbers row by row or is null; gradient has 1 numbers or is null. |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_POROSITY_U` | - | _u form of soil::void_ratio_from_porosity_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_VOLUMES` | - | Void ratio from the void and solid volumes, m3. |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_VOLUMES_PROPAGATE` | - | _propagate form of soil::void_ratio_from_volumes_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.VOID_RATIO_FROM_VOLUMES_U` | - | _u form of soil::void_ratio_from_volumes_u: a value and a standard deviation for each input. |
| `RICEMATH.GEOTECH.WATER_CONTENT` | - | Water content from the water and solid masses, kg. |
| `RICEMATH.GEOTECH.WATER_CONTENT_PROPAGATE` | - | _propagate form of soil::water_content_propagate: 2 inputs; correlation has 2x2 numbers row by row or is null; gradient has 2 numbers or is null. |
| `RICEMATH.GEOTECH.WATER_CONTENT_U` | - | _u form of soil::water_content_u: a value and a standard deviation for each input. |

## Release notes

First version: all functions of the C library, the settings forms and the uncertain forms.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
