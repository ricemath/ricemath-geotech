# Types and functions

Later tasks add the functions of soil mechanics here. The types:

- `Error`: `OutOfRange { argument }` and `NotFinite { argument }`.
- `Measured<f64>`: a value and a standard deviation (`new`, `exact`, `value`, `std_dev`).
- `Uncertain<T>`: a result with its standard deviation and an optional `Warning`.
- `Propagated<T, N>` and `Budget<T>`: the results of the `_propagate` and `_budget` forms.
- `UncertainError`, `Unavailable` and `Field<T>`: errors and outputs that cannot give a standard deviation.
- `linear_from_log10` and `log10_from_linear`: change between a value in log10 (dex) and a linear value.

```rust
use ricemath_geotech::uncertain::{linear_from_log10, Measured};
let (value, low, high) = linear_from_log10(Measured::new(2.0, 0.1).unwrap());
assert!(low < value && value < high);
```

## Module `exact`

- `exact::fraction(num, den) -> Option<f64>`: the `f64` nearest to `num/den`; `None` when `den` is below 1 or a part is above 2^53 in size.

```rust
use ricemath_geotech::exact::fraction;
assert_eq!(fraction(1, 2), Some(0.5));
```

## Module `soil`: phase relations, effective stress, seepage and shear strength

This module computes the volumes and weights of the three phases of a soil (solids, water, air), the stresses
in a soil layer, the flow of water through it and the shear strength by the Mohr-Coulomb line. Engineers use
these numbers before every other calculation of soil mechanics. Units are SI (m, m^3, kg, N/m^3, Pa) and angles
are in radians. The unit weight of water is the setting `unit_weight_water` (9806.65 N/m^3).

Each function has the plain call, `name_with(settings, ...)` when it uses the setting, `name_u(...)` with a
`Measured` for each input, and `name_propagate(...)` with correlation and the gradient. The functions with a
slice input (`layered_vertical_stress`, `equivalent_permeability`) have the plain and `_with` forms only.

| Function | Result |
|---|---|
| `void_ratio_from_porosity`, `porosity_from_void_ratio`, `void_ratio_from_volumes`, `porosity_from_volumes` | e and n |
| `degree_of_saturation`, `water_content`, `saturation_from_water_content` | S, w, and S = w Gs/e (above 1 is an error) |
| `unit_weight_dry`, `_moist`, `_saturated`, `_buoyant`, `unit_weights` | N/m^3 |
| `relative_density` | value and a flag `outside_limits`; the value is not cut |
| `effective_vertical_stress`, `layered_vertical_stress` | Pa; total, pore and effective stress at a depth |
| `darcy_velocity`, `darcy_flow`, `seepage_velocity`, `darcy_seepage` | k i, k i A, k i/n |
| `equivalent_permeability` | along and across the layers |
| `critical_hydraulic_gradient`, `exit_gradient_safety` | (Gs - 1)/(1 + e), and the ratio to an exit gradient |
| `mohr_coulomb_shear_strength`, `mohr_coulomb_safety` | c + sigma' tan(phi), and the radius ratio |

`mohr_coulomb_safety` is the radius of the circle that touches the strength line, c cos(phi) + p sin(phi), over
the radius of the stress circle q, with p = (s1 + s3)/2 and q = (s1 - s3)/2. Below 1 the circle crosses the line.

Worked example (`cargo run --example soil`): Gs = 2.7 +/- 0.02 and e = 0.6 +/- 0.05 give a saturated unit weight
of 20226 +/- 348 N/m^3. With c = 10 +/- 2 kPa, sigma' = 100 +/- 5 kPa and phi = 30 degrees (0.5236 +/- 0.03 rad)
the shear strength is 67735 +/- 5323 Pa.

```rust
use ricemath_geotech::soil::{mohr_coulomb_shear_strength, unit_weight_saturated};
let gamma = unit_weight_saturated(2.7, 0.6).unwrap();
assert!((gamma - 20226.215625).abs() < 1e-6);
let tau = mohr_coulomb_shear_strength(10e3, 100e3, 30.0_f64.to_radians()).unwrap();
assert!((tau - 67735.026919).abs() < 1e-5);
```

When not to use this: for a site decision without samples and laboratory tests of that soil. The strength and the
unit weight of a real soil depend on its stress path, its structure and its history, and these formulas do not.
