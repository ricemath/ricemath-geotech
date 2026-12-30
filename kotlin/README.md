<!-- user-page -->
# Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Kotlin interface of `ricemath-geotech`. It gives the formulas of soil mechanics: phase relations, seepage,
bearing capacity, earth pressure, settlement, slopes, piles and liquefaction. The package is a thin layer over the
Java package: it does no calculation and makes no native call of its own. It adds named and default arguments,
and each result has named fields. It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.
All units are SI (m, kg, s, N, Pa, rad, K). An angle is in radians.

## Install

You need Java 22 or later, `kotlinc` and a Rust toolchain. The package is not in a registry: build it from the
source folder.

```sh
cargo build --release -p ricemath-geotech-capi
bash kotlin/gate.sh
```

The second command compiles the Java package with `javac`, compiles the Kotlin package with `kotlinc`, and runs
the tests and the example of this page. To use the package in your program, compile the folders `java/src`,
`java/generated` and `kotlin/src/main/kotlin` with your program, and start Java with
`--enable-native-access=ALL-UNNAMED`. To tell Java where the C library is, start it with
`-Dricemath.geotech.lib=<path of the library file>`.

## A first example

The object `Geotech` has one function for each function of the C library. Use the names of the arguments in the
call. A function that uses settings has a last argument `settings`; when you give none, the call uses the default
settings of the process.

```kotlin
package example

import com.ricemath.geotech.kotlin.Geotech
import com.ricemath.geotech.kotlin.GeotechException
import com.ricemath.geotech.kotlin.Measured
import com.ricemath.geotech.kotlin.Settings

fun main() {
    // A strip footing, 2 m wide, on sand: c = 0, q = 18000 Pa, gamma = 18000 N/m3, phi = 30 degrees.
    val phi = Math.toRadians(30.0)
    val b = Geotech.terzaghiBearingCapacity(
        c = 0.0, q = 18000.0, gamma = 18000.0, b = 2.0, phi = phi,
        shape = Geotech.SHAPE_CONTINUOUS, localShear = false,
    )
    println("q_ult = %.0f Pa".format(b.qUlt()))

    // The same call with uncertain numbers: the width is 2.0 m with a standard deviation of 0.1 m.
    val u = Geotech.terzaghiBearingCapacityU(
        c = Measured(0.0), q = Measured(18000.0), gamma = Measured(18000.0),
        b = Measured(2.0, 0.1), phi = Measured(phi),
        shape = Geotech.SHAPE_CONTINUOUS, localShear = false,
    )
    println("q_ult = %.0f Pa, standard deviation %.0f Pa".format(u.value(), u.stdDev()))

    // A settings object holds the constants of the papers. Read the gravitational constant.
    println(Settings.defaults().get("constants.gravitational_constant").value())

    // An error: a porosity of 2 is not valid.
    try {
        Geotech.voidRatioFromPorosity(2.0)
    } catch (e: GeotechException) {
        println("error ${e.kind()} in ${e.argument()}")
    }
}
```

It prints:

```text
q_ult = 764203 Pa
q_ult = 764203 Pa, standard deviation 18000 Pa
6.6743E-11
error OutOfRange in porosity
```

## How to read an error

An invalid input throws `GeotechException`. `kind()` is the name of the kind (`OutOfRange`, `NotFinite`,
`BadStdDev`, `BadCorrelation`, `Length` and others), `argument()` is the name of the invalid argument, and `reason()`
is a short text. A batch call has `badIndex()`, the index of the first invalid element. A result is never a wrong
number: the call throws and gives no value.

## How to read a result with a standard deviation

A function with the form `U` takes a `Measured(value, stdDev)` for each input. It gives an `Uncertain` with
`value()`, `stdDev()` and `warning()`. A `Measured` with no standard deviation is an exact number. The warning is
`null`, `NearLimit` or `OutsideCalibration`; its note names the input that causes it.

The form `Propagate` takes the arrays `values` and `stdDevs`, and a correlation matrix (or `null` for inputs that do
not depend on each other). It gives a `Propagated`: the `result()` and the `gradient()`.

## Functions

