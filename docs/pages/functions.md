# Types and functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

## In plain words

This library helps you calculate how soil carries loads and moves water.
Use its [soil mechanics](https://en.wikipedia.org/wiki/Soil_mechanics) functions to check foundations, walls and slopes.

**What you can do with it:**

- Find the stress carried by soil grains with [`effective_vertical_stress`](#soil).
- Find water flow through soil with [`darcy_flow`](#soil).
- Check a shallow foundation with [`meyerhof_bearing_capacity`](#bearing).
- Find the sideways force on a wall with [`rankine_lateral_force`](#wall).
- Estimate ground movement with [`primary_consolidation_settlement`](#settlement).
- Check a shallow slide with [`infinite_slope_safety`](#slope).
- Combine pile resistance with [`pile_total_capacity`](#pile).
- Screen earthquake demand with [`cyclic_stress_ratio`](#liquefaction).

**Who uses it:**

- Geotechnical engineers check how a footing loads the soil beneath it.
- Civil engineers check the forces that can slide or overturn a retaining wall.
- Engineering geologists screen a shallow slide using measured soil properties.
- Engineering teachers compare hand calculations with function results.

**Main topics:**

- [Soil mechanics](https://en.wikipedia.org/wiki/Soil_mechanics) relates soil volumes, weights, water and strength.
- [Bearing capacity](https://en.wikipedia.org/wiki/Bearing_capacity) describes the pressure ground can carry before failure.
- [Lateral earth pressure](https://en.wikipedia.org/wiki/Lateral_earth_pressure) describes how soil pushes sideways on a wall.
- [Consolidation](https://en.wikipedia.org/wiki/Consolidation_(soil)) describes compression as water leaves loaded soil.
- [Slope stability](https://en.wikipedia.org/wiki/Slope_stability) compares resistance with the forces that drive a slide.
- [Deep foundations](https://en.wikipedia.org/wiki/Deep_foundation) carry loads through piles to deeper ground.
- [Soil liquefaction](https://en.wikipedia.org/wiki/Soil_liquefaction) is a loss of soil strength as pore water pressure rises during shaking.

See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) for plain and measured calls in each package.

Choose the plain call first.
Use a measured-input form when you also need <abbr title="The spread assigned to a measured value or calculated result.">uncertainty</abbr>.

## Words to know

These links explain words; they are reading aids, not formula sources.

- [Soil phases](https://en.wikipedia.org/wiki/Soil_mechanics) are the solid grains, water and air that share the volume of soil.
- [Void ratio](https://en.wikipedia.org/wiki/Void_ratio) compares the volume between grains with the volume of solid grains.
- [Porosity](https://en.wikipedia.org/wiki/Porosity) is the fraction of the total volume between solid grains.
- [Degree of saturation](https://en.wikipedia.org/wiki/Water_content) is the fraction of the space between grains filled with water.
- [Water content](https://en.wikipedia.org/wiki/Water_content) compares the mass of water with the mass of dry soil.
- [Specific gravity](https://en.wikipedia.org/wiki/Relative_density) compares the density of a material with a reference density.
- [Unit weight](https://en.wikipedia.org/wiki/Specific_weight) is weight per unit volume.
- [Dry unit weight](https://en.wikipedia.org/wiki/Specific_weight) counts only the weight of solids in the total soil volume.
- [Saturated unit weight](https://en.wikipedia.org/wiki/Specific_weight) counts solids and water when water fills the space between grains.
- [Buoyant unit weight](https://en.wikipedia.org/wiki/Buoyancy) is the weight per volume remaining after water buoyancy is subtracted.
- [Relative density of sand](https://en.wikipedia.org/wiki/Void_ratio) places its void ratio between its loose and dense limits.
- [Stress](https://en.wikipedia.org/wiki/Stress_(mechanics)) is force per area inside a material.
- [Total stress](https://en.wikipedia.org/wiki/Effective_stress) includes both the stress carried by soil grains and pore water pressure.
- [Effective stress](https://en.wikipedia.org/wiki/Effective_stress) is the part of total stress carried by the soil skeleton.
- [Pore pressure](https://en.wikipedia.org/wiki/Pore_water_pressure) is the pressure of water between soil grains.
- [Seepage](https://en.wikipedia.org/wiki/Darcy%27s_law) is water flow through connected spaces in soil.
- [Permeability](https://en.wikipedia.org/wiki/Hydraulic_conductivity) describes how readily water flows through soil under a hydraulic gradient.
- [Hydraulic gradient](https://en.wikipedia.org/wiki/Hydraulic_head) is the change in water head per distance along a flow path.
- [Critical hydraulic gradient](https://en.wikipedia.org/wiki/Soil_liquefaction) is the upward gradient at which seepage removes the effective weight of soil.
- [Darcy velocity](https://en.wikipedia.org/wiki/Darcy%27s_law) is water flow per total cross-sectional area of soil.
- [Seepage velocity](https://en.wikipedia.org/wiki/Darcy%27s_law) is water flow per area available to water.
- [Shear strength](https://en.wikipedia.org/wiki/Shear_strength_(soil)) is the resistance of soil to sliding along a surface.
- [Undrained strength](https://en.wikipedia.org/wiki/Shear_strength_(soil)) is shear resistance when water cannot drain during loading.
- [Cohesion](https://en.wikipedia.org/wiki/Cohesion_(geology)) is the stress intercept of the soil strength line.
- [Friction angle](https://en.wikipedia.org/wiki/Shear_strength_(soil)) describes how shear resistance grows with effective normal stress.
- [Mohr-Coulomb line](https://en.wikipedia.org/wiki/Mohr%E2%80%93Coulomb_theory) relates shear strength to cohesion and effective normal stress.
- [Stress circle](https://en.wikipedia.org/wiki/Mohr%27s_circle) shows normal and shear stress on planes through a point.
- [Bearing capacity](https://en.wikipedia.org/wiki/Bearing_capacity) is the pressure ground can carry before failure.
- [Shallow footing](https://en.wikipedia.org/wiki/Shallow_foundation) is a foundation that spreads a load near the ground surface.
- [Surcharge](https://en.wikipedia.org/wiki/Lateral_earth_pressure) is an extra load applied at the soil surface.
- [Groundwater](https://en.wikipedia.org/wiki/Groundwater) is water below the ground surface in connected pores.
- [Eccentricity](https://en.wikipedia.org/wiki/Torque) here means the offset of a resultant load from the centre of a base.
- [Effective footing size](https://en.wikipedia.org/wiki/Bearing_capacity) is the reduced base size used to account for an offset load.
- [Factor of safety](https://en.wikipedia.org/wiki/Factor_of_safety) compares available resistance with demand.
- [Ultimate pressure](https://en.wikipedia.org/wiki/Bearing_capacity) is the pressure at the calculated failure limit.
- [Allowable load](https://en.wikipedia.org/wiki/Allowable_stress_design) is a load reduced from ultimate resistance using a safety factor.
- [Gross pressure](https://en.wikipedia.org/wiki/Bearing_capacity) includes the full pressure at foundation level.
- [Net pressure](https://en.wikipedia.org/wiki/Bearing_capacity) is the increase above the pressure present before loading.
- [Earth pressure coefficient](https://en.wikipedia.org/wiki/Lateral_earth_pressure) relates sideways soil pressure to vertical pressure.
- [Active earth pressure](https://en.wikipedia.org/wiki/Lateral_earth_pressure) is the pressure state reached as a wall moves away from the soil.
- [Passive earth pressure](https://en.wikipedia.org/wiki/Lateral_earth_pressure) is the pressure state reached as a wall pushes into the soil.
- [At-rest earth pressure](https://en.wikipedia.org/wiki/Lateral_earth_pressure) is the sideways pressure without lateral soil strain.
- [Gravity wall](https://en.wikipedia.org/wiki/Retaining_wall) uses its weight to resist the sideways soil load.
- [Seismic load](https://en.wikipedia.org/wiki/Seismic_loading) is a force caused by earthquake shaking.
- [Backfill](https://en.wikipedia.org/wiki/Retaining_wall) is the soil placed behind a wall.
- [Tension crack](https://en.wikipedia.org/wiki/Lateral_earth_pressure) is an opening where the pressure model would otherwise require soil tension.
- [Line of action](https://en.wikipedia.org/wiki/Line_of_action) is the line along which a force acts.
- [Overturning](https://en.wikipedia.org/wiki/Retaining_wall) is rotation of a wall about an edge of its base.
- [Sliding](https://en.wikipedia.org/wiki/Retaining_wall) is movement along the base when sideways forces exceed resistance.
- [Base pressure](https://en.wikipedia.org/wiki/Shallow_foundation) is the contact pressure between a foundation and the ground.
- [Consolidation](https://en.wikipedia.org/wiki/Consolidation_(soil)) is compression as water leaves loaded soil.
- [Primary settlement](https://en.wikipedia.org/wiki/Consolidation_(soil)) is ground movement caused by the dissipation of excess pore water pressure.
- [Preconsolidation pressure](https://en.wikipedia.org/wiki/Preconsolidation_pressure) is the largest past effective vertical stress inferred for a soil.
- [Overconsolidation ratio](https://en.wikipedia.org/wiki/Preconsolidation_pressure) compares preconsolidation pressure with current effective vertical stress.
- [Drainage path](https://en.wikipedia.org/wiki/Consolidation_(soil)) is the distance water must travel to a draining boundary.
- [Time factor](https://en.wikipedia.org/wiki/Consolidation_(soil)) combines time, drainage distance and the consolidation coefficient into a dimensionless input.
- [Degree of consolidation](https://en.wikipedia.org/wiki/Consolidation_(soil)) is the fraction of primary consolidation completed.
- [Elastic settlement](https://en.wikipedia.org/wiki/Elasticity_(physics)) is movement estimated by treating soil as an elastic material.
- [Compression index](https://en.wikipedia.org/wiki/Consolidation_(soil)) describes the change in void ratio with logarithmic stress during loading beyond the previous maximum.
- [Recompression index](https://en.wikipedia.org/wiki/Consolidation_(soil)) describes that change during reloading below the previous maximum stress.
- [Consolidation coefficient](https://en.wikipedia.org/wiki/Consolidation_(soil)) describes how quickly excess pore water pressure dissipates.
- [Elastic modulus](https://en.wikipedia.org/wiki/Young%27s_modulus) relates normal stress to elastic strain.
- [Poisson ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio) relates sideways strain to lengthwise strain under loading.
- [Influence factor](https://en.wikipedia.org/wiki/Elasticity_(physics)) accounts for load shape and position in a stress or settlement formula.
- [Secondary compression](https://en.wikipedia.org/wiki/Creep_(deformation)) is continuing compression after primary consolidation.
- [Infinite slope](https://en.wikipedia.org/wiki/Slope_stability) models a layer sliding on a plane parallel to a long uniform slope.
- [Slip surface](https://en.wikipedia.org/wiki/Slope_stability) is the surface along which a mass of soil may slide.
- [Method of slices](https://en.wikipedia.org/wiki/Method_of_slices) divides a possible sliding mass into slices for a force balance.
- [Convergence](https://en.wikipedia.org/wiki/Iterative_method) means that repeated calculation reaches the chosen stopping tolerance.
- [Pile](https://en.wikipedia.org/wiki/Deep_foundation) is a long foundation member that transfers load into deeper ground.
- [Axial capacity](https://en.wikipedia.org/wiki/Deep_foundation) is the load a pile can resist along its length.
- [Adhesion factor](https://en.wikipedia.org/wiki/Deep_foundation) scales undrained soil strength to estimate pile shaft resistance.
- [Shaft resistance](https://en.wikipedia.org/wiki/Deep_foundation) is the resistance along the side of a pile.
- [Tip resistance](https://en.wikipedia.org/wiki/Deep_foundation) is the resistance at the bottom of a pile.
- [Alpha method](https://en.wikipedia.org/wiki/Deep_foundation) estimates pile shaft resistance from undrained soil strength and an adhesion factor.
- [Beta method](https://en.wikipedia.org/wiki/Deep_foundation) estimates pile shaft resistance from effective vertical stress and a multiplier.
- [Pile group efficiency](https://en.wikipedia.org/wiki/Deep_foundation) compares group resistance with the sum for separate piles.
- [Cyclic stress ratio](https://en.wikipedia.org/wiki/Soil_liquefaction) compares earthquake shear stress demand with effective vertical stress.
- [Magnitude scaling factor](https://en.wikipedia.org/wiki/Soil_liquefaction) adjusts liquefaction resistance for earthquake magnitude.
- [Uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty) is the spread assigned to a measured value or calculated result.
- [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) measures the spread assigned to a value.
- [Correlation matrix](https://en.wikipedia.org/wiki/Correlation) lists the correlations between pairs of inputs.
- [Correlation](https://en.wikipedia.org/wiki/Correlation) describes how uncertain inputs vary together.
- [Gradient](https://en.wikipedia.org/wiki/Gradient) lists how an output changes with each input.
- [Derivative](https://en.wikipedia.org/wiki/Derivative) is the local rate at which one quantity changes with another.
- [Calibration](https://en.wikipedia.org/wiki/Calibration) sets model coefficients from reference information.
- [Intrinsic scatter](https://en.wikipedia.org/wiki/Statistical_dispersion) is variation in a fitted relation beyond the uncertainty of its inputs.
- [Logarithm and dex](https://en.wikipedia.org/wiki/Dex_(unit)) express a ratio on a base-ten logarithmic scale.
- [Radian](https://en.wikipedia.org/wiki/Radian) measures an angle by arc length divided by radius.
- [SI units](https://en.wikipedia.org/wiki/International_System_of_Units) are the shared units used here for length, mass, time and derived quantities.
- [Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic) stores a finite-precision approximation to a real number.
- [Fraction](https://en.wikipedia.org/wiki/Rational_number) expresses a number as one integer divided by another.
- [Batch call](https://en.wikipedia.org/wiki/Batch_processing) applies one function to several input rows.
- [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) applies one processor instruction to several values together.

## How the parts fit together

- **Soil inputs:** use [`void_ratio_from_porosity`](#soil) or its inverse to match the available measurements, then compute [`unit_weights`](#soil) and [`effective_vertical_stress`](#soil).
- **Water flow:** use [`equivalent_permeability`](#soil) for layers and select its along-layer or across-layer result, then [`darcy_flow`](#soil) for discharge or [`seepage_velocity`](#soil) for water speed; use [`exit_gradient_safety`](#soil) for an exit check.
- **Footings:** use [`groundwater_bearing_correction`](#bearing) and [`effective_footing`](#bearing) where needed, choose one bearing method, then call [`gross_factor_of_safety`](#bearing) or [`net_factor_of_safety`](#bearing).
- **Walls:** choose [`rankine_ka`](#wall) for its geometry or [`coulomb_ka`](#wall) for wall friction and tilt, then find the load and call [`retaining_wall_stability`](#wall); the earthquake case uses [`mononobe_okabe_force`](#wall).
- **Settlement:** pass a stress increase from [`rectangular_load_stress`](#settlement) or another load shape to [`primary_consolidation_settlement`](#settlement), alongside the initial stress from [`effective_vertical_stress`](#soil); use [`consolidation_time_factor`](#settlement) before [`degree_of_consolidation`](#settlement).
- **Slopes:** use [`infinite_slope_safety`](#slope) for a uniform shallow layer, or [`circle_slices`](#slope) before [`fellenius_slices`](#slope) or [`bishop_simplified_slices`](#slope) for a circular slip surface.
- **Piles:** combine [`pile_alpha_side`](#pile) or [`pile_beta_side`](#pile) with [`pile_tip`](#pile) through [`pile_total_capacity`](#pile), then call [`pile_allowable_load`](#pile).
- **Earthquakes:** use total and effective stress from [`layered_vertical_stress`](#soil) in [`cyclic_stress_ratio`](#liquefaction), then pass the demand and a separately supplied resistance to [`liquefaction_safety`](#liquefaction).
- **Call forms:** use a plain call for a single value, its `_u` form for standard deviations, its `_propagate` form for correlation and derivatives, or a listed [batch call](#batch) for many rows.

![Call paths from soil properties to footing, wall, slope, pile and liquefaction checks](../images/geotech-call-map.svg)

![A footing loads soil while a pile transfers load through its shaft and tip; illustration, not to scale](../images/geotech-foundations.svg)

<a id="types"></a>

The functions of soil mechanics are listed here by module. Python, JavaScript, Fortran and COBOL have the same functions
(`python/README.md`, `wasm/js/README.md`, `fortran/README.md`, `cobol/README.md`).

The [COBOL CALL forms](../../cobol/README.md#explicit-settings-and-batch-calls) give argument order,
storage types and passing modes for explicit settings and batch calls, including the measured
`cyclic_stress_ratio_with_u` wrapper. Batch arrays and their result storage belong to the caller.

The types:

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

<a id="exact"></a>

## Module `exact`

- `exact::fraction(num, den) -> Option<f64>`: the `f64` nearest to `num/den`; `None` when `den` is below 1 or a part is above 2^53 in size.

```rust
use ricemath_geotech::exact::fraction;
assert_eq!(fraction(1, 2), Some(0.5));
```

**How it fits:** Use [`exact::fraction`](#exact) to prepare a [rational number](https://en.wikipedia.org/wiki/Rational_number) for a plain call such as [`unit_weight_saturated`](#soil). Use [`Measured::exact`](#types) when that input has no assigned standard deviation.

<a id="soil"></a>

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

**How it fits:** Feed [`effective_vertical_stress`](#soil) into [`mohr_coulomb_shear_strength`](#soil) for the [Mohr-Coulomb method](https://en.wikipedia.org/wiki/Mohr%E2%80%93Coulomb_theory). Use the unit weights and stresses before the [footing](#bearing), [settlement](#settlement), [pile](#pile) or [liquefaction](#liquefaction) checks. Use [`darcy_flow`](#soil) for total flow and [`seepage_velocity`](#soil) for water speed under [Darcy’s law](https://en.wikipedia.org/wiki/Darcy%27s_law).

<a id="bearing"></a>

## Module `bearing`: bearing capacity of shallow foundations

This module computes the ultimate bearing capacity of a shallow footing by the methods of Terzaghi, Meyerhof and
Brinch Hansen, and the groundwater correction, the effective footing size and the factor of safety. Engineers who
check a footing by hand and students need it. Each answer is `Bearing`: `q_ult`, the three terms, the three N
values and the three products of the factors. The factors of one method are never used with another. Units are SI
(Pa, N/m^3, m, N) and angles are in radians.

| Function | What it does | Range |
|---|---|---|
| `terzaghi_bearing_capacity(c, q, gamma, b, phi, shape, local_shear)` | Terzaghi (1943), Table 5-5 shapes, Ng from the set `ufc_table_5_2`; `_with` uses `local_shear_fraction`; `_table` takes a set | `0 <= phi < pi/2`; the table covers 0 to 50 degrees |
| `meyerhof_bearing_capacity(c, q, gamma, b, l, df, phi, theta)` | Meyerhof (1963), Table 5-6; `theta` is the load inclination | `0 < b <= l`; `theta <= phi` |
| `hansen_bearing_capacity(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta)` | Brinch Hansen (1970), Tables 5-7 and 5-8, with base tilt `eta` and ground slope `beta`; the horizontal load acts along `b` | `l = f64::INFINITY` is a strip (loads per metre) |
| `general_bearing_capacity(c, q, gamma, b, nc, nq, ng, pc, pq, pg)` | the general form for a method that is not in the library | all at least 0 |
| `groundwater_bearing_correction(gamma, gamma_sat, df, b, dw)` | surcharge and unit weight for the width term; `_with` takes the unit weight of water | `gamma_sat` above the unit weight of water |
| `effective_footing(b, l, e_b, e_l)` | `B - 2 e_b` and `L - 2 e_l` | the result above 0 |
| `gross_factor_of_safety(q_ult, q_applied)`, `net_factor_of_safety(q_ult, q_applied, q0)` | factor of safety with the gross and the net pressure | `q_applied` above 0 (above `q0`) |

Each function returns `Result<_, Error>` (`OutOfRange` names the argument; `NotFinite` for a result that is not
finite). Each has a `_u` form (one `Measured` per input; the result is `q_ult` or the one output) and a
`_propagate` form (correlation matrix, exact gradient). The Terzaghi forms include the standard deviation of
`local_shear_fraction`; the groundwater forms include that of `unit_weight_water`. The `_u` form of the Terzaghi
function warns `outside_calibration` for a friction angle above 50 degrees. A strip is `l = f64::INFINITY` in the
Meyerhof and Hansen functions. Meyerhof with `theta > 0` uses no shape factor (note A of Table 5-6). Hansen with
`phi = 0` uses the additive factor of Eq. 5-21; `df = 0` gives no depth factor. For a load along `l` give `b` and
`l` swapped.

Worked example (`examples/bearing.rs`): a strip footing, B = 2 m, Df = 1 m, phi = 32 degrees, c = 0,
q = 18 kPa, gamma = 18 kN/m^3.

```rust
use ricemath_geotech::bearing::{meyerhof_bearing_capacity, meyerhof_bearing_capacity_u};
use ricemath_geotech::uncertain::Measured;
let phi = 32.0_f64.to_radians();
let plain = meyerhof_bearing_capacity(0.0, 18.0e3, 18.0e3, 2.0, f64::INFINITY, 1.0, phi, 0.0).unwrap();
assert!((plain.q_ult - 886_974.0).abs() < 1.0);
let x = |v, s| Measured::new(v, s).unwrap();
let u = meyerhof_bearing_capacity_u(
    x(0.0, 0.0), x(18.0e3, 1.0e3), x(18.0e3, 0.5e3), x(2.0, 0.02), Measured::exact(f64::INFINITY),
    x(1.0, 0.05), x(phi, 0.5_f64.to_radians()), x(0.0, 0.0)).unwrap();
assert!((u.std_dev - 70_515.0).abs() < 1.0); // 887 kPa +/- 71 kPa
```

The same footing gives 1017 kPa (Terzaghi) and 849 kPa (Hansen): the methods differ by more than the
uncertainty of the inputs above, so state the method with the result. The numbers are ultimate values, not
allowable pressures.

When not to use this: layered soil, slopes near the footing, or a foundation design without a site investigation
and a settlement check.

**How it fits:** Start with [soil unit weights](#soil), then use [`groundwater_bearing_correction`](#bearing) and [`effective_footing`](#bearing) when their conditions apply. Choose one [bearing capacity method](https://en.wikipedia.org/wiki/Bearing_capacity) before [`gross_factor_of_safety`](#bearing) or [`net_factor_of_safety`](#bearing). Follow the capacity check with a [settlement check](#settlement).

<a id="wall"></a>

## Module `wall`: earth pressure and retaining walls

This module gives the earth pressure coefficients (Rankine, Coulomb, at rest and Mononobe-Okabe), the lateral force of
a soil layer on a vertical wall, and the stability of a gravity wall against overturning and sliding with the
pressure under its base. A student or an engineer uses it for a first size of a wall or a check by hand. Units are
SI and angles are in radians. No function of this module uses a setting.

| Functions | Result |
|---|---|
| `rankine_ka`, `rankine_kp`, `rankine_coefficients` | Ka and Kp for the friction angle `phi` and the backfill slope `beta` (`beta` not above `phi`) |
| `rankine_tension_crack_depth` | 2 c/(gamma sqrt(Ka)), m |
| `rankine_lateral_force` | pressure at top and bottom, force and height of its line of action; for an active case with cohesion the tension zone kept and left out |
| `coulomb_ka`, `coulomb_kp`, `coulomb_coefficients` | Coulomb coefficients; `theta` is the angle of the back of the wall from the vertical, positive in the sense of Eq. 4-15 (the top of the back leans away from the fill; see the expansion note) |
| `at_rest_coefficient` | K0 = (1 - sin phi) OCR^(sin phi) |
| `mononobe_okabe_ka`, `mononobe_okabe_kp`, `mononobe_okabe_force` | seismic coefficients (Eq. 4-15) and the force 0.5 gamma H^2 (1 - kv) K; the manual calls this procedure very basic |
| `overturning_safety_factor`, `sliding_safety_factor`, `eccentricity`, `base_pressure_max`, `base_pressure_min` | the parts of the stability check |
| `retaining_wall_stability` | all parts for a list of forces (plain call only) |

Every scalar function has the forms `_u` and `_propagate` (exact derivatives). `rankine_lateral_force_u` and
`rankine_lateral_force_propagate` take the result to differentiate (`LateralOutput`). `rankine_coefficients`,
`coulomb_coefficients` and `retaining_wall_stability` have the plain call only; use the forms of their parts.
`mononobe_okabe_ka` returns the error `phi-beta-psi` when `phi - beta - psi` is below 0 (no equilibrium).
The Coulomb and Mononobe-Okabe passive coefficients are too large when `delta` is above `phi/2`.
The base pressure is `(V/B)(1 + 6e/B)` for `|e| <= B/6` and `2V/(3(B/2 - e))` for a larger `e` (partial contact);
the two forms agree at `e = B/6`.

Worked example (`cargo run --example wall`): sand with phi = 32 degrees (0.5585 +/- 0.03 rad) and a level fill give
Ka = 0.3073 +/- 0.0217. For gamma = 18 kN/m^3 and a 4 m wall the force is 44245 N/m at 1.333 m above the base. With a
vertical load of 150 kN/m at 1.4 m from the toe on a base of 2.8 m and a base friction angle of 0.5 rad, the safety
factors are 3.56 (overturning) and 1.85 (sliding), e = 0.393 m and the largest base pressure is 98720 Pa.

```rust
use ricemath_geotech::wall::{at_rest_coefficient, coulomb_ka, rankine_ka};
let phi = 30.0_f64.to_radians();
assert!((rankine_ka(phi, 0.0).unwrap() - 1.0 / 3.0).abs() < 1e-12);
assert!((coulomb_ka(phi, 0.0, 0.0, 0.0).unwrap() - 1.0 / 3.0).abs() < 1e-12);
assert!((at_rest_coefficient(phi, 4.0).unwrap() - 1.0).abs() < 1e-12);
```

When not to use this: a wall that people depend on, water behind the wall, or anchored walls. Use the full manual.

**How it fits:** Use [`rankine_ka`](#wall) before [`rankine_lateral_force`](#wall), then give the resulting force and its height to [`retaining_wall_stability`](#wall). Choose [`coulomb_ka`](#wall) instead when the [earth pressure method](https://en.wikipedia.org/wiki/Lateral_earth_pressure) must include wall friction or tilt. Use [`mononobe_okabe_force`](#wall) for the earthquake load case.

<a id="settlement"></a>

## Module `settlement`: stress under loads, consolidation and settlement

This module computes how much a load adds to the stress in the ground, how fast a clay layer consolidates under it
and how far the ground settles. A person who checks a footing or an embankment by hand needs it. No function uses a
setting, so no function has a `_with` form: each has the plain call, `_u` and `_propagate` (exact derivatives).

| Function | What it computes |
|---|---|
| `point_load_stress(load, r, z)`, `line_load_stress(load, x, z)` | Boussinesq stress under a point load and a line load, Pa |
| `strip_load_stress(q, x, z, b)` | stress at the horizontal distance `x` from the centre line of a strip of width `b` |
| `circular_load_stress(q, z, a)`, `circular_load_stress_at(q, z, r, a)` | stress under the centre of a circle, and at the distance `r` from the centre (an integral over the angle, error below 1e-11 q for `z >= 0.02 a`) |
| `rectangular_corner_stress(q, b, l, z)`, `rectangular_load_stress(q, b, l, x, y, z)` | Newmark's corner stress (`I` below 0.25), and the stress at any point by four signed corners |
| `primary_consolidation_settlement(h, e0, cc, cr, sigma0, d_sigma, pc)` | the part below and the part above the preconsolidation pressure; `pc` below `sigma0` is an error |
| `consolidation_time_factor(cv, t, h_dr)` | `T = cv t / h_dr^2` |
| `degree_of_consolidation(tv)`, `time_factor_from_degree(u)`, `degree_of_consolidation_at_depth(z_over_h, tv)` | Terzaghi's series (resummed for `T < 0.2`, so all digits hold), its inverse and the value at a depth (`z/H` from 0 to 2) |
| `degree_of_consolidation_hand(tv)` | the two short hand forms; the largest difference from the series is in the expansion note |
| `immediate_elastic_settlement(q, b, es, nu, influence)`, `corner_influence_factor(l_over_b)`, `centre_influence_factor(l_over_b)` | `q B (1 - nu^2) I / Es`, and the factor `I` of a flexible rectangle on a deep layer |
| `secondary_compression_settlement(c_alpha, e_p, h, t1, t2)` | `Ca H/(1 + ep) log10(t2/t1)` |

Rectangles: the load covers `0 <= X <= b`, `0 <= Y <= l`; the point `(x, y)` is in the same frame and may be outside.
`primary_consolidation_settlement_u` gives the warning `near_limit` (input `d_sigma`) when `sigma0 + d_sigma` is
within two standard deviations of `pc`: the value is continuous there and the slope changes, so the larger
standard deviation of the two sides is used. `degree_of_consolidation_hand_u` gives `Unavailable` near its change of
form (the value has a step there). A derivative that is not finite (`degree_of_consolidation` at `tv = 0`) gives
`Unavailable` in the `_u` and `_propagate` forms.

Worked example (`cargo run --example settlement`): a 150 kPa load on a 2 m square footing adds 26 841 Pa at 3 m
under its centre. For a 4 m clay layer with e0 = 0.8 +/- 0.05, Cc = 0.3 +/- 0.03, Cr = 0.05 +/- 0.01,
sigma0 = 60 kPa, pc = 80 +/- 8 kPa and a stress increase with a 10 % standard deviation, the primary settlement is
0.0376 +/- 0.0260 m (with the warning `near_limit: d_sigma`, because the final stress is near `pc`). The time factor
for 90 % consolidation is 0.8481.

```rust
use ricemath_geotech::settlement::{circular_load_stress, rectangular_corner_stress};
assert!((rectangular_corner_stress(1.0, 1.0, 1.0, 1.0).unwrap() - 0.17522148257).abs() < 1e-10);
assert!((circular_load_stress(1.0, 1.0, 1.0).unwrap() - 0.646446609407).abs() < 1e-10);
```

When not to use this: soft or layered ground where strains are large, or loads that change fast. Use field data.

**How it fits:** Combine initial stress from [`effective_vertical_stress`](#soil) with added stress from a load function such as [`rectangular_load_stress`](#settlement) before [`primary_consolidation_settlement`](#settlement). For the [consolidation method](https://en.wikipedia.org/wiki/Consolidation_(soil)), call [`consolidation_time_factor`](#settlement) before [`degree_of_consolidation`](#settlement), or use [`time_factor_from_degree`](#settlement) to work back from a target degree. Use [`degree_of_consolidation_hand`](#settlement) in place of the series only when its documented approximation suits the calculation.

<a id="slope"></a>

## Slopes (module `slope`)

This module gives the safety factor of an infinite slope: a soil layer of constant depth over a plane that is parallel to the ground. It is for students and engineers who check a shallow slide by hand. The water version covers a water table at a part `m` of the depth with seepage along the slope.

Worked example: a slope of 20 degrees, a slip plane 5 m deep, unit weight 18 kN/m^3, c = 5 kPa and phi = 30 degrees (dry) give F = 1.7591. With standard deviations of 0.02 rad for the slope angle, 1 kPa for c and 0.03 rad for phi, the result is 1.759 +/- 0.157.

```rust
use ricemath_geotech::slope::infinite_slope_safety;
let f = infinite_slope_safety(20.0_f64.to_radians(), 5.0, 18e3, 5e3, 30.0_f64.to_radians()).unwrap();
assert!((f - 1.7591150307).abs() < 1e-9);
```

Functions: `infinite_slope_safety(beta, h, gamma, c, phi)` and `infinite_slope_safety_water(beta, h, gamma, gamma_sat, gamma_w, c, phi, m)`, each with the forms `_u` and `_propagate`. Neither uses a setting.

Slices: `fellenius_slices(slices)` (ordinary method), `bishop_simplified_slices(slices, max_iterations, tolerance)` (iteration; the outcome has `factor`, `iterations`, `converged` and `low_m_a`, a flag for `m_a` below 0.2) and the helper `circle_slices(...)`, which cuts a circle under a straight slope into slices in a caller buffer (`&mut [Slice]`; the weight uses the ground height at the middle of each slice). A `Slice` has `weight`, `width`, `alpha`, `u`, `c` and `phi`. The forms `_u` and `_propagate` take a standard deviation and, for `_propagate`, a gradient buffer for each slice. One slice with `u = 0` and `c = 0` gives `tan(phi)/tan(alpha)` in both methods. Example: a 5 m high slope of 35 degrees, a circle of radius 9.5 m with centre (3, 9) m, 12 slices, 18 kN/m^3, c = 5 kPa, phi = 25 degrees and `ru = 0.2` give F = 3.69 (ordinary) and 3.86 (Bishop); with 5 % on c and 0.03 rad on phi for each slice, the standard deviation comes from `bishop_simplified_slices_u`.

When not to use this: a slope, pile or earthquake decision for a real site; use a site investigation and the applicable code.

**How it fits:** Use [soil strength and unit weights](#soil) in [`infinite_slope_safety`](#slope), or use [`infinite_slope_safety_water`](#slope) for the stated water-table case. For a circular slip surface, call [`circle_slices`](#slope) before [`fellenius_slices`](#slope) or [`bishop_simplified_slices`](#slope), which are alternatives in the [method of slices](https://en.wikipedia.org/wiki/Method_of_slices). Check the iterative result’s convergence flag before using its factor.

<a id="pile"></a>

## Piles (module `pile`)

This module gives the axial capacity of one pile and of a pile group from the definitions in UFC 3-220-20, chapter 6: side resistance by the alpha method (clay) and the beta method (effective stress), tip resistance, the sum, the allowable load and the group capacity. It is for students and engineers who check a pile by hand. The empirical factors (`alpha`, `beta`, `Nc`, `Nq`, the group efficiency, the factor of safety) are arguments with no default.

Worked example: a pile of perimeter 1.2 m and length 10 m in clay with cu = 50 kPa, alpha = 0.6 (standard deviation 0.1) and a tip area of 0.1 m^2 with Nc = 9 (cu has a standard deviation of 8 kPa) has a nominal capacity of 0.6 x 50 kPa x 1.2 x 10 + 0.1 x 9 x 50 kPa = 405 kN; the standard deviation is 88 kN (linear propagation, with cu shared by both terms).

```rust
use ricemath_geotech::pile::{pile_alpha_side, pile_tip, pile_total_capacity};
let side = pile_alpha_side(0.6, 50e3, 1.2, 10.0).unwrap();
let tip = pile_tip(0.1, 50e3, 9.0, 0.0, 0.0).unwrap();
assert_eq!(pile_total_capacity(&[side], tip).unwrap(), 405e3);
```

Functions, each with the forms `_u` and `_propagate`: `pile_alpha_side(alpha, cu, p, l)`, `pile_beta(k, delta)`, `pile_beta_side(beta, sigma_v_eff, p, l)`, `pile_tip(area, c, nc, sigma_v_eff, nq)`, `pile_allowable_load(q_ult, fs)`, `pile_alpha_transition(su, pa, coefficient, exponent)` (Eq. 6-9; the manual prints 0.28 and -0.44), `pile_block_capacity(b, l, z, side_shear, base_resistance)` and `pile_group_capacity(n, single, efficiency, block)` (Eq. 6-37). `pile_total_capacity(side, tip)` adds layers (plain only). Layers are caller slices: call the side function for each layer. No function uses a setting. The group efficiency comes from Table 6-26 as an argument; no formula from the spacing is built.

When not to use this: a slope, pile or earthquake decision for a real site; use a site investigation and the applicable code.

**How it fits:** Choose [`pile_alpha_side`](#pile) for the clay adhesion method, or call [`pile_beta`](#pile) before [`pile_beta_side`](#pile) for the effective-stress method of [pile resistance](https://en.wikipedia.org/wiki/Deep_foundation). Add the shaft results and [`pile_tip`](#pile) through [`pile_total_capacity`](#pile), then reduce the result with [`pile_allowable_load`](#pile). The effective-stress route can use [`effective_vertical_stress`](#soil).

<a id="liquefaction"></a>

## Liquefaction (module `liquefaction`)

These functions give a first check of the liquefaction of a level sand layer in an earthquake: the cyclic stress
ratio that the earthquake demands, the factor that scales the resistance to the magnitude, and the factor of safety.
A geotechnical engineer who screens a site needs them.

Functions, each with the forms `_u` and `_propagate`: `cyclic_stress_ratio(a_max_over_g, sigma_v, sigma_v_eff, r_d)` = f (a/g) (sigma_v/sigma_v') r_d (NIST GCR 99-777 Eq. 2.1; `cyclic_stress_ratio_with` and `cyclic_stress_ratio_with_u` take the setting `equivalent_stress_fraction`, default 0.65), `magnitude_scaling_factor(m, n)` = (M/7.5)^n (Eq. 2.13; `magnitude_scaling_factor_set(m, &MsfSet::NCEER_LOWER)` with n = -2.56, or `MsfSet::NCEER_UPPER` with n = -3.3 for M at or below 7.5) and `liquefaction_safety(crr75, msf, csr)` = CRR7.5 MSF / CSR. Units: stresses in Pa; the other values have no unit. `r_d` is an argument. The clean-sand curve of CRR7.5 against (N1)60 is not built: the caller gives `crr75`.

Example with uncertainty: a_max/g = 0.25 (sd 0.03), sigma_v = 120 kPa, sigma_v' = 70 kPa (sd 5 kPa), r_d = 0.7 (sd 0.04):

```rust
use ricemath_geotech::{liquefaction::cyclic_stress_ratio_u, uncertain::Measured};
let csr = cyclic_stress_ratio_u(
    Measured::new(0.25, 0.03).unwrap(), Measured::exact(120e3),
    Measured::new(70e3, 5e3).unwrap(), Measured::new(0.7, 0.04).unwrap()).unwrap();
// csr.value is 0.195 with a standard deviation of about 0.03
```

When not to use this: a slope, pile or earthquake decision for a real site; use a site investigation and the applicable code.

**How it fits:** Use [`layered_vertical_stress`](#soil) to supply the stresses for [`cyclic_stress_ratio`](#liquefaction). Combine that demand, [`magnitude_scaling_factor`](#liquefaction) and resistance supplied by the caller in [`liquefaction_safety`](#liquefaction) for a [liquefaction screening calculation](https://en.wikipedia.org/wiki/Soil_liquefaction). The demand function does not determine the soil resistance.

<a id="batch"></a>

## Batch calls

Module `batch`: one slice for each input and a result slice of the caller, all of the same length (else `BatchError::LengthMismatch`). The result for each element has the same bits as the plain function. An element with an invalid input gets NaN; the call returns `Ok(Some(ElementError { index, error }))` for the first such element. No memory is allocated. Calls: `void_ratio_from_porosity_batch`, `effective_vertical_stress_batch`, `darcy_velocity_batch`, `critical_hydraulic_gradient_batch`, `unit_weight_dry_batch`, `unit_weight_saturated_batch` (these two take `&Settings` first) and `mohr_coulomb_shear_strength_batch`. `batch_kernel()` returns `"scalar"`.

```rust
use ricemath_geotech::batch::darcy_velocity_batch;
let mut out = [0.0; 2];
darcy_velocity_batch(&[1e-5, 2e-5], &[0.5, 0.25], &mut out).unwrap();
```

**How it fits:** Use [`darcy_velocity_batch`](#batch) in place of repeated [`darcy_velocity`](#soil) calls when inputs are rows of a table. Prepare equal-length input and output slices before this [batch operation](https://en.wikipedia.org/wiki/Batch_processing); check the returned element error and inspect the output slice for invalid values.

## Excel (Office.js)

Each function above is an Excel function `RICEMATH.GEOTECH.<NAME IN CAPITALS>` (package `excel/`). The ending `_U`
takes a standard deviation for each input and gives value, std_dev and note in one row; `_PROPAGATE` and `_BATCH`
take ranges. The list with inputs, units and results is in `excel/README.md`.

## Other languages

The same functions are in Python (`python/README.md`), JavaScript (`wasm/js/README.md`), Excel (`excel/README.md`), Java (`java/README.md`) Perl (`perl/README.md`) and Ada (`ada/README.md`).
The Ada library has the modules `soil`, `bearing`, `slope`, `pile`, `liquefaction`, `settlement` and `wall` with the plain, `_with` (where a setting is used), `_table`, `_u` and `_propagate` forms (the `settlement` and `wall` modules have no `_with` or `_table` form); the other modules are open. The soil batch procedures are listed below; use a loop for other array calls.
Ada also provides the seven soil batch procedures `Void_Ratio_From_Porosity_Batch`,
`Effective_Vertical_Stress_Batch`, `Darcy_Velocity_Batch`, `Critical_Hydraulic_Gradient_Batch`,
`Unit_Weight_Dry_Batch`, `Unit_Weight_Saturated_Batch` and `Mohr_Coulomb_Shear_Strength_Batch`.
They write caller-supplied arrays and stop at the first scalar error. See `ada/README.md` for their
array indexing and settings arguments.

The Perl package has the functions with plain number inputs; its page lists them with their units.

## C#

Each function above is a method of the static class `Geotech` in csharp/ with the name in PascalCase
(`void_ratio_from_porosity` is `VoidRatioFromPorosity`). The `_u`, `_propagate`, `_batch` and `_with` forms have
the suffixes `U`, `Propagate`, `Batch` and `With`. See csharp/README.md.

## Java

The package `com.ricemath.geotech` (`java/`) has each function above as a static method of `Geotech`, with the Rust name
in camel case (`void_ratio_from_porosity` is `voidRatioFromPorosity`). The `_with` form is the method with a `Settings`
argument, `_u` is `...U`, `_propagate` is `...Propagate` and `_batch` is `...Batch`. See `java/README.md`.

Go: the soil, bearing, wall, settlement, slope, pile and liquefaction functions with the plain, `With`, `U` and `Propagate` forms are in `go/` (see `go/README.md`; the wall functions have the plain, `U` and `Propagate` forms, and `RankineLateralForceU` takes the result to give as its first argument). There is no `Batch` form in Go: use a loop.

## MATLAB and GNU Octave

The package `ricemath.geotech` (matlab/) has the plain, settings, `_u` and `_propagate` forms of the functions whose
inputs are plain numbers, with the Rust names: `ricemath.geotech.<name>(...)`. Arrays work element by element; two
outputs give the uncertain result. The functions with an array, text or record input or result are not in it yet. See
matlab/README.md.

Excel XLL: each function of this page is also a worksheet function `RICEMATH.GEOTECH.<NAME>` of the add-in in `excel-xll/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The XLL batch forms `CRITICAL_HYDRAULIC_GRADIENT_BATCH`, `DARCY_VELOCITY_BATCH`,
`EFFECTIVE_VERTICAL_STRESS_BATCH`, `MOHR_COULOMB_SHEAR_STRENGTH_BATCH`, `UNIT_WEIGHT_DRY_BATCH`,
`UNIT_WEIGHT_SATURATED_BATCH` and `VOID_RATIO_FROM_POROSITY_BATCH` take equal-length ranges and
return a column of results. An invalid element gives an error for the whole call.
See `excel-xll/README.md` for the range limits and optional settings.
