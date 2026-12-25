# Batch calls (Rust)

Module `ricemath_geotech::batch`. Each call takes one slice for each input and a result slice `out`. All lengths must be equal. Each returns `BatchResult = Result<Option<ElementError>, BatchError>`.

```rust
pub fn void_ratio_from_porosity_batch(porosity: &[f64], out: &mut [f64]) -> BatchResult
pub fn effective_vertical_stress_batch(total_stress: &[f64], pore_pressure: &[f64], out: &mut [f64]) -> BatchResult
pub fn darcy_velocity_batch(permeability: &[f64], gradient: &[f64], out: &mut [f64]) -> BatchResult
pub fn critical_hydraulic_gradient_batch(specific_gravity: &[f64], void_ratio: &[f64], out: &mut [f64]) -> BatchResult
pub fn unit_weight_dry_batch(settings: &Settings, specific_gravity: &[f64], void_ratio: &[f64], out: &mut [f64]) -> BatchResult
pub fn unit_weight_saturated_batch(settings: &Settings, specific_gravity: &[f64], void_ratio: &[f64], out: &mut [f64]) -> BatchResult
pub fn mohr_coulomb_shear_strength_batch(cohesion: &[f64], effective_stress: &[f64], friction_angle: &[f64], out: &mut [f64]) -> BatchResult
pub fn batch_kernel() -> &'static str   // "scalar"
```

`BatchError::LengthMismatch { argument, expected, found }` is the length error. An element with an invalid input (NaN, infinity or out of range) gets NaN; the call returns the first such index and the error of the plain function. The work is in chunks of at most 64 elements; no memory is allocated.

Accuracy: each result has the same bits as the plain function (tests/batch.rs compares with `to_bits`).

Left out: SIMD kernels (parts 2 and 3) and measurements (part 4); see docs/benchmarks.md for the choice and the reasons.
