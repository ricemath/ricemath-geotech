<!-- user-page -->
# Ricemath.Geotech for C#

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

`Ricemath.Geotech` gives you the functions of soil mechanics and foundation design from C#. It covers the
modules soil, bearing, wall, settlement, slope, pile and liquefaction. The functions use SI units (m, kg, s, N,
Pa) and angles in radians. The numbers are the same as the numbers of the Rust, C, Python and JavaScript
versions of the library.

## Install

Add the package. It holds the C library for each platform, so you install no other library:

```
dotnet add package RiceMath.Geotech
```

The package has the native library for Linux (x64, arm64), macOS (x64, arm64) and Windows (x64). It needs .NET 10
and has no package dependency.

To build from the source folder instead, you need the .NET SDK (version 10) and the Rust tool `cargo`.

1. Build the C library: `cargo build --release -p ricemath-geotech-capi`.
2. Build the assembly: `dotnet build csharp/Ricemath.Geotech.csproj -c Release`.
3. In your project, add a reference to the project file: `dotnet add reference <source folder>/csharp/Ricemath.Geotech.csproj`.

The assembly looks for the C library in this order: the file named by the variable `RICEMATH_GEOTECH_LIB`, the
folder of your program, the folder `runtimes/<rid>/native` of the package, and the folder `target/release` or `target/debug` above your program. Nullable
reference types are on, and the static class `Geotech` has one method for each function.

## A first call

```csharp
double weight = Geotech.UnitWeightDry(2.65, 0.6);
output.AppendLine($"dry unit weight: {weight:F1} N/m3");
Uncertain e = Geotech.VoidRatioFromPorosityU(new Measured(0.375, 0.01));
output.AppendLine($"void ratio: {e.Value:F3} +/- {e.StdDev:F4}");
try
{
    Geotech.VoidRatioFromPorosity(2.0);
}
catch (GeotechException error)
{
    output.AppendLine($"error: {error.Kind}, argument {error.Argument}");
}
```

The program prints:

```output
dry unit weight: 16242.3 N/m3
void ratio: 0.600 +/- 0.0256
error: OutOfRange, argument porosity
```

(`output` is a `StringBuilder` in this example; use `Console.WriteLine` in your program.)

## How to read an error

An invalid input throws `GeotechException`. It has `Kind` (an `ErrorKind`, for example `OutOfRange` or
`NotFinite`), `Argument` (the name of the input or of the setting that is wrong), `Reason` (a short text, can be
empty) and `Line` (the line of a config text, or 0). The exception of a `...Batch` call also has `BadIndex`, the
position of the first invalid element. A result record is never half filled: the call throws, or it gives the
whole result.

## How to give an uncertainty

Each function that has a `...U` form takes a `Measured` for each real input. `new Measured(value, stdDev)` has a
standard deviation of 0 or more; a plain `double` converts to a `Measured` with the standard deviation 0. The
result is an `Uncertain` with `Value`, `StdDev`, `Warning` (`None`, `NearLimit` or `OutsideCalibration`) and
`WarningInput` (the name of the input that caused the warning). A negative standard deviation throws
`GeotechException` with the kind `BadStdDev`.

The `...Propagate` form is for correlated inputs. It takes `values`, `stdDevs`, an optional `correlation` (the
square matrix row by row, or `null` for independent inputs) and an optional `gradient` array that the call fills
with the partial derivatives. The arrays must have one number for each input.

## Settings

A number that a paper measured or chose is a setting with a citation. A function that uses such a number takes an
optional last argument `Settings? settings`; with `null` it uses `Settings.Current`.

- `new Settings()` gives the defaults. `Get(key)`, `Set(key, value, stdDev)`, `SetFraction(key, num, den)` and
  `SetNamed(key, setKey)` read and change one number.
- `ApplyYaml(text)` reads the section `geotech:` of a `.yml` text. `Settings.FromFile(path)` reads a file.
- `Settings.FromEnvironment()` reads the variables `RICEMATH_GEOTECH_*` (a `.` of a key is written as `__`).
  `ApplyEnvText(text)` reads the lines of a `.env` text.
