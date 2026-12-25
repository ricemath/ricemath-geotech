# C library: the calls with uncertainty

## New signatures
All are in `capi/include/ricemath_geotech.h` (generated). Each gives an `int32_t` status; after an error the outputs are unchanged.

- `rm_geotech_<name>_u([const void* settings,] rm_geotech_measured a, ..., rm_geotech_uncertain* out, rm_geotech_detail* detail)`
- `rm_geotech_<name>_propagate([const void* settings,] const double* values, const double* std_devs, const double* correlation, rm_geotech_uncertain* out, double* gradient, rm_geotech_detail* detail)`

`correlation` has N x N numbers row by row, or is null for none. `gradient` has N numbers, or is null to skip it. A warning is a field of `rm_geotech_uncertain` (`warning_kind`, `warning_input`), never an error. A result that is not available gives `RM_GEOTECH_ERR_UNAVAILABLE` with the reason in `detail.reason`. A bad standard deviation gives `RM_GEOTECH_ERR_BAD_STD_DEV` with the input name.

Rows: 63 plain rows and 4 rows with settings (`unit_weight_*`) come from one table, `forms_table!`. Five more plain bearing rows were added to it by hand. `terzaghi_bearing_capacity_u/_propagate` (shape and local-shear flag) and the three `cyclic_stress_ratio` forms are written separately.

## Tests
`capi/tests/uncertain.rs`: the table against all `_u` and `_propagate` names in `src/`; the reference files replayed with the bits of the Rust `_propagate` call (1 % standard deviation); `near_limit` and `outside_calibration` once each; `Unavailable` once; an exact input equal to the plain call.

## Left out
- `_budget`: the crate has no `_budget` function (only the `Budget` type), so there is nothing to export. The C struct `rm_geotech_budget` exists and is ready.
- Not exported: `effective_footing_*`, `groundwater_bearing_correction_*` (two outputs), `rankine_lateral_force_*` (enum argument), `fellenius_slices_*` and `bishop_simplified_slices_*` (slice arguments), `unit_weights_u` and `darcy_seepage_u` (record results). The test `table_matches_public_functions` lists them as open.
