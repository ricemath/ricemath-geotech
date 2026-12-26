<!-- user-page -->
# pyrmathgeotech

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#vb)

Python interface of `ricemath-geotech`: formulas of soil mechanics (phase relations, seepage,
bearing capacity, earth pressure, settlement, slopes, piles, liquefaction). The Rust functions are
the reference; this package calls the same compiled code. It has no Python dependency.
All units are SI (m, kg, s, N, Pa, rad, K); an angle is in radians.

## Install

The wheel holds the C library of your platform. Install it with `pip install pyrmathgeotech`, or
from a checkout: build the C library (`cargo build --release -p ricemath-geotech-capi`) and run
`pip install ./python`. Python 3.10 or newer.

## A first call

```python
import pyrmathgeotech as g

print(g.void_ratio_from_porosity(0.25))
```
```output
0.3333333333333333
```

## The same call with an uncertainty

Give an `Uncertain(value, std_dev)` for an argument and the result is an `Uncertain`.

```python
from pyrmathgeotech import Uncertain

r = g.void_ratio_from_porosity(Uncertain(0.25, 0.01))
print(round(r.value, 6), round(r.std_dev, 6))
```
```output
0.333333 0.017778
```

## Settings

A number that a paper measured or chose is a setting with a citation. `g.settings` holds them; a
`Settings()` object is one set for one call (`settings=`).

```python
print(g.unit_weight_dry(2.65, 0.6))
s = g.Settings()
s.unit_weight_water = 9810.0
print(g.unit_weight_dry(2.65, 0.6, settings=s))
```
```output
16242.264062499999
16247.8125
```

The settings file is a `.yml` file with the section `geotech:`. Read it with `Settings.from_file(path)`
or set `RICEMATH_CONFIG=<path>`. A variable `RICEMATH_GEOTECH_<KEY>` or a line of a `.env` file
(`load_env_file`) overrides the file; an attribute set in the program overrides all.

```python
from pathlib import Path

Path("ricemath.yml").write_text("geotech:\n  unit_weight_water: 9810\n", encoding="utf-8")
s = g.Settings.from_file("ricemath.yml")
print(s.unit_weight_water)
```
```output
9810.0
```

### Which numbers were used

`describe()` gives, for each key, the value, the standard deviation, the unit, the citation and the
origin (`default`, `file <path>, line <n>`, `environment variable <NAME>` or `program`).
`describe(as_dict=True)` gives a dictionary. Use it in a paper to state the numbers.

```python
d = s.describe(as_dict=True)["unit_weight_water"]
print(d["value"], d["unit"], d["origin"])
```
```output
9810.0 N/m^3 file ricemath.yml, line 2
```

## Many values: the `_batch` calls

A `_batch` function takes columns: a list, an `array.array` or any object with the buffer protocol
(a NumPy array works; NumPy is no dependency). It gives an `array.array`.

```python
print(g.darcy_velocity_batch([1e-5, 2e-5], [0.5, 0.25]))
```
```output
array('d', [5e-06, 5e-06])
```

## How to read an error

An invalid input raises `CalculationError`; a wrong settings text raises `ConfigError`. Both have
`kind` (the name of the Rust error), `key` (the argument or the setting), `line` and `source`.
A `_batch` error also has `index`, the position of the first invalid element.

```python
try:
    g.void_ratio_from_porosity(1.5)
except g.CalculationError as e:
    print(e.kind, e.key)
try:
    g.void_ratio_from_porosity_batch([0.2, 1.5])
except g.CalculationError as e:
    print(e.kind, e.key, e.index)
```
```output
OutOfRange porosity
OutOfRange porosity 1
```

The same library is also available for C# (csharp/README.md) and JavaScript (wasm/js/README.md).

## Functions and units