The words of each function are in `docs/pages/functions.md`. The names are the Rust names in camel case. The column
Forms shows the forms that share the line: `U` for uncertain numbers and `Propagate` for a correlation matrix. A
function with a `Batch` name takes arrays and gives an array. The column Units gives the units of the inputs and of
the result.

<!-- functions -->
| Function | Forms | Arguments | Units | Result |
| --- | --- | --- | --- | --- |
| `voidRatioFromPorosityBatch` | plain | porosity | see docs/pages/functions.md | `DoubleArray` |
| `effectiveVerticalStressBatch` | plain | totalStress, porePressure | see docs/pages/functions.md | `DoubleArray` |
| `darcyVelocityBatch` | plain | permeability, gradient | see docs/pages/functions.md | `DoubleArray` |
| `criticalHydraulicGradientBatch` | plain | specificGravity, voidRatio | see docs/pages/functions.md | `DoubleArray` |
| `unitWeightDryBatch` | plain | specificGravity, voidRatio | see docs/pages/functions.md | `DoubleArray` |
| `unitWeightSaturatedBatch` | plain | specificGravity, voidRatio | see docs/pages/functions.md | `DoubleArray` |
| `mohrCoulombShearStrengthBatch` | plain | cohesion, effectiveStress, frictionAngle | see docs/pages/functions.md | `DoubleArray` |
| `layeredVerticalStress` | plain | thickness, unitWeight, waterDepth, z | m, N/m^3, Pa | `StressProfile` |
| `equivalentPermeability` | plain | thickness, k | m, m/s | `EquivalentPermeabilityResult` |
| `rankineLateralForce` | plain | k, gamma, h, c, surcharge, active | Pa, N/m, m | `LateralForce` |
| `retainingWallStability` | plain | forces, b, baseFriction, adhesion, passive | N/m, N m/m, Pa | `WallStability` |
| `terzaghiBearingCapacity` | plain, U, Propagate | c, q, gamma, b, phi, shape, localShear | Pa, N/m^3, m, rad | `Bearing` |
| `terzaghiBearingCapacityTable` | plain | setKey, c, q, gamma, b, phi, shape, localShear | see docs/pages/functions.md | `Bearing` |
| `felleniusSlices` | plain | slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa | `Double` |
| `bishopSimplifiedSlices` | plain | slices, maxIterations, tolerance | dimensionless; as fellenius_slices | `BishopOutcome` |
| `circleSlices` | plain | height, beta, xc, yc, radius, xLeft, xRight, gamma, c, phi, ru, n | lengths in m, gamma in N/m^3, c in Pa, angles in rad | `Array<Slice>` |
| `pileTotalCapacity` | plain | side, tip | N | `Double` |
| `magnitudeScalingFactorSet` | plain | m, setKey | see docs/pages/functions.md | `Double` |
| `voidRatioFromPorosity` | plain, U, Propagate | porosity | e (-), n (-) | `Double` |
| `porosityFromVoidRatio` | plain, U, Propagate | voidRatio | n (-), e (-) | `Double` |
| `voidRatioFromVolumes` | plain, U, Propagate | voidVolume, solidVolume | Vv, Vs (m^3) | `Double` |
| `porosityFromVolumes` | plain, U, Propagate | voidVolume, totalVolume | Vv, V (m^3) | `Double` |
| `degreeOfSaturation` | plain, U, Propagate | waterVolume, voidVolume | Vw, Vv (m^3) | `Double` |
| `waterContent` | plain, U, Propagate | waterMass, solidMass | mw, ms (kg) | `Double` |
| `saturationFromWaterContent` | plain, U, Propagate | waterContent, specificGravity, voidRatio | all (-) | `Double` |
| `unitWeightDry` | plain, U, Propagate | specificGravity, voidRatio | N/m^3 | `Double` |
| `unitWeightMoist` | plain, U, Propagate | specificGravity, voidRatio, saturation | N/m^3 | `Double` |
| `unitWeightSaturated` | plain, U, Propagate | specificGravity, voidRatio | N/m^3 | `Double` |
| `unitWeightBuoyant` | plain, U, Propagate | specificGravity, voidRatio | N/m^3 | `Double` |
| `unitWeights` | plain | gs, e, s | N/m^3 | `UnitWeightsResult` |
| `relativeDensityValue` | plain | voidRatio, eMax, eMin | see docs/pages/functions.md | `Double` |
| `relativeDensity` | plain, U, Propagate | e, eMax, eMin | e (-) | `RelativeDensityResult` |
| `effectiveVerticalStress` | plain, U, Propagate | totalStress, porePressure | Pa | `Double` |
| `darcyVelocity` | plain, U, Propagate | permeability, gradient | m/s | `Double` |
| `darcyFlow` | plain, U, Propagate | permeability, gradient, area | m^3/s | `Double` |
| `seepageVelocity` | plain, U, Propagate | permeability, gradient, porosity | m/s | `Double` |
| `darcySeepage` | plain | k, i, area, porosity | m/s, m^3/s | `Seepage` |
| `criticalHydraulicGradient` | plain, U, Propagate | specificGravity, voidRatio | - | `Double` |
| `exitGradientSafety` | plain, U, Propagate | criticalGradient, exitGradient | - | `Double` |
| `mohrCoulombShearStrength` | plain, U, Propagate | cohesion, effectiveStress, frictionAngle | Pa, rad | `Double` |
| `mohrCoulombSafety` | plain, U, Propagate | majorStress, minorStress, cohesion, frictionAngle | Pa, rad | `Double` |
| `rankineKa` | plain, U, Propagate | phi, beta | dimensionless | `Double` |
| `rankineKp` | plain, U, Propagate | phi, beta | dimensionless | `Double` |
| `rankineCoefficients` | plain | phi, beta | dimensionless | `EarthPressureCoefficients` |
| `rankineTensionCrackDepth` | plain, U, Propagate | c, gamma, ka | m | `Double` |
| `coulombKa` | plain, U, Propagate | phi, delta, beta, theta | dimensionless | `Double` |
| `coulombKp` | plain, U, Propagate | phi, delta, beta, theta | dimensionless | `Double` |
| `coulombCoefficients` | plain | phi, delta, beta, theta | dimensionless | `EarthPressureCoefficients` |
| `atRestCoefficient` | plain, U, Propagate | phi, ocr | dimensionless | `Double` |
| `mononobeOkabeKa` | plain, U, Propagate | phi, delta, beta, theta, kh, kv | dimensionless | `Double` |
| `mononobeOkabeKp` | plain, U, Propagate | phi, delta, beta, theta, kh, kv | dimensionless | `Double` |
| `mononobeOkabeForce` | plain, U, Propagate | phi, delta, beta, theta, kh, kv, gamma, h | N/m | `Double` |
| `overturningSafetyFactor` | plain, U, Propagate | resistingMoment, overturningMoment | dimensionless | `Double` |
| `slidingSafetyFactor` | plain, U, Propagate | vertical, baseFriction, adhesion, b, passive, horizontal | dimensionless | `Double` |
| `eccentricity` | plain, U, Propagate | b, resistingMoment, overturningMoment, vertical | m | `Double` |
| `basePressureMax` | plain, U, Propagate | vertical, b, e | Pa | `Double` |
| `basePressureMin` | plain, U, Propagate | vertical, b, e | Pa | `Double` |
| `meyerhofBearingCapacity` | plain, U, Propagate | c, q, gamma, b, l, df, phi, theta | Pa, N/m^3, m, rad | `Bearing` |
| `hansenBearingCapacity` | plain, U, Propagate | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Pa, N/m^3, m, N, rad | `Bearing` |
| `generalBearingCapacity` | plain, U, Propagate | c, q, gamma, b, nc, nq, ng, pc, pq, pg | Pa, N/m^3, m | `Bearing` |
| `groundwaterBearingCorrection` | plain | gamma, gammaSat, df, b, dw | N/m^3, m, Pa | `GroundwaterCorrection` |
| `effectiveFooting` | plain | b, l, eB, eL | m | `EffectiveFootingResult` |
| `grossFactorOfSafety` | plain, U, Propagate | qUlt, qApplied | Pa | `Double` |
| `netFactorOfSafety` | plain, U, Propagate | qUlt, qApplied, q0 | Pa | `Double` |
| `pointLoadStress` | plain, U, Propagate | load, r, z | load (N), r, z (m); result Pa | `Double` |
| `lineLoadStress` | plain, U, Propagate | load, x, z | load (N/m), x, z (m); result Pa | `Double` |
| `stripLoadStress` | plain, U, Propagate | q, x, z, b | q (Pa), x, z, b (m); result Pa | `Double` |
| `circularLoadStress` | plain, U, Propagate | q, z, a | q (Pa), z, a (m); result Pa | `Double` |
| `circularLoadStressAt` | plain, U, Propagate | q, z, r, a | q (Pa), z, r, a (m); result Pa | `Double` |
| `rectangularCornerStress` | plain, U, Propagate | q, b, l, z | q (Pa), b, l, z (m); result Pa | `Double` |
| `rectangularLoadStress` | plain, U, Propagate | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa | `Double` |
| `primaryConsolidationSettlement` | plain, U, Propagate | h, e0, cc, cr, sigma0, dSigma, pc | h (m), stresses (Pa) | `Double` |
| `consolidationTimeFactor` | plain, U, Propagate | cv, t, hDr | cv (m^2/s), t (s), h_dr (m) | `Double` |
| `degreeOfConsolidation` | plain, U, Propagate | tv | tv (no unit) | `Double` |
| `timeFactorFromDegree` | plain, U, Propagate | u | u (no unit) | `Double` |
| `degreeOfConsolidationAtDepth` | plain, U, Propagate | zOverH, tv | z/H, tv (no unit) | `Double` |
| `degreeOfConsolidationHand` | plain, U, Propagate | tv | tv (no unit) | `Double` |
| `immediateElasticSettlement` | plain, U, Propagate | q, b, es, nu, influence | q (Pa), b (m), es (Pa) | `Double` |
| `cornerInfluenceFactor` | plain, U, Propagate | lOverB | m (no unit) | `Double` |
| `centreInfluenceFactor` | plain, U, Propagate | lOverB | m (no unit) | `Double` |
| `secondaryCompressionSettlement` | plain, U, Propagate | cAlpha, eP, h, t1, t2 | h (m), t1, t2 (same unit) | `Double` |
| `infiniteSlopeSafety` | plain, U, Propagate | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | `Double` |
| `infiniteSlopeSafetyWater` | plain, U, Propagate | beta, h, gamma, gammaSat, gammaW, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | `Double` |
| `pileAlphaSide` | plain, U, Propagate | alpha, cu, p, l | N; cu in Pa, p and l in m | `Double` |
| `pileBeta` | plain, U, Propagate | k, delta | dimensionless; delta in rad | `Double` |
| `pileBetaSide` | plain, U, Propagate | beta, sigmaVEff, p, l | N; sigma_v_eff in Pa, p and l in m | `Double` |
| `pileTip` | plain, U, Propagate | area, c, nc, sigmaVEff, nq | N; area in m^2, stresses in Pa | `Double` |
| `pileAllowableLoad` | plain, U, Propagate | qUlt, fs | N | `Double` |
| `pileAlphaTransition` | plain, U, Propagate | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit | `Double` |
| `pileBlockCapacity` | plain, U, Propagate | b, l, z, sideShear, baseResistance | N; lengths in m, stresses in Pa | `Double` |
| `pileGroupCapacity` | plain, U, Propagate | n, single, efficiency, block | N | `Double` |
| `cyclicStressRatio` | plain, U, Propagate | aMaxOverG, sigmaV, sigmaVEff, rD | dimensionless; stresses in Pa | `Double` |
| `magnitudeScalingFactor` | plain, U, Propagate | m, n | dimensionless | `Double` |
| `liquefactionSafety` | plain, U, Propagate | crr75, msf, csr | dimensionless | `Double` |
| `cyclicStressRatioWithU` | plain | aMaxOverG, sigmaV, sigmaVEff, rD | see docs/pages/functions.md | `Uncertain` |
<!-- /functions -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
