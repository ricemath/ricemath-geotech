# C library: calls of the modules soil, bearing and wall

New in `capi/src/calls.rs` (header `capi/include/ricemath_geotech.h`, written by `tools/gen_capi.py`).

- Scalar calls: `rm_geotech_<name>(args..., double* out, rm_geotech_detail* detail)` for each plain function; the status is 0 or an error code, and `out` is unchanged after an error.
- `_with` calls: `rm_geotech_<name>_with(const void* settings, args..., ...)` for `unit_weight_dry/moist/saturated/buoyant`, `unit_weights`, `layered_vertical_stress`, `terzaghi_bearing_capacity` and `groundwater_bearing_correction`.
- `rm_geotech_terzaghi_bearing_capacity_table` takes the calibration set by key (`"ufc_table_5_2"`); a wrong key gives `RM_GEOTECH_ERR_CFG_UNKNOWN_SET`.
- Enum: the Terzaghi shape is `int32_t` (`RM_GEOTECH_SHAPE_CONTINUOUS/SQUARE/CIRCULAR`); a bool is `int32_t` 0 or 1. Another value gives `RM_GEOTECH_ERR_OUT_OF_RANGE`.
- Records: `rm_geotech_unit_weights_result`, `_relative_density_result`, `_stress_profile`, `_seepage`, `_equivalent_permeability_result`, `_earth_pressure_coefficients`, `_lateral_force`, `_wall_stability`, `_bearing`, `_groundwater_correction`, `_effective_footing_result`. An optional arm has a `has_arm_*` flag.
- Slices: pointer and length (`n`); `rm_geotech_retaining_wall_stability` takes an array of `rm_geotech_wall_force`.

Accuracy: each result has the bits of the Rust call (tests in `capi/tests/calls.rs` replay `tests/data/soil.tsv`, `bearing.tsv` and `wall.tsv`).

Left out: the `_u` and `_propagate` forms and the `_table` form of the other modules; the modules settlement, slope, pile, liquefaction and batch.
