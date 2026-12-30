<!-- user-page -->
# PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

The package `ricemath/geotech` lets a PHP program call the geotechnical functions of this library. It is a thin
layer over the C library with the FFI extension of PHP. It needs PHP 8.2 or later and `ext-ffi`. It has no other
package.

## Install

The package is not on Packagist. Copy the folder `php/` into your project and build the C library with cargo:

```sh
cargo build --release -p ricemath-geotech-capi
```

Then use a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{ "type": "path", "url": "php" }],
    "require": { "ricemath/geotech": "*@dev" }
}
```

Without Composer, use `require 'php/src/autoload.php';`.

The package looks for the C library in this order: the file named by the environment variable
`RICEMATH_GEOTECH_LIB`, then the folder `php/lib/`, then the search of the system. When it finds no library, it
throws an exception that names each place it tried.

PHP must allow FFI. In the command line, start PHP with `php -d ffi.enable=1`. In a web server, the default
value `ffi.enable=preload` allows FFI only in a preloaded script. Set `ffi.enable=1` in `php.ini` for a trusted
server, or put `require 'php/src/autoload.php';` in the script of `opcache.preload` and keep the default value.
Then each request can use the classes without a new load.

## A first example

The class `Geotech` has one static method for each function. A result with more than one number is a readonly
object with named fields. A function with an uncertain form has a method with the end `U`: it takes `Measured`
objects and gives an `Uncertain` object.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Geotech\Geotech;
use RiceMath\Geotech\GeotechException;
use RiceMath\Geotech\Measured;

$v = Geotech::darcyVelocity(1.0e-5, 0.5);
printf("velocity %.3e m/s\n", $v);

$u = Geotech::darcyVelocityU(new Measured(1.0e-5, 1.0e-6), new Measured(0.5, 0.05));
printf("velocity %.3e +- %.3e m/s\n", $u->value, $u->stdDev);

$p = Geotech::voidRatioFromPorosityPropagate([0.4], [0.02]);
printf("gradient %.4f\n", $p->gradient[0]);

$all = Geotech::voidRatioFromPorosityBatch([0.2, 0.4]);
printf("batch %.4f %.4f\n", $all[0], $all[1]);

try {
    Geotech::voidRatioFromPorosity(1.5);
} catch (GeotechException $e) {
    printf("error %s in %s\n", $e->kind->name, $e->argument);
}
```

```text
velocity 5.000e-6 m/s
velocity 5.000e-6 +- 7.071e-7 m/s
gradient 2.7778
batch 0.2500 0.6667
error OutOfRange in porosity
```

## How to read an error

An invalid input throws `GeotechException`. It has these fields: `kind` is a value of the enum `ErrorKind`
(`OutOfRange`, `NotFinite`, `BadStdDev`, `BadCorrelation`, `Length` and others), `argument` is the name of the
invalid argument, `reason` is a short text, and `textLine`, `start` and `end` give the place in a settings text. A
batch call has `badIndex`, the index of the first invalid element. A result is never a wrong number: the call
throws and gives no value. When the library file is not found, `kind` is `LibraryNotFound`.

## How to read a result with a standard deviation

A method with the end `U` takes a `Measured($value, $stdDev)` for each input. A `Measured` with no standard
deviation is an exact number. It gives an `Uncertain` with `value`, `stdDev`, `warning` and `warningInput`. A
warning is `null`, `NearLimit` or `OutsideCalibration`; `warningInput` names the input that causes it.

A method with the end `Propagate` takes the list `$values`, the list `$stdDevs` and a correlation matrix (a list
of rows, or `null` for inputs that do not depend on each other). It gives a `Propagated` object: `result` is an
`Uncertain` and `gradient` is the derivative of the result with respect to each input.

A method with the end `Batch` takes one list of numbers for each input and gives a list of results. When one
element is invalid, it throws and `badIndex` is the index of that element.

## Functions

The words of each function are in `docs/pages/functions.md`. The method names are the Rust names in camel case.
The inputs are in SI units. A function that has no PHP method is in the file `php/not-in-this-package.tsv` with
the reason: the settings object and the functions that need it are not in this package yet.