- `Settings.SetDefault(settings)` sets the settings that a call uses when it gets none.
- `Yaml()` writes the settings as text, `Fingerprint()` gives a 64 bit number for them, `Validate()` checks the
  ranges, and `Settings.Describe()` lists every setting with its unit, citation and locator.

The parser is the parser of the C library, so all languages read the same text in the same way. A wrong text
throws `GeotechException` with a kind that starts with `Cfg` (for example `CfgUnknownKey`) and the line.

## Functions and units

Each `...U`, `...Propagate`, `...Batch` and `...With` form is named after the function. A `...Batch` call takes
one array for each input and gives an array.

<!-- functions -->
| Method | Inputs | What it gives | Units |
| --- | --- | --- | --- |
| `LayeredVerticalStress` | thickness, unitWeight, n, waterDepth, z | Stresses at depth z in n layers (thickness m, unit_weight N/m3), water table at water_depth m. | m, N/m^3, Pa |
| `EquivalentPermeability` | thickness, k, n | Permeability along and across n layers (thickness m, k m/s). | m, m/s |
| `RankineLateralForce` | k, gamma, h, c, surcharge, active | Rankine lateral pressures and forces. active is 1 for the active state and 0 for the passive state. | Pa, N/m, m |
| `RetainingWallStability` | forces, n, b, baseFriction, adhesion, passive | Stability of a retaining wall from n forces, the base width b (m), the base friction, the adhesion and the passive force. | N/m, N m/m, Pa |
| `TerzaghiBearingCapacity` | c, q, gamma, b, phi, shape, localShear | Terzaghi bearing capacity. shape is RM_GEOTECH_SHAPE_*; local_shear is 0 or 1. | Pa, N/m^3, m, rad |
| `TerzaghiBearingCapacityTable` | setKey, c, q, gamma, b, phi, shape, localShear | Terzaghi bearing capacity with the settings and a calibration set of Table 5-2 given by its key (a text). An unknown key gives RM_GEOTECH_ERR_CFG_UNKNOWN_SET. | SI units |
| `FelleniusSlices` | slices, n | Safety factor of the ordinary method of slices (Fellenius) for n slices. | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa |
| `BishopSimplifiedSlices` | slices, n, maxIterations, tolerance | Safety factor of the simplified Bishop method for n slices (iteration limit and tolerance). | dimensionless; as fellenius_slices |
| `CircleSlices` | height, beta, xc, yc, radius, xLeft, xRight, gamma, c, phi, ru, n | Cut a circle under a straight slope into n slices in the buffer of the caller (angles in rad). | lengths in m, gamma in N/m^3, c in Pa, angles in rad |
| `PileTotalCapacity` | side, n, tip | Total capacity: the sum of n side resistances (N) and the tip resistance (N). | N |
| `MagnitudeScalingFactorSet` | m, setKey | Magnitude scaling factor with a named exponent set given by its key (a text). An unknown key gives RM_GEOTECH_ERR_CFG_UNKNOWN_SET. | SI units |
| `VoidRatioFromPorosity` | porosity | Void ratio from the porosity. | e (-), n (-) |
| `PorosityFromVoidRatio` | voidRatio | Porosity from the void ratio. | n (-), e (-) |
| `VoidRatioFromVolumes` | voidVolume, solidVolume | Void ratio from the void and solid volumes, m3. | Vv, Vs (m^3) |
| `PorosityFromVolumes` | voidVolume, totalVolume | Porosity from the void and total volumes, m3. | Vv, V (m^3) |
| `DegreeOfSaturation` | waterVolume, voidVolume | Degree of saturation from the water and void volumes, m3. | Vw, Vv (m^3) |
| `WaterContent` | waterMass, solidMass | Water content from the water and solid masses, kg. | mw, ms (kg) |
| `SaturationFromWaterContent` | waterContent, specificGravity, voidRatio | Degree of saturation from the water content, specific gravity and void ratio. | all (-) |
| `UnitWeightDry` | specificGravity, voidRatio | Dry unit weight, N/m3. | N/m^3 |
| `UnitWeightMoist` | specificGravity, voidRatio, saturation | Moist unit weight, N/m3. | N/m^3 |
| `UnitWeightSaturated` | specificGravity, voidRatio | Saturated unit weight, N/m3. | N/m^3 |
| `UnitWeightBuoyant` | specificGravity, voidRatio | Buoyant unit weight, N/m3. | N/m^3 |
| `UnitWeights` | gs, e, s | The four unit weights from Gs, e and S. | N/m^3 |
| `RelativeDensityValue` | voidRatio, eMax, eMin | Relative density as a number. | SI units |
| `RelativeDensity` | e, eMax, eMin | Relative density with the flag for a value outside 0 to 1. | e (-) |
| `EffectiveVerticalStress` | totalStress, porePressure | Effective vertical stress, Pa. | Pa |
| `DarcyVelocity` | permeability, gradient | Darcy velocity, m/s. | m/s |
| `DarcyFlow` | permeability, gradient, area | Darcy flow, m3/s. | m^3/s |
| `SeepageVelocity` | permeability, gradient, porosity | Seepage velocity, m/s. | m/s |
| `DarcySeepage` | k, i, area, porosity | Darcy velocity, flow and seepage velocity. | m/s, m^3/s |
| `CriticalHydraulicGradient` | specificGravity, voidRatio | Critical hydraulic gradient. | - |
| `ExitGradientSafety` | criticalGradient, exitGradient | Safety factor against the exit gradient. | - |
| `MohrCoulombShearStrength` | cohesion, effectiveStress, frictionAngle | Mohr-Coulomb shear strength, Pa. | Pa, rad |
| `MohrCoulombSafety` | majorStress, minorStress, cohesion, frictionAngle | Mohr-Coulomb safety factor. | Pa, rad |
| `RankineKa` | phi, beta | Rankine active coefficient (phi and beta in rad). | dimensionless |
| `RankineKp` | phi, beta | Rankine passive coefficient (phi and beta in rad). | dimensionless |
| `RankineCoefficients` | phi, beta | Rankine active and passive coefficients (phi and beta in rad). | dimensionless |
| `RankineTensionCrackDepth` | c, gamma, ka | Depth of the tension crack, m. | m |
| `CoulombKa` | phi, delta, beta, theta | Coulomb active coefficient (angles in rad). | dimensionless |
| `CoulombKp` | phi, delta, beta, theta | Coulomb passive coefficient (angles in rad). | dimensionless |
| `CoulombCoefficients` | phi, delta, beta, theta | Coulomb active and passive coefficients (angles in rad). | dimensionless |
| `AtRestCoefficient` | phi, ocr | At-rest coefficient from the friction angle (rad) and the OCR. | dimensionless |
| `MononobeOkabeKa` | phi, delta, beta, theta, kh, kv | Mononobe-Okabe active coefficient (angles in rad). | dimensionless |
| `MononobeOkabeKp` | phi, delta, beta, theta, kh, kv | Mononobe-Okabe passive coefficient (angles in rad). | dimensionless |
| `MononobeOkabeForce` | phi, delta, beta, theta, kh, kv, gamma, h | Mononobe-Okabe active force, N/m. | N/m |
| `OverturningSafetyFactor` | resistingMoment, overturningMoment | Safety factor against overturning. | dimensionless |
| `SlidingSafetyFactor` | vertical, baseFriction, adhesion, b, passive, horizontal | Safety factor against sliding. | dimensionless |
| `Eccentricity` | b, resistingMoment, overturningMoment, vertical | Eccentricity of the base resultant, m. | m |
| `BasePressureMax` | vertical, b, e | Largest base pressure, Pa. | Pa |
| `BasePressureMin` | vertical, b, e | Smallest base pressure, Pa. | Pa |
| `MeyerhofBearingCapacity` | c, q, gamma, b, l, df, phi, theta | Meyerhof bearing capacity (theta in rad). | Pa, N/m^3, m, rad |
| `HansenBearingCapacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Hansen bearing capacity (angles in rad). | Pa, N/m^3, m, N, rad |
| `GeneralBearingCapacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | General bearing capacity from the factors nc, nq, ng and the shape terms pc, pq, pg. | Pa, N/m^3, m |
| `GroundwaterBearingCorrection` | gamma, gammaSat, df, b, dw | Surcharge and unit weight for a water table at depth dw (m). | N/m^3, m, Pa |
| `EffectiveFooting` | b, l, eB, eL | Effective footing dimensions B - 2 e_b and L - 2 e_l (m). | m |
| `GrossFactorOfSafety` | qUlt, qApplied | Gross factor of safety. | Pa |
| `NetFactorOfSafety` | qUlt, qApplied, q0 | Net factor of safety. | Pa |
| `PointLoadStress` | load, r, z | Stress under a point load, Pa (load in N; r and z in m). | load (N), r, z (m); result Pa |
| `LineLoadStress` | load, x, z | Stress under a line load, Pa (load in N/m; x and z in m). | load (N/m), x, z (m); result Pa |
| `StripLoadStress` | q, x, z, b | Stress at the distance x from the centre line of a strip of width b, Pa. | q (Pa), x, z, b (m); result Pa |
| `CircularLoadStress` | q, z, a | Stress under the centre of a circular load of radius a, Pa. | q (Pa), z, a (m); result Pa |
| `CircularLoadStressAt` | q, z, r, a | Stress at the distance r from the centre of a circular load of radius a, Pa. | q (Pa), z, r, a (m); result Pa |
| `RectangularCornerStress` | q, b, l, z | Stress under the corner of a rectangular load b by l, Pa. | q (Pa), b, l, z (m); result Pa |
| `RectangularLoadStress` | q, b, l, x, y, z | Stress under the point (x, y) of a rectangular load b by l, Pa. | q (Pa), b, l, x, y, z (m); result Pa |
| `PrimaryConsolidationSettlement` | h, e0, cc, cr, sigma0, dSigma, pc | Primary consolidation settlement, m (h in m; sigma0, d_sigma and pc in Pa). | h (m), stresses (Pa) |
| `ConsolidationTimeFactor` | cv, t, hDr | Time factor cv t / h_dr^2 (cv in m2/s, t in s, h_dr in m). | cv (m^2/s), t (s), h_dr (m) |
| `DegreeOfConsolidation` | tv | Average degree of consolidation from the time factor (Terzaghi series). | tv (no unit) |
| `TimeFactorFromDegree` | u | Time factor from the average degree of consolidation. | u (no unit) |
| `DegreeOfConsolidationAtDepth` | zOverH, tv | Degree of consolidation at the depth ratio z_over_h (0 to 2) and the time factor. | z/H, tv (no unit) |
| `DegreeOfConsolidationHand` | tv | Degree of consolidation by the two short hand forms. | tv (no unit) |
| `ImmediateElasticSettlement` | q, b, es, nu, influence | Immediate elastic settlement, m (q and es in Pa; b in m). | q (Pa), b (m), es (Pa) |
| `CornerInfluenceFactor` | lOverB | Influence factor at the corner of a flexible rectangle on a deep layer. | m (no unit) |
| `CentreInfluenceFactor` | lOverB | Influence factor at the centre of a flexible rectangle on a deep layer. | m (no unit) |
| `SecondaryCompressionSettlement` | cAlpha, eP, h, t1, t2 | Secondary compression settlement, m (h in m; t1 and t2 in the same time unit). | h (m), t1, t2 (same unit) |
| `InfiniteSlopeSafety` | beta, h, gamma, c, phi | Safety factor of an infinite slope (beta and phi in rad; h in m; gamma in N/m3; c in Pa). | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa |
| `InfiniteSlopeSafetyWater` | beta, h, gamma, gammaSat, gammaW, c, phi, m | Safety factor of an infinite slope with a water table at the part m of the depth. | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless |
| `PileAlphaSide` | alpha, cu, p, l | Side resistance by the alpha method, N (cu in Pa; p and l in m). | N; cu in Pa, p and l in m |
| `PileBeta` | k, delta | The beta factor from the earth pressure coefficient k and the friction angle delta (rad). | dimensionless; delta in rad |
| `PileBetaSide` | beta, sigmaVEff, p, l | Side resistance by the beta method, N (sigma_v_eff in Pa; p and l in m). | N; sigma_v_eff in Pa, p and l in m |
| `PileTip` | area, c, nc, sigmaVEff, nq | Tip resistance, N (area in m2; c and sigma_v_eff in Pa). | N; area in m^2, stresses in Pa |
| `PileAllowableLoad` | qUlt, fs | Allowable load from the ultimate load and the factor of safety. | N |
| `PileAlphaTransition` | su, pa, coefficient, exponent | The alpha factor from su and the atmospheric pressure pa (both in Pa), Eq. 6-9. | dimensionless; su, pa in the same unit |
| `PileBlockCapacity` | b, l, z, sideShear, baseResistance | Capacity of the block of a pile group, N (b, l and z in m). | N; lengths in m, stresses in Pa |
| `PileGroupCapacity` | n, single, efficiency, block | Capacity of a pile group of n piles, N (the smaller of the single piles and the block). | N |
| `CyclicStressRatio` | aMaxOverG, sigmaV, sigmaVEff, rD | Cyclic stress ratio (sigma_v and sigma_v_eff in Pa), the default equivalent_stress_fraction. | dimensionless; stresses in Pa |
| `MagnitudeScalingFactor` | m, n | Magnitude scaling factor (M/7.5)^n. | dimensionless |
| `LiquefactionSafety` | crr75, msf, csr | Factor of safety against liquefaction crr75 msf / csr. | dimensionless |

