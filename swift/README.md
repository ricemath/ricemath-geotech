<!-- user-page -->
# Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Swift 6 interface of `ricemath-geotech`. It gives the formulas of soil mechanics: phase relations, seepage,
bearing capacity, earth pressure, settlement, slopes, piles and liquefaction. The package calls the compiled
C library. It has no Swift dependency.
All units are SI (m, kg, s, N, Pa, rad, K). An angle is in radians.
This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 on Linux and a Rust toolchain. Build the C library with cargo, then build the package:

```sh
cargo build --release -p ricemath-geotech-capi
swift build --package-path swift -Xlinker -Ltarget/release -Xlinker -rpath -Xlinker "$PWD/target/release"
```

To use the package in your program, add a path dependency on the `swift/` folder in your `Package.swift`:

```swift
dependencies: [.package(path: "../ricemath-geotech/swift")],
// in the target: dependencies: [.product(name: "RiceMathGeotech", package: "swift")]
```

Build your program with the same two `-Xlinker` options, so that the linker finds `libricemath_geotech_capi.so`.
The package is not in a package index: build it from the source folder. To run the tests and the example, run
`bash swift/gate.sh`.

## A first example

The enum `Geotech` has one static function for each function of the C library. Each function throws
`GeotechError` when an input is not valid. A result with more than one number is a struct with named fields.

```swift
import RiceMathGeotech

// A strip footing, 2 m wide, on sand: c = 0, q = 18000 Pa, gamma = 18000 N/m3, phi = 30 degrees.
let phi = 30.0 * Double.pi / 180.0
let b = try Geotech.terzaghiBearingCapacity(
    c: 0, q: 18000, gamma: 18000, b: 2, phi: phi, shape: Geotech.shapeContinuous, localShear: false)
print("q_ult = \(Int(b.qUlt.rounded())) Pa")

// The same call with uncertain numbers: the width is 2.0 m with a standard deviation of 0.1 m.
let u = try Geotech.terzaghiBearingCapacityU(
    c: Measured(0), q: Measured(18000), gamma: Measured(18000), b: Measured(2, stdDev: 0.1),
    phi: Measured(phi), shape: Geotech.shapeContinuous, localShear: false)
print("q_ult = \(Int(u.value.rounded())) Pa, standard deviation \(Int(u.stdDev.rounded())) Pa")

// An error: a porosity of 2 is not valid.
do {
    _ = try Geotech.voidRatioFromPorosity(porosity: 2.0)
} catch let error as GeotechError {
    print("error \(error.kind) in \(error.argument)")
}
```

It prints:

```text
q_ult = 764203 Pa
q_ult = 764203 Pa, standard deviation 18000 Pa
error outOfRange in porosity
```

A function of numbers has a `Double` form and a `Float` form. The `Float` form computes in `Double` and rounds the
result to `Float`. Write a number with a point (`2.0`, not `2`) when you call a function with a literal, so that
Swift can choose the form.

## How to read an error

An invalid input throws `GeotechError`. It has these parts: `kind` is a value of the enum `GeotechErrorKind`
(`outOfRange`, `notFinite`, `badStdDev`, `badCorrelation`, `length` and others), `argument` is the name of the
invalid argument, and `reason` is a short text. A batch call has `badIndex`, the index of the first invalid
element. A result is never a wrong number: the call throws and gives no value.

## How to read a result with a standard deviation

Each function with a `U` form takes a `Measured(value, stdDev:)` for each input and gives an `Uncertain` with
`value`, `stdDev` and `warning`. A `Measured` with no standard deviation is an exact number. The `warning` is
`nil` or a `Warning` with a `kind` (`nearLimit` or `outsideCalibration`) and the `input` that causes it.

The `Propagate` form takes the arrays `values` and `stdDevs` and a correlation matrix (or `nil` for inputs that
do not depend on each other). It gives a `Propagated`: the `result` and the `gradient`, the derivative of the
result with respect to each input. A negative standard deviation throws `badStdDev`. A matrix that is not square,
not symmetric or not a correlation matrix throws `badCorrelation`.

## Functions

