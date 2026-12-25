# Batch calls and vector kernels

Part 1 (this page): the batch calls with scalar kernels. No timing was measured yet; parts 2 to 4 measure.
The scalar function is the definition; a batch result has its bits (no fused multiply-add, no reordered sum).

## Candidates of PLAN.md and the choice

The only candidate of PLAN.md is "each function that a user calls for a table of loads or sizes, or for a Monte Carlo sample". Chosen (plain forms, f64):

| Batch call | Plain function | SIMD candidate |
|---|---|---|
| `void_ratio_from_porosity_batch` | `soil::void_ratio_from_porosity` | yes: subtract, divide |
| `effective_vertical_stress_batch` | `soil::effective_vertical_stress` | yes: subtract |
| `darcy_velocity_batch` | `soil::darcy_velocity` | yes: multiply |
| `critical_hydraulic_gradient_batch` | `soil::critical_hydraulic_gradient` | yes: subtract, divide |
| `unit_weight_dry_batch` | `soil::unit_weight_dry_with` | yes: multiply, add, divide |
| `unit_weight_saturated_batch` | `soil::unit_weight_saturated_with` | yes: add, multiply, divide |
| `mohr_coulomb_shear_strength_batch` | `soil::mohr_coulomb_shear_strength` | no: time is mostly in `tan` |

Left out, with the reason:

- Functions of `bearing`, `slope`, `pile`, `liquefaction`: most time is in `exp`, `pow`, `tan` or `atan` (bearing factors, Bishop slices); not SIMD candidates. They return structs or take slices already.
- `settlement` functions (consolidation time factor, degree of consolidation): series with `exp` and `sin`; not candidates.
- Earth pressure coefficients (`wall`): `sin`, `cos`, `sqrt` of trigonometric terms; time is in `sin` and `cos`; not candidates.
- The `_u` and `_propagate` forms: they take correlated inputs and matrices; not a table call.
- Other soil functions (`water_content`, `degree_of_saturation`, ...): same kind as the chosen ones; the choice is limited to 7 (limit 4 to 10). They can follow later.

## Whether a vector kernel could give a gain

The six functions marked yes are a fixed sequence of add, subtract, multiply and divide, so a vector kernel with the same operations in the same order can keep the bits. Each element is a few operations, so memory and the validity checks may limit the gain; parts 2 to 4 must measure it before a kernel ships. `mohr_coulomb_shear_strength_batch` is not a candidate.