The same functions have these other forms (see the sections above): `VoidRatioFromPorosityBatch`, `EffectiveVerticalStressBatch`, `DarcyVelocityBatch`, `CriticalHydraulicGradientBatch`, `UnitWeightDryBatch`, `UnitWeightSaturatedBatch`, `MohrCoulombShearStrengthBatch`, `LayeredVerticalStressWith`, `TerzaghiBearingCapacityWith`, `TerzaghiBearingCapacityU`, `TerzaghiBearingCapacityPropagate`, `UnitWeightDryWith`, `UnitWeightMoistWith`, `UnitWeightSaturatedWith`, `UnitWeightBuoyantWith`, `UnitWeightsWith`, `GroundwaterBearingCorrectionWith`, `CyclicStressRatioWith`, `VoidRatioFromPorosityU`, `VoidRatioFromPorosityPropagate`, `PorosityFromVoidRatioU`, `PorosityFromVoidRatioPropagate`, `VoidRatioFromVolumesU`, `VoidRatioFromVolumesPropagate`, `PorosityFromVolumesU`, `PorosityFromVolumesPropagate`, `DegreeOfSaturationU`, `DegreeOfSaturationPropagate`, `WaterContentU`, `WaterContentPropagate`, `SaturationFromWaterContentU`, `SaturationFromWaterContentPropagate`, `RelativeDensityU`, `RelativeDensityPropagate`, `EffectiveVerticalStressU`, `EffectiveVerticalStressPropagate`, `DarcyVelocityU`, `DarcyVelocityPropagate`, `DarcyFlowU`, `DarcyFlowPropagate`, `SeepageVelocityU`, `SeepageVelocityPropagate`, `CriticalHydraulicGradientU`, `CriticalHydraulicGradientPropagate`, `ExitGradientSafetyU`, `ExitGradientSafetyPropagate`, `MohrCoulombShearStrengthU`, `MohrCoulombShearStrengthPropagate`, `MohrCoulombSafetyU`, `MohrCoulombSafetyPropagate`, `RankineKaU`, `RankineKaPropagate`, `RankineKpU`, `RankineKpPropagate`, `RankineTensionCrackDepthU`, `RankineTensionCrackDepthPropagate`, `CoulombKaU`, `CoulombKaPropagate`, `CoulombKpU`, `CoulombKpPropagate`, `AtRestCoefficientU`, `AtRestCoefficientPropagate`, `MononobeOkabeKaU`, `MononobeOkabeKaPropagate`, `MononobeOkabeKpU`, `MononobeOkabeKpPropagate`, `MononobeOkabeForceU`, `MononobeOkabeForcePropagate`, `OverturningSafetyFactorU`, `OverturningSafetyFactorPropagate`, `SlidingSafetyFactorU`, `SlidingSafetyFactorPropagate`, `EccentricityU`, `EccentricityPropagate`, `BasePressureMaxU`, `BasePressureMaxPropagate`, `BasePressureMinU`, `BasePressureMinPropagate`, `PointLoadStressU`, `PointLoadStressPropagate`, `LineLoadStressU`, `LineLoadStressPropagate`, `StripLoadStressU`, `StripLoadStressPropagate`, `CircularLoadStressU`, `CircularLoadStressPropagate`, `CircularLoadStressAtU`, `CircularLoadStressAtPropagate`, `RectangularCornerStressU`, `RectangularCornerStressPropagate`, `RectangularLoadStressU`, `RectangularLoadStressPropagate`, `PrimaryConsolidationSettlementU`, `PrimaryConsolidationSettlementPropagate`, `ConsolidationTimeFactorU`, `ConsolidationTimeFactorPropagate`, `DegreeOfConsolidationU`, `DegreeOfConsolidationPropagate`, `TimeFactorFromDegreeU`, `TimeFactorFromDegreePropagate`, `DegreeOfConsolidationAtDepthU`, `DegreeOfConsolidationAtDepthPropagate`, `DegreeOfConsolidationHandU`, `DegreeOfConsolidationHandPropagate`, `ImmediateElasticSettlementU`, `ImmediateElasticSettlementPropagate`, `CornerInfluenceFactorU`, `CornerInfluenceFactorPropagate`, `CentreInfluenceFactorU`, `CentreInfluenceFactorPropagate`, `SecondaryCompressionSettlementU`, `SecondaryCompressionSettlementPropagate`, `InfiniteSlopeSafetyU`, `InfiniteSlopeSafetyPropagate`, `InfiniteSlopeSafetyWaterU`, `InfiniteSlopeSafetyWaterPropagate`, `PileAlphaSideU`, `PileAlphaSidePropagate`, `PileBetaU`, `PileBetaPropagate`, `PileBetaSideU`, `PileBetaSidePropagate`, `PileTipU`, `PileTipPropagate`, `PileAllowableLoadU`, `PileAllowableLoadPropagate`, `PileAlphaTransitionU`, `PileAlphaTransitionPropagate`, `PileBlockCapacityU`, `PileBlockCapacityPropagate`, `PileGroupCapacityU`, `PileGroupCapacityPropagate`, `MagnitudeScalingFactorU`, `MagnitudeScalingFactorPropagate`, `LiquefactionSafetyU`, `LiquefactionSafetyPropagate`, `MeyerhofBearingCapacityU`, `MeyerhofBearingCapacityPropagate`, `HansenBearingCapacityU`, `HansenBearingCapacityPropagate`, `GeneralBearingCapacityU`, `GeneralBearingCapacityPropagate`, `GrossFactorOfSafetyU`, `GrossFactorOfSafetyPropagate`, `NetFactorOfSafetyU`, `NetFactorOfSafetyPropagate`, `UnitWeightDryU`, `UnitWeightDryPropagate`, `UnitWeightMoistU`, `UnitWeightMoistPropagate`, `UnitWeightSaturatedU`, `UnitWeightSaturatedPropagate`, `UnitWeightBuoyantU`, `UnitWeightBuoyantPropagate`, `CyclicStressRatioU`, `CyclicStressRatioWithU`, `CyclicStressRatioPropagate`.
<!-- /functions -->

## Release notes

- 0.1.0: first version. It has all functions of the C header, the uncertain forms, the batch forms and the
  settings.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