The words of each function are in `docs/pages/functions.md`. The names are the Rust names in camel case. Each
argument has a label. The `Float` form and the uncertain forms share the line of their function. A `Batch` call
takes arrays and gives an array. It has its own line.

<!-- functions -->
| Function | Inputs | Units | Result | Forms |
| --- | --- | --- | --- | --- |
| `voidRatioFromPorosityBatch` | porosity | e (-), n (-) | `[Double]` | Double; batch |
| `effectiveVerticalStressBatch` | totalStress, porePressure | Pa | `[Double]` | Double; batch |
| `darcyVelocityBatch` | permeability, gradient | m/s | `[Double]` | Double; batch |
| `criticalHydraulicGradientBatch` | specificGravity, voidRatio | - | `[Double]` | Double; batch |
| `unitWeightDryBatch` | specificGravity, voidRatio | N/m^3 | `[Double]` | Double; batch |
| `unitWeightSaturatedBatch` | specificGravity, voidRatio | N/m^3 | `[Double]` | Double; batch |
| `mohrCoulombShearStrengthBatch` | cohesion, effectiveStress, frictionAngle | Pa, rad | `[Double]` | Double; batch |
| `layeredVerticalStress` | thickness, unitWeight, waterDepth, z | m, N/m^3, Pa | `StressProfile` | Double |
| `equivalentPermeability` | thickness, k | m, m/s | `EquivalentPermeabilityResult` | Double |
| `rankineLateralForce` | k, gamma, h, c, surcharge, active | Pa, N/m, m | `LateralForce` | Double |
| `retainingWallStability` | forces, b, baseFriction, adhesion, passive | N/m, N m/m, Pa | `WallStability` | Double |
| `terzaghiBearingCapacity` | c, q, gamma, b, phi, shape, localShear | Pa, N/m^3, m, rad | `Bearing` | Double; propagate, uncertain |
| `terzaghiBearingCapacityTable` | setKey, c, q, gamma, b, phi, shape, localShear | see docs/pages/functions.md | `Bearing` | Double |
| `felleniusSlices` | slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa | `Double` | Double |
| `bishopSimplifiedSlices` | slices, maxIterations, tolerance | dimensionless; as fellenius_slices | `BishopOutcome` | Double |
| `circleSlices` | height, beta, xc, yc, radius, xLeft, xRight, gamma, c, phi, ru, n | lengths in m, gamma in N/m^3, c in Pa, angles in rad | `[SlipSlice]` | Double |
| `pileTotalCapacity` | side, tip | N | `Double` | Double |
| `magnitudeScalingFactorSet` | m, setKey | see docs/pages/functions.md | `Double` | Double |
| `voidRatioFromPorosity` | porosity | e (-), n (-) | `Double` | Double, Float; propagate, uncertain |
| `porosityFromVoidRatio` | voidRatio | n (-), e (-) | `Double` | Double, Float; propagate, uncertain |
| `voidRatioFromVolumes` | voidVolume, solidVolume | Vv, Vs (m^3) | `Double` | Double, Float; propagate, uncertain |
| `porosityFromVolumes` | voidVolume, totalVolume | Vv, V (m^3) | `Double` | Double, Float; propagate, uncertain |
| `degreeOfSaturation` | waterVolume, voidVolume | Vw, Vv (m^3) | `Double` | Double, Float; propagate, uncertain |
| `waterContent` | waterMass, solidMass | mw, ms (kg) | `Double` | Double, Float; propagate, uncertain |
| `saturationFromWaterContent` | waterContent, specificGravity, voidRatio | all (-) | `Double` | Double, Float; propagate, uncertain |
| `unitWeightDry` | specificGravity, voidRatio | N/m^3 | `Double` | Double, Float; propagate, uncertain |
| `unitWeightMoist` | specificGravity, voidRatio, saturation | N/m^3 | `Double` | Double, Float; propagate, uncertain |
| `unitWeightSaturated` | specificGravity, voidRatio | N/m^3 | `Double` | Double, Float; propagate, uncertain |
| `unitWeightBuoyant` | specificGravity, voidRatio | N/m^3 | `Double` | Double, Float; propagate, uncertain |
| `unitWeights` | gs, e, s | N/m^3 | `UnitWeightsResult` | Double |
| `relativeDensityValue` | voidRatio, eMax, eMin | see docs/pages/functions.md | `Double` | Double, Float |
| `relativeDensity` | e, eMax, eMin | e (-) | `RelativeDensityResult` | Double; propagate, uncertain |
| `effectiveVerticalStress` | totalStress, porePressure | Pa | `Double` | Double, Float; propagate, uncertain |
| `darcyVelocity` | permeability, gradient | m/s | `Double` | Double, Float; propagate, uncertain |
| `darcyFlow` | permeability, gradient, area | m^3/s | `Double` | Double, Float; propagate, uncertain |
| `seepageVelocity` | permeability, gradient, porosity | m/s | `Double` | Double, Float; propagate, uncertain |
| `darcySeepage` | k, i, area, porosity | m/s, m^3/s | `Seepage` | Double |
| `criticalHydraulicGradient` | specificGravity, voidRatio | - | `Double` | Double, Float; propagate, uncertain |
| `exitGradientSafety` | criticalGradient, exitGradient | - | `Double` | Double, Float; propagate, uncertain |
| `mohrCoulombShearStrength` | cohesion, effectiveStress, frictionAngle | Pa, rad | `Double` | Double, Float; propagate, uncertain |
| `mohrCoulombSafety` | majorStress, minorStress, cohesion, frictionAngle | Pa, rad | `Double` | Double, Float; propagate, uncertain |
| `rankineKa` | phi, beta | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `rankineKp` | phi, beta | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `rankineCoefficients` | phi, beta | dimensionless | `EarthPressureCoefficients` | Double |
| `rankineTensionCrackDepth` | c, gamma, ka | m | `Double` | Double, Float; propagate, uncertain |
| `coulombKa` | phi, delta, beta, theta | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `coulombKp` | phi, delta, beta, theta | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `coulombCoefficients` | phi, delta, beta, theta | dimensionless | `EarthPressureCoefficients` | Double |
| `atRestCoefficient` | phi, ocr | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `mononobeOkabeKa` | phi, delta, beta, theta, kh, kv | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `mononobeOkabeKp` | phi, delta, beta, theta, kh, kv | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `mononobeOkabeForce` | phi, delta, beta, theta, kh, kv, gamma, h | N/m | `Double` | Double, Float; propagate, uncertain |
| `overturningSafetyFactor` | resistingMoment, overturningMoment | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `slidingSafetyFactor` | vertical, baseFriction, adhesion, b, passive, horizontal | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `eccentricity` | b, resistingMoment, overturningMoment, vertical | m | `Double` | Double, Float; propagate, uncertain |
| `basePressureMax` | vertical, b, e | Pa | `Double` | Double, Float; propagate, uncertain |
| `basePressureMin` | vertical, b, e | Pa | `Double` | Double, Float; propagate, uncertain |
| `meyerhofBearingCapacity` | c, q, gamma, b, l, df, phi, theta | Pa, N/m^3, m, rad | `Bearing` | Double; propagate, uncertain |
| `hansenBearingCapacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Pa, N/m^3, m, N, rad | `Bearing` | Double; propagate, uncertain |
| `generalBearingCapacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | Pa, N/m^3, m | `Bearing` | Double; propagate, uncertain |
| `groundwaterBearingCorrection` | gamma, gammaSat, df, b, dw | N/m^3, m, Pa | `GroundwaterCorrection` | Double |
| `effectiveFooting` | b, l, eB, eL | m | `EffectiveFootingResult` | Double |
| `grossFactorOfSafety` | qUlt, qApplied | Pa | `Double` | Double, Float; propagate, uncertain |
| `netFactorOfSafety` | qUlt, qApplied, q0 | Pa | `Double` | Double, Float; propagate, uncertain |
| `pointLoadStress` | load, r, z | load (N), r, z (m); result Pa | `Double` | Double, Float; propagate, uncertain |
| `lineLoadStress` | load, x, z | load (N/m), x, z (m); result Pa | `Double` | Double, Float; propagate, uncertain |
| `stripLoadStress` | q, x, z, b | q (Pa), x, z, b (m); result Pa | `Double` | Double, Float; propagate, uncertain |
| `circularLoadStress` | q, z, a | q (Pa), z, a (m); result Pa | `Double` | Double, Float; propagate, uncertain |
| `circularLoadStressAt` | q, z, r, a | q (Pa), z, r, a (m); result Pa | `Double` | Double, Float; propagate, uncertain |
| `rectangularCornerStress` | q, b, l, z | q (Pa), b, l, z (m); result Pa | `Double` | Double, Float; propagate, uncertain |
| `rectangularLoadStress` | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa | `Double` | Double, Float; propagate, uncertain |
| `primaryConsolidationSettlement` | h, e0, cc, cr, sigma0, dSigma, pc | h (m), stresses (Pa) | `Double` | Double, Float; propagate, uncertain |
| `consolidationTimeFactor` | cv, t, hDr | cv (m^2/s), t (s), h_dr (m) | `Double` | Double, Float; propagate, uncertain |
| `degreeOfConsolidation` | tv | tv (no unit) | `Double` | Double, Float; propagate, uncertain |
| `timeFactorFromDegree` | u | u (no unit) | `Double` | Double, Float; propagate, uncertain |
| `degreeOfConsolidationAtDepth` | zOverH, tv | z/H, tv (no unit) | `Double` | Double, Float; propagate, uncertain |
| `degreeOfConsolidationHand` | tv | tv (no unit) | `Double` | Double, Float; propagate, uncertain |
| `immediateElasticSettlement` | q, b, es, nu, influence | q (Pa), b (m), es (Pa) | `Double` | Double, Float; propagate, uncertain |
| `cornerInfluenceFactor` | lOverB | m (no unit) | `Double` | Double, Float; propagate, uncertain |
| `centreInfluenceFactor` | lOverB | m (no unit) | `Double` | Double, Float; propagate, uncertain |
| `secondaryCompressionSettlement` | cAlpha, eP, h, t1, t2 | h (m), t1, t2 (same unit) | `Double` | Double, Float; propagate, uncertain |
| `infiniteSlopeSafety` | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | `Double` | Double, Float; propagate, uncertain |
| `infiniteSlopeSafetyWater` | beta, h, gamma, gammaSat, gammaW, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | `Double` | Double, Float; propagate, uncertain |
| `pileAlphaSide` | alpha, cu, p, l | N; cu in Pa, p and l in m | `Double` | Double, Float; propagate, uncertain |
| `pileBeta` | k, delta | dimensionless; delta in rad | `Double` | Double, Float; propagate, uncertain |
| `pileBetaSide` | beta, sigmaVEff, p, l | N; sigma_v_eff in Pa, p and l in m | `Double` | Double, Float; propagate, uncertain |
| `pileTip` | area, c, nc, sigmaVEff, nq | N; area in m^2, stresses in Pa | `Double` | Double, Float; propagate, uncertain |
| `pileAllowableLoad` | qUlt, fs | N | `Double` | Double, Float; propagate, uncertain |
| `pileAlphaTransition` | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit | `Double` | Double, Float; propagate, uncertain |
| `pileBlockCapacity` | b, l, z, sideShear, baseResistance | N; lengths in m, stresses in Pa | `Double` | Double, Float; propagate, uncertain |
| `pileGroupCapacity` | n, single, efficiency, block | N | `Double` | Double, Float; propagate, uncertain |
| `cyclicStressRatio` | aMaxOverG, sigmaV, sigmaVEff, rD | dimensionless; stresses in Pa | `Double` | Double, Float; propagate, uncertain |
| `magnitudeScalingFactor` | m, n | dimensionless | `Double` | Double, Float; propagate, uncertain |
| `liquefactionSafety` | crr75, msf, csr | dimensionless | `Double` | Double, Float; propagate, uncertain |
<!-- /functions -->

## Release notes

- 0.1.0: first version, for Swift 6 on Linux. One static function for each function of the C library, a struct for
  each result, `GeotechError`, the `Float` forms, the uncertain forms and the batch forms. The `Settings` object
  is not in this release: the calls use the default settings. It is not in a package index: build it from the
  source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
