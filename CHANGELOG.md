# Changelog

## Unreleased
- C library `capi/` (crate `ricemath-geotech-capi`): status codes, the settings record and the config text through `rm_geotech_*` calls, with the generated header `capi/include/ricemath_geotech.h`.
- C library: the plain calls and the `_with` calls (settings block first) of the modules `soil`, `bearing` and `wall`. Enums are `int32_t` with named constants (`RM_GEOTECH_SHAPE_*`), a slice is a pointer and a length, and a calibration set goes in by its key (an unknown key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`). Wall has no `_with` call because no wall function takes settings.
- C library: the plain calls of the modules `settlement`, `slope`, `pile` and `liquefaction`, and the `_with` call of `cyclic_stress_ratio`. `magnitude_scaling_factor_set` takes the key of the set (an unknown key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`). Slices are `rm_geotech_slice` arrays with a length; the Bishop call writes `rm_geotech_bishop_outcome`. The other functions of these modules use no setting, so they have no `_with` call. The `_u` and `_propagate` forms are not in the C library yet.
- C library: the `_u` and `_propagate` calls of the modules `soil`, `bearing`, `wall`, `settlement`, `slope` (infinite slope), `pile` and `liquefaction`, written from one table (`forms_table!` in `capi/src/uncertain_calls.rs`). `_u` takes an `rm_geotech_measured` for each input; `_propagate` takes values, standard deviations, a correlation matrix row by row (or null) and a gradient buffer (or null). A warning is a field of `rm_geotech_uncertain`; a result that is not available gives `RM_GEOTECH_ERR_UNAVAILABLE` and the reason in the detail struct. Not exported yet: the forms of `effective_footing`, `groundwater_bearing_correction`, `rankine_lateral_force`, the slices methods, `unit_weights_u` and `darcy_seepage_u` (extra arguments or record results). The crate has no `_budget` function yet, so none is exported.

- The rules of the library: settings with cited constants (`spec/settings.md`), uncertainty and exact numbers (`spec/uncertainty.md`), the first set of constants and the planner records of the calibrations.
- Modules `error`, `uncertain`, `settings` and `config`: the error type, the types with uncertainty, `Settings` with the CODATA 2022 constants and the `.yml` and `.env` config text.
- Exact numbers stay exact: `spec/exact.md`, module `exact`, fractions `p/q` in config text, `Settings::set_fraction` and the gate check `tools/check_exact_numbers.py`.
- Module `soil`: phase relations, unit weights, effective and layered stress, Darcy seepage, critical gradient and Mohr-Coulomb strength, with the setting `unit_weight_water`.
- Module `bearing`: Terzaghi, Meyerhof and Brinch Hansen bearing capacity, the general form, the groundwater correction, effective footing and factors of safety, with the setting `local_shear_fraction` and the calibration set `ufc_table_5_2`.
- Module `wall`: Rankine, Coulomb, at-rest and Mononobe-Okabe earth pressure coefficients, Rankine lateral force with the tension zone, and gravity wall stability with the base pressure.
- Module `settlement`: stress under point, line, strip, circular and rectangular loads, primary and secondary settlement, the time rate of consolidation (series with exact small-time form) and immediate elastic settlement.
- Module `slope` (first part): infinite slope safety factor, dry and with a water table and seepage.
- Module `pile`: alpha and beta side resistance, tip resistance, total and allowable load, block and group capacity (UFC 3-220-20 chapter 6).
- Module `slope`: ordinary and simplified Bishop methods of slices, and a helper that cuts a circle into slices.
- Module `liquefaction`: cyclic stress ratio, magnitude scaling factor with the NCEER sets and the liquefaction factor of safety, with the setting `equivalent_stress_fraction`; the CRR curve is left out.
- Module `batch`: batch calls with scalar kernels (slices in, slices out, typed length errors) for seven soil functions; the results have the same bits as the plain functions.
- Gate: a build for a microcontroller (`thumbv7em-none-eabihf`, without `std`, with and without `simd`).