<!-- functions -->
| Function | Inputs | Unit of the result | PHP methods |
| --- | --- | --- | --- |
| `settings_size` | see docs/pages/functions.md | see docs/pages/functions.md | not in this package |
| `settings_align` | see docs/pages/functions.md | see docs/pages/functions.md | not in this package |
| `settings_default` | see docs/pages/functions.md | see docs/pages/functions.md | not in this package |
| `settings_get` | settings, key | see docs/pages/functions.md | not in this package |
| `settings_set` | settings, key, value | see docs/pages/functions.md | not in this package |
| `settings_set_fraction` | settings, key, num | see docs/pages/functions.md | not in this package |
| `settings_set_named` | settings, key, set_key | see docs/pages/functions.md | not in this package |
| `settings_apply_yaml` | settings, text_in | see docs/pages/functions.md | not in this package |
| `settings_apply_env_text` | settings, text_in | see docs/pages/functions.md | not in this package |
| `settings_apply_env_var` | settings, name, value | see docs/pages/functions.md | not in this package |
| `settings_yaml` | settings, buf | see docs/pages/functions.md | not in this package |
| `settings_fingerprint` | settings | see docs/pages/functions.md | not in this package |
| `settings_validate` | see docs/pages/functions.md | see docs/pages/functions.md | not in this package |
| `settings_info_count` | see docs/pages/functions.md | see docs/pages/functions.md | not in this package |
| `settings_info` | field, buf, needed | see docs/pages/functions.md | not in this package |
| `void_ratio_from_porosity` | porosity | e (-), n (-) | `voidRatioFromPorosityBatch`, `voidRatioFromPorosity`, `voidRatioFromPorosityU`, `voidRatioFromPorosityPropagate` |
| `effective_vertical_stress` | total_stress, pore_pressure | Pa | `effectiveVerticalStressBatch`, `effectiveVerticalStress`, `effectiveVerticalStressU`, `effectiveVerticalStressPropagate` |
| `darcy_velocity` | permeability, gradient | m/s | `darcyVelocityBatch`, `darcyVelocity`, `darcyVelocityU`, `darcyVelocityPropagate` |
| `critical_hydraulic_gradient` | specific_gravity, void_ratio | - | `criticalHydraulicGradientBatch`, `criticalHydraulicGradient`, `criticalHydraulicGradientU`, `criticalHydraulicGradientPropagate` |
| `unit_weight_dry` | specific_gravity, void_ratio | N/m^3 | `unitWeightDry` |
| `unit_weight_saturated` | specific_gravity, void_ratio | N/m^3 | `unitWeightSaturated` |
| `mohr_coulomb_shear_strength` | cohesion, effective_stress, friction_angle | Pa, rad | `mohrCoulombShearStrengthBatch`, `mohrCoulombShearStrength`, `mohrCoulombShearStrengthU`, `mohrCoulombShearStrengthPropagate` |
| `layered_vertical_stress` | thickness, unit_weight, water_depth, z | m, N/m^3, Pa | `layeredVerticalStress` |
| `equivalent_permeability` | thickness, k | m, m/s | `equivalentPermeability` |
| `rankine_lateral_force` | k, gamma, h, c, surcharge, active | Pa, N/m, m | `rankineLateralForce` |
| `retaining_wall_stability` | forces, b, base_friction, adhesion, passive | N/m, N m/m, Pa | not in this package |
| `terzaghi_bearing_capacity` | c, q, gamma, b, phi, shape, local_shear | Pa, N/m^3, m, rad | `terzaghiBearingCapacity` |
| `terzaghi_bearing_capacity_table` | settings, set_key, c, q, gamma, b, phi, shape, local_shear | see docs/pages/functions.md | not in this package |
| `fellenius_slices` | slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa | not in this package |
| `bishop_simplified_slices` | slices, max_iterations, tolerance | dimensionless; as fellenius_slices | not in this package |
| `circle_slices` | height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, out | lengths in m, gamma in N/m^3, c in Pa, angles in rad | not in this package |
| `pile_total_capacity` | side, tip | N | `pileTotalCapacity` |
| `magnitude_scaling_factor_set` | m, set_key | see docs/pages/functions.md | not in this package |
| `porosity_from_void_ratio` | void_ratio | n (-), e (-) | `porosityFromVoidRatio`, `porosityFromVoidRatioU`, `porosityFromVoidRatioPropagate` |
| `void_ratio_from_volumes` | void_volume, solid_volume | Vv, Vs (m^3) | `voidRatioFromVolumes`, `voidRatioFromVolumesU`, `voidRatioFromVolumesPropagate` |
| `porosity_from_volumes` | void_volume, total_volume | Vv, V (m^3) | `porosityFromVolumes`, `porosityFromVolumesU`, `porosityFromVolumesPropagate` |
| `degree_of_saturation` | water_volume, void_volume | Vw, Vv (m^3) | `degreeOfSaturation`, `degreeOfSaturationU`, `degreeOfSaturationPropagate` |
| `water_content` | water_mass, solid_mass | mw, ms (kg) | `waterContent`, `waterContentU`, `waterContentPropagate` |
| `saturation_from_water_content` | water_content, specific_gravity, void_ratio | all (-) | `saturationFromWaterContent`, `saturationFromWaterContentU`, `saturationFromWaterContentPropagate` |
| `unit_weight_moist` | specific_gravity, void_ratio, saturation | N/m^3 | `unitWeightMoist` |
| `unit_weight_buoyant` | specific_gravity, void_ratio | N/m^3 | `unitWeightBuoyant` |
| `unit_weights` | gs, e, s | N/m^3 | `unitWeights` |
| `relative_density_value` | void_ratio, e_max, e_min | see docs/pages/functions.md | `relativeDensityValue` |
| `relative_density` | e, e_max, e_min | e (-) | `relativeDensity`, `relativeDensityU`, `relativeDensityPropagate` |
| `darcy_flow` | permeability, gradient, area | m^3/s | `darcyFlow`, `darcyFlowU`, `darcyFlowPropagate` |
| `seepage_velocity` | permeability, gradient, porosity | m/s | `seepageVelocity`, `seepageVelocityU`, `seepageVelocityPropagate` |
| `darcy_seepage` | k, i, area, porosity | m/s, m^3/s | `darcySeepage` |
| `exit_gradient_safety` | critical_gradient, exit_gradient | - | `exitGradientSafety`, `exitGradientSafetyU`, `exitGradientSafetyPropagate` |
| `mohr_coulomb_safety` | major_stress, minor_stress, cohesion, friction_angle | Pa, rad | `mohrCoulombSafety`, `mohrCoulombSafetyU`, `mohrCoulombSafetyPropagate` |
| `rankine_ka` | phi, beta | dimensionless | `rankineKa`, `rankineKaU`, `rankineKaPropagate` |
| `rankine_kp` | phi, beta | dimensionless | `rankineKp`, `rankineKpU`, `rankineKpPropagate` |
| `rankine_coefficients` | phi, beta | dimensionless | `rankineCoefficients` |
| `rankine_tension_crack_depth` | c, gamma, ka | m | `rankineTensionCrackDepth`, `rankineTensionCrackDepthU`, `rankineTensionCrackDepthPropagate` |
| `coulomb_ka` | phi, delta, beta, theta | dimensionless | `coulombKa`, `coulombKaU`, `coulombKaPropagate` |
| `coulomb_kp` | phi, delta, beta, theta | dimensionless | `coulombKp`, `coulombKpU`, `coulombKpPropagate` |
| `coulomb_coefficients` | phi, delta, beta, theta | dimensionless | `coulombCoefficients` |
| `at_rest_coefficient` | phi, ocr | dimensionless | `atRestCoefficient`, `atRestCoefficientU`, `atRestCoefficientPropagate` |
| `mononobe_okabe_ka` | phi, delta, beta, theta, kh, kv | dimensionless | `mononobeOkabeKa`, `mononobeOkabeKaU`, `mononobeOkabeKaPropagate` |
| `mononobe_okabe_kp` | phi, delta, beta, theta, kh, kv | dimensionless | `mononobeOkabeKp`, `mononobeOkabeKpU`, `mononobeOkabeKpPropagate` |
| `mononobe_okabe_force` | phi, delta, beta, theta, kh, kv, gamma, h | N/m | `mononobeOkabeForce`, `mononobeOkabeForceU`, `mononobeOkabeForcePropagate` |
| `overturning_safety_factor` | resisting_moment, overturning_moment | dimensionless | `overturningSafetyFactor`, `overturningSafetyFactorU`, `overturningSafetyFactorPropagate` |
| `sliding_safety_factor` | vertical, base_friction, adhesion, b, passive, horizontal | dimensionless | `slidingSafetyFactor`, `slidingSafetyFactorU`, `slidingSafetyFactorPropagate` |
| `eccentricity` | b, resisting_moment, overturning_moment, vertical | m | `eccentricity`, `eccentricityU`, `eccentricityPropagate` |
| `base_pressure_max` | vertical, b, e | Pa | `basePressureMax`, `basePressureMaxU`, `basePressureMaxPropagate` |
| `base_pressure_min` | vertical, b, e | Pa | `basePressureMin`, `basePressureMinU`, `basePressureMinPropagate` |
| `meyerhof_bearing_capacity` | c, q, gamma, b, l, df, phi, theta | Pa, N/m^3, m, rad | `meyerhofBearingCapacity`, `meyerhofBearingCapacityU`, `meyerhofBearingCapacityPropagate` |
| `hansen_bearing_capacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Pa, N/m^3, m, N, rad | `hansenBearingCapacity`, `hansenBearingCapacityPropagate` |
| `general_bearing_capacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | Pa, N/m^3, m | `generalBearingCapacity`, `generalBearingCapacityPropagate` |
| `groundwater_bearing_correction` | gamma, gamma_sat, df, b, dw | N/m^3, m, Pa | `groundwaterBearingCorrection` |
| `effective_footing` | b, l, e_b, e_l | m | `effectiveFooting` |
| `gross_factor_of_safety` | q_ult, q_applied | Pa | `grossFactorOfSafety`, `grossFactorOfSafetyU`, `grossFactorOfSafetyPropagate` |
| `net_factor_of_safety` | q_ult, q_applied, q0 | Pa | `netFactorOfSafety`, `netFactorOfSafetyU`, `netFactorOfSafetyPropagate` |
| `point_load_stress` | load, r, z | load (N), r, z (m); result Pa | `pointLoadStress`, `pointLoadStressU`, `pointLoadStressPropagate` |
| `line_load_stress` | load, x, z | load (N/m), x, z (m); result Pa | `lineLoadStress`, `lineLoadStressU`, `lineLoadStressPropagate` |
| `strip_load_stress` | q, x, z, b | q (Pa), x, z, b (m); result Pa | `stripLoadStress`, `stripLoadStressU`, `stripLoadStressPropagate` |
| `circular_load_stress` | q, z, a | q (Pa), z, a (m); result Pa | `circularLoadStress`, `circularLoadStressU`, `circularLoadStressPropagate` |
| `circular_load_stress_at` | q, z, r, a | q (Pa), z, r, a (m); result Pa | `circularLoadStressAt`, `circularLoadStressAtU`, `circularLoadStressAtPropagate` |
| `rectangular_corner_stress` | q, b, l, z | q (Pa), b, l, z (m); result Pa | `rectangularCornerStress`, `rectangularCornerStressU`, `rectangularCornerStressPropagate` |
| `rectangular_load_stress` | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa | `rectangularLoadStress`, `rectangularLoadStressU`, `rectangularLoadStressPropagate` |
| `primary_consolidation_settlement` | h, e0, cc, cr, sigma0, d_sigma, pc | h (m), stresses (Pa) | `primaryConsolidationSettlement`, `primaryConsolidationSettlementU`, `primaryConsolidationSettlementPropagate` |
| `consolidation_time_factor` | cv, t, h_dr | cv (m^2/s), t (s), h_dr (m) | `consolidationTimeFactor`, `consolidationTimeFactorU`, `consolidationTimeFactorPropagate` |
| `degree_of_consolidation` | tv | tv (no unit) | `degreeOfConsolidation`, `degreeOfConsolidationU`, `degreeOfConsolidationPropagate` |
| `time_factor_from_degree` | u | u (no unit) | `timeFactorFromDegree`, `timeFactorFromDegreeU`, `timeFactorFromDegreePropagate` |
| `degree_of_consolidation_at_depth` | z_over_h, tv | z/H, tv (no unit) | `degreeOfConsolidationAtDepth`, `degreeOfConsolidationAtDepthU`, `degreeOfConsolidationAtDepthPropagate` |
| `degree_of_consolidation_hand` | tv | tv (no unit) | `degreeOfConsolidationHand`, `degreeOfConsolidationHandU`, `degreeOfConsolidationHandPropagate` |
| `immediate_elastic_settlement` | q, b, es, nu, influence | q (Pa), b (m), es (Pa) | `immediateElasticSettlement`, `immediateElasticSettlementU`, `immediateElasticSettlementPropagate` |
| `corner_influence_factor` | l_over_b | m (no unit) | `cornerInfluenceFactor`, `cornerInfluenceFactorU`, `cornerInfluenceFactorPropagate` |
| `centre_influence_factor` | l_over_b | m (no unit) | `centreInfluenceFactor`, `centreInfluenceFactorU`, `centreInfluenceFactorPropagate` |
| `secondary_compression_settlement` | c_alpha, e_p, h, t1, t2 | h (m), t1, t2 (same unit) | `secondaryCompressionSettlement`, `secondaryCompressionSettlementU`, `secondaryCompressionSettlementPropagate` |
| `infinite_slope_safety` | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | `infiniteSlopeSafety`, `infiniteSlopeSafetyU`, `infiniteSlopeSafetyPropagate` |
| `infinite_slope_safety_water` | beta, h, gamma, gamma_sat, gamma_w, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | `infiniteSlopeSafetyWater`, `infiniteSlopeSafetyWaterU`, `infiniteSlopeSafetyWaterPropagate` |
| `pile_alpha_side` | alpha, cu, p, l | N; cu in Pa, p and l in m | `pileAlphaSide`, `pileAlphaSideU`, `pileAlphaSidePropagate` |
| `pile_beta` | k, delta | dimensionless; delta in rad | `pileBeta`, `pileBetaU`, `pileBetaPropagate` |
| `pile_beta_side` | beta, sigma_v_eff, p, l | N; sigma_v_eff in Pa, p and l in m | `pileBetaSide`, `pileBetaSideU`, `pileBetaSidePropagate` |
| `pile_tip` | area, c, nc, sigma_v_eff, nq | N; area in m^2, stresses in Pa | `pileTip`, `pileTipU`, `pileTipPropagate` |
| `pile_allowable_load` | q_ult, fs | N | `pileAllowableLoad`, `pileAllowableLoadU`, `pileAllowableLoadPropagate` |
| `pile_alpha_transition` | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit | `pileAlphaTransition`, `pileAlphaTransitionU`, `pileAlphaTransitionPropagate` |
| `pile_block_capacity` | b, l, z, side_shear, base_resistance | N; lengths in m, stresses in Pa | `pileBlockCapacity`, `pileBlockCapacityU`, `pileBlockCapacityPropagate` |
| `pile_group_capacity` | n, single, efficiency, block | N | `pileGroupCapacity`, `pileGroupCapacityU`, `pileGroupCapacityPropagate` |
| `cyclic_stress_ratio` | a_max_over_g, sigma_v, sigma_v_eff, r_d | dimensionless; stresses in Pa | `cyclicStressRatio`, `cyclicStressRatioU`, `cyclicStressRatioPropagate` |
| `magnitude_scaling_factor` | m, n | dimensionless | `magnitudeScalingFactor`, `magnitudeScalingFactorU`, `magnitudeScalingFactorPropagate` |
| `liquefaction_safety` | crr75, msf, csr | dimensionless | `liquefactionSafety`, `liquefactionSafetyU`, `liquefactionSafetyPropagate` |
| `cyclic_stress_ratio_with` | settings, a_max_over_g, sigma_v, sigma_v_eff, r_d | see docs/pages/functions.md | not in this package |
<!-- /functions -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