<!-- functions -->
| Function | Arguments (SI) | Result unit |
| --- | --- | --- |
| `at_rest_coefficient` | phi, ocr | dimensionless |
| `base_pressure_max` | vertical, b, e | Pa |
| `base_pressure_min` | vertical, b, e | Pa |
| `bishop_simplified_slices` | slices, max_iterations, tolerance | dimensionless; as fellenius_slices |
| `centre_influence_factor` | l_over_b | m (no unit) |
| `circle_slices` | height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, n | lengths in m, gamma in N/m^3, c in Pa, angles in rad |
| `circular_load_stress` | q, z, a | q (Pa), z, a (m); result Pa |
| `circular_load_stress_at` | q, z, r, a | q (Pa), z, r, a (m); result Pa |
| `consolidation_time_factor` | cv, t, h_dr | cv (m^2/s), t (s), h_dr (m) |
| `corner_influence_factor` | l_over_b | m (no unit) |
| `coulomb_coefficients` | phi, delta, beta, theta | dimensionless |
| `coulomb_ka` | phi, delta, beta, theta | dimensionless |
| `coulomb_kp` | phi, delta, beta, theta | dimensionless |
| `critical_hydraulic_gradient` | specific_gravity, void_ratio | - |
| `cyclic_stress_ratio` | a_max_over_g, sigma_v, sigma_v_eff, r_d | dimensionless; stresses in Pa |
| `darcy_flow` | permeability, gradient, area | m^3/s |
| `darcy_seepage` | k, i, area, porosity | m/s, m^3/s |
| `darcy_velocity` | permeability, gradient | m/s |
| `degree_of_consolidation` | tv | tv (no unit) |
| `degree_of_consolidation_at_depth` | z_over_h, tv | z/H, tv (no unit) |
| `degree_of_consolidation_hand` | tv | tv (no unit) |
| `degree_of_saturation` | water_volume, void_volume | Vw, Vv (m^3) |
| `eccentricity` | b, resisting_moment, overturning_moment, vertical | m |
| `effective_footing` | b, l, e_b, e_l | m |
| `effective_vertical_stress` | total_stress, pore_pressure | Pa |
| `equivalent_permeability` | thickness, k | m, m/s |
| `exit_gradient_safety` | critical_gradient, exit_gradient | - |
| `fellenius_slices` | slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa |
| `general_bearing_capacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | Pa, N/m^3, m |
| `gross_factor_of_safety` | q_ult, q_applied | Pa |
| `groundwater_bearing_correction` | gamma, gamma_sat, df, b, dw | N/m^3, m, Pa |
| `hansen_bearing_capacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Pa, N/m^3, m, N, rad |
| `immediate_elastic_settlement` | q, b, es, nu, influence | q (Pa), b (m), es (Pa) |
| `infinite_slope_safety` | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa |
| `infinite_slope_safety_water` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless |
| `layered_vertical_stress` | thickness, unit_weight, water_depth, z | m, N/m^3, Pa |
| `line_load_stress` | load, x, z | load (N/m), x, z (m); result Pa |
| `liquefaction_safety` | crr75, msf, csr | dimensionless |
| `magnitude_scaling_factor` | m, n | dimensionless |
| `meyerhof_bearing_capacity` | c, q, gamma, b, l, df, phi, theta | Pa, N/m^3, m, rad |
| `mohr_coulomb_safety` | major_stress, minor_stress, cohesion, friction_angle | Pa, rad |
| `mohr_coulomb_shear_strength` | cohesion, effective_stress, friction_angle | Pa, rad |
| `mononobe_okabe_force` | phi, delta, beta, theta, kh, kv, gamma, h | N/m |
| `mononobe_okabe_ka` | phi, delta, beta, theta, kh, kv | dimensionless |
| `mononobe_okabe_kp` | phi, delta, beta, theta, kh, kv | dimensionless |
| `net_factor_of_safety` | q_ult, q_applied, q0 | Pa |
| `overturning_safety_factor` | resisting_moment, overturning_moment | dimensionless |
| `pile_allowable_load` | q_ult, fs | N |
| `pile_alpha_side` | alpha, cu, p, l | N; cu in Pa, p and l in m |
| `pile_alpha_transition` | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit |
| `pile_beta` | k, delta | dimensionless; delta in rad |
| `pile_beta_side` | beta, sigma_v_eff, p, l | N; sigma_v_eff in Pa, p and l in m |
| `pile_block_capacity` | b, l, z, side_shear, base_resistance | N; lengths in m, stresses in Pa |
| `pile_group_capacity` | n, single, efficiency, block | N |
| `pile_tip` | area, c, nc, sigma_v_eff, nq | N; area in m^2, stresses in Pa |
| `pile_total_capacity` | side, tip | N |
| `point_load_stress` | load, r, z | load (N), r, z (m); result Pa |
| `porosity_from_void_ratio` | void_ratio | n (-), e (-) |
| `porosity_from_volumes` | void_volume, total_volume | Vv, V (m^3) |
| `primary_consolidation_settlement` | h, e0, cc, cr, sigma0, d_sigma, pc | h (m), stresses (Pa) |
| `rankine_coefficients` | phi, beta | dimensionless |
| `rankine_ka` | phi, beta | dimensionless |
| `rankine_kp` | phi, beta | dimensionless |
| `rankine_lateral_force` | k, gamma, h, c, surcharge, active | Pa, N/m, m |
| `rankine_tension_crack_depth` | c, gamma, ka | m |
| `rectangular_corner_stress` | q, b, l, z | q (Pa), b, l, z (m); result Pa |
| `rectangular_load_stress` | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa |
| `relative_density` | e, e_max, e_min | e (-) |
| `relative_density_value` | void_ratio, e_max, e_min | see the docstring |
| `retaining_wall_stability` | forces, b, base_friction, adhesion, passive | N/m, N m/m, Pa |
| `saturation_from_water_content` | water_content, specific_gravity, void_ratio | all (-) |
| `secondary_compression_settlement` | c_alpha, e_p, h, t1, t2 | h (m), t1, t2 (same unit) |
| `seepage_velocity` | permeability, gradient, porosity | m/s |
| `sliding_safety_factor` | vertical, base_friction, adhesion, b, passive, horizontal | dimensionless |
| `strip_load_stress` | q, x, z, b | q (Pa), x, z, b (m); result Pa |
| `terzaghi_bearing_capacity` | c, q, gamma, b, phi, shape, local_shear, calibration | Pa, N/m^3, m, rad |
| `time_factor_from_degree` | u | u (no unit) |
| `unit_weight_buoyant` | specific_gravity, void_ratio | N/m^3 |
| `unit_weight_dry` | specific_gravity, void_ratio | N/m^3 |
| `unit_weight_moist` | specific_gravity, void_ratio, saturation | N/m^3 |
| `unit_weight_saturated` | specific_gravity, void_ratio | N/m^3 |
| `unit_weights` | gs, e, s | N/m^3 |
| `void_ratio_from_porosity` | porosity | e (-), n (-) |
| `void_ratio_from_volumes` | void_volume, solid_volume | Vv, Vs (m^3) |
| `water_content` | water_mass, solid_mass | mw, ms (kg) |

Batch forms (columns in, `array.array` out): `critical_hydraulic_gradient_batch`, `darcy_velocity_batch`, `effective_vertical_stress_batch`, `mohr_coulomb_shear_strength_batch`, `unit_weight_dry_batch`, `unit_weight_saturated_batch`, `void_ratio_from_porosity_batch`.
<!-- /functions -->

## Other languages

The same functions are in JavaScript and TypeScript (`wasm/js/README.md`), in Excel (Office.js) (`excel/README.md`), in Java (`java/README.md`), in Go (`go/README.md`), in Fortran (`fortran/README.md`), in Perl (`perl/README.md`) and in MATLAB / GNU Octave (`matlab/README.md`).

## Release notes

- 0.1.0: first version. Each function of the C library, the settings, the uncertain forms and the batch calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
