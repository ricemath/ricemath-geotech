<!-- user-page -->
# com.ricemath.geotech

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Java interface of `ricemath-geotech`. It gives the formulas of soil mechanics: phase relations, seepage,
bearing capacity, earth pressure, settlement, slopes, piles and liquefaction. The package calls the compiled
library through the Foreign Function and Memory API. It has no Java dependency.
All units are SI (m, kg, s, N, Pa, rad, K). An angle is in radians.

## Install

You need Java 22 or later. The jar holds the native library, so you install no C library. Add one dependency.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-geotech</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle (Groovy or Kotlin script):

```gradle
implementation("com.ricemath:ricemath-geotech:0.1.0")
```

Start Java with `--enable-native-access=ALL-UNNAMED`. With no setting, the package reads
`native/<os>-<arch>/<file>` from the jar, writes it to a private temporary folder, loads it and removes it at the end.
To use another library file, start Java with `-Dricemath.geotech.lib=<path of the library file>`: this property goes first.

Platforms in the jar: `linux-x86_64`, `linux-aarch64`, `macos-x86_64`, `macos-aarch64` and `windows-x86_64`. On another
platform the package throws an error that names the platform and the property `ricemath.geotech.lib`.

To build from the source folder, build the C library, then the package and its tests:

```sh
cargo build --release -p ricemath-geotech-capi
sh java/build.sh
```

The second command compiles the package, checks its documentation and runs its tests. Without a jar, the package
looks for the C library in `target/release/` and `target/debug/` of the current folder and of each folder above it.

## A first example

The class `Geotech` has one static method for each function. A result with more than one number is a record with
named fields.

```java
import com.ricemath.geotech.Geotech;
import com.ricemath.geotech.GeotechException;
import com.ricemath.geotech.Measured;
import com.ricemath.geotech.Results;
import com.ricemath.geotech.Settings;
import com.ricemath.geotech.Uncertain;

/** The example of java/README.md. */
public final class Example {
    private Example() { }

    /**
     * Run the example.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        // A strip footing, 2 m wide, on sand: c = 0, q = 18000 Pa, gamma = 18000 N/m3, phi = 30 degrees.
        double phi = Math.toRadians(30.0);
        Results.Bearing b = Geotech.terzaghiBearingCapacity(0.0, 18000.0, 18000.0, 2.0, phi,
            Geotech.SHAPE_CONTINUOUS, false);
        System.out.printf("q_ult = %.0f Pa%n", b.qUlt());

        // The same call with uncertain numbers: the width is 2.0 m with a standard deviation of 0.1 m.
        Uncertain u = Geotech.terzaghiBearingCapacityU(new Measured(0.0), new Measured(18000.0),
            new Measured(18000.0), new Measured(2.0, 0.1), new Measured(phi), Geotech.SHAPE_CONTINUOUS, false);
        System.out.printf("q_ult = %.0f Pa, standard deviation %.0f Pa%n", u.value(), u.stdDev());

        // A settings object holds the constants of the papers. Read the gravitational constant, in N m2/kg2.
        Settings s = Settings.defaults();
        System.out.println(s.get("constants.gravitational_constant").value());

        // An error: a porosity of 2 is not valid.
        try {
            Geotech.voidRatioFromPorosity(2.0);
        } catch (GeotechException e) {
            System.out.println("error " + e.kind() + " in " + e.argument());
        }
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

An invalid input throws `GeotechException`. It has three main parts: `kind()` is the name of the kind
(`OutOfRange`, `NotFinite`, `BadStdDev`, `BadCorrelation`, `Length` and others), `argument()` is the name of the
invalid argument, and `reason()` is a short text. An error of a settings text has `line()`, the line of the
text. A batch call has `badIndex()`, the index of the first invalid element. A result is never a wrong number:
the call throws and gives no value.

## How to give an uncertainty

Each function with a `U` form takes a `Measured(value, stdDev)` for each input and gives an `Uncertain` with
`value()`, `stdDev()` and `warning()`. A `Measured` with no standard deviation is an exact number. A warning is
`null`, `NearLimit` or `OutsideCalibration`; it names the input that causes it.

The `Propagate` form takes the arrays `values` and `stdDevs`, a correlation matrix (or `null` for inputs that do
not depend on each other) and gives a `Propagated`: the `result()` and the `gradient()`, the derivative of the
result with respect to each input. A negative standard deviation throws `BadStdDev`. A matrix that is not
square, not symmetric or not a correlation matrix throws `BadCorrelation`.

## Settings

A number that a paper measured or chose is a setting with a citation. A function that uses such a number has two
forms: `name(...)` uses the default settings of the process, and `name(settings, ...)` uses the settings that you give.

- `Settings.defaults()` gives a new object with the default values.
- `Settings.fromFile(path)` reads a `.yml` file with the section `geotech:` on top of the defaults.
  `Settings.fromYaml(text)` does the same with a text.
- `Settings.fromEnvironment()` reads the variables `RICEMATH_GEOTECH_*` of the process on top of the defaults.
  `Settings.fromEnvironment(map)` reads them from a map. A `.env` text is read with `applyEnvText(text)`.
- `settings.get(key)`, `settings.set(key, value, stdDev)` and `settings.setNamed(key, setKey)` read and change one key.
- `settings.setFraction(key, numerator, denominator)` sets an exact fraction with `long` arguments and clears its standard deviation.
  The numerator magnitude and the positive denominator are at most 2^53. Invalid inputs throw and leave settings unchanged.
- `Settings.setDefault(settings)` sets the settings that the calls without a settings argument use.
  `Settings.getDefault()` gives them.
- `settings.yaml()` gives all settings as text and `settings.writeYaml(path)` writes them to a file.
  `settings.fingerprint()` gives a number that is the same for the same settings.
- `Settings.describe()` lists the keys with the unit and the source of each one.

The text is read by the parser of the C library, so each rule of the settings pages applies. A wrong key or
value throws `GeotechException` and changes nothing. See `docs/pages/settings.md` for the keys.

## Functions

The words of each function are in `docs/pages/functions.md`. The method names are the Rust names in camel case.

<!-- functions -->
| Method | Arguments | Units | Result |
| --- | --- | --- | --- |
| `layeredVerticalStress` | thickness, unitWeight, waterDepth, z | m, N/m^3, Pa | `Results.StressProfile` |
| `equivalentPermeability` | thickness, k | m, m/s | `Results.EquivalentPermeabilityResult` |
| `rankineLateralForce` | k, gamma, h, c, surcharge, active | Pa, N/m, m | `Results.LateralForce` |
| `retainingWallStability` | forces, b, baseFriction, adhesion, passive | N/m, N m/m, Pa | `Results.WallStability` |
| `terzaghiBearingCapacity` | c, q, gamma, b, phi, shape, localShear | Pa, N/m^3, m, rad | `Results.Bearing` |
| `terzaghiBearingCapacityTable` | setKey, c, q, gamma, b, phi, shape, localShear | see docs/pages/functions.md | `Results.Bearing` |
| `felleniusSlices` | slices | dimensionless; W in N/m, b in m, a and phi in rad, u and c in Pa | `double` |
| `bishopSimplifiedSlices` | slices, maxIterations, tolerance | dimensionless; as fellenius_slices | `Results.BishopOutcome` |
| `circleSlices` | height, beta, xc, yc, radius, xLeft, xRight, gamma, c, phi, ru, n | lengths in m, gamma in N/m^3, c in Pa, angles in rad | `Results.Slice[]` |
| `pileTotalCapacity` | side, tip | N | `double` |
| `magnitudeScalingFactorSet` | m, setKey | see docs/pages/functions.md | `double` |
| `voidRatioFromPorosity` | porosity | e (-), n (-) | `double` |
| `porosityFromVoidRatio` | voidRatio | n (-), e (-) | `double` |
| `voidRatioFromVolumes` | voidVolume, solidVolume | Vv, Vs (m^3) | `double` |
| `porosityFromVolumes` | voidVolume, totalVolume | Vv, V (m^3) | `double` |
| `degreeOfSaturation` | waterVolume, voidVolume | Vw, Vv (m^3) | `double` |
| `waterContent` | waterMass, solidMass | mw, ms (kg) | `double` |
| `saturationFromWaterContent` | waterContent, specificGravity, voidRatio | all (-) | `double` |
| `unitWeightDry` | specificGravity, voidRatio | N/m^3 | `double` |
| `unitWeightMoist` | specificGravity, voidRatio, saturation | N/m^3 | `double` |
| `unitWeightSaturated` | specificGravity, voidRatio | N/m^3 | `double` |
| `unitWeightBuoyant` | specificGravity, voidRatio | N/m^3 | `double` |
| `unitWeights` | gs, e, s | N/m^3 | `Results.UnitWeightsResult` |
| `relativeDensityValue` | voidRatio, eMax, eMin | see docs/pages/functions.md | `double` |
| `relativeDensity` | e, eMax, eMin | e (-) | `Results.RelativeDensityResult` |
| `effectiveVerticalStress` | totalStress, porePressure | Pa | `double` |
| `darcyVelocity` | permeability, gradient | m/s | `double` |
| `darcyFlow` | permeability, gradient, area | m^3/s | `double` |
| `seepageVelocity` | permeability, gradient, porosity | m/s | `double` |
| `darcySeepage` | k, i, area, porosity | m/s, m^3/s | `Results.Seepage` |
| `criticalHydraulicGradient` | specificGravity, voidRatio | - | `double` |
| `exitGradientSafety` | criticalGradient, exitGradient | - | `double` |
| `mohrCoulombShearStrength` | cohesion, effectiveStress, frictionAngle | Pa, rad | `double` |
| `mohrCoulombSafety` | majorStress, minorStress, cohesion, frictionAngle | Pa, rad | `double` |
| `rankineKa` | phi, beta | dimensionless | `double` |
| `rankineKp` | phi, beta | dimensionless | `double` |
| `rankineCoefficients` | phi, beta | dimensionless | `Results.EarthPressureCoefficients` |
| `rankineTensionCrackDepth` | c, gamma, ka | m | `double` |
| `coulombKa` | phi, delta, beta, theta | dimensionless | `double` |
| `coulombKp` | phi, delta, beta, theta | dimensionless | `double` |
| `coulombCoefficients` | phi, delta, beta, theta | dimensionless | `Results.EarthPressureCoefficients` |
| `atRestCoefficient` | phi, ocr | dimensionless | `double` |
| `mononobeOkabeKa` | phi, delta, beta, theta, kh, kv | dimensionless | `double` |
| `mononobeOkabeKp` | phi, delta, beta, theta, kh, kv | dimensionless | `double` |
| `mononobeOkabeForce` | phi, delta, beta, theta, kh, kv, gamma, h | N/m | `double` |
| `overturningSafetyFactor` | resistingMoment, overturningMoment | dimensionless | `double` |
| `slidingSafetyFactor` | vertical, baseFriction, adhesion, b, passive, horizontal | dimensionless | `double` |
| `eccentricity` | b, resistingMoment, overturningMoment, vertical | m | `double` |
| `basePressureMax` | vertical, b, e | Pa | `double` |
| `basePressureMin` | vertical, b, e | Pa | `double` |
| `meyerhofBearingCapacity` | c, q, gamma, b, l, df, phi, theta | Pa, N/m^3, m, rad | `Results.Bearing` |
| `hansenBearingCapacity` | c, q, gamma, b, l, df, phi, v, h, ca, eta, beta | Pa, N/m^3, m, N, rad | `Results.Bearing` |
| `generalBearingCapacity` | c, q, gamma, b, nc, nq, ng, pc, pq, pg | Pa, N/m^3, m | `Results.Bearing` |
| `groundwaterBearingCorrection` | gamma, gammaSat, df, b, dw | N/m^3, m, Pa | `Results.GroundwaterCorrection` |
| `effectiveFooting` | b, l, eB, eL | m | `Results.EffectiveFootingResult` |
| `grossFactorOfSafety` | qUlt, qApplied | Pa | `double` |
| `netFactorOfSafety` | qUlt, qApplied, q0 | Pa | `double` |
| `pointLoadStress` | load, r, z | load (N), r, z (m); result Pa | `double` |
| `lineLoadStress` | load, x, z | load (N/m), x, z (m); result Pa | `double` |
| `stripLoadStress` | q, x, z, b | q (Pa), x, z, b (m); result Pa | `double` |
| `circularLoadStress` | q, z, a | q (Pa), z, a (m); result Pa | `double` |
| `circularLoadStressAt` | q, z, r, a | q (Pa), z, r, a (m); result Pa | `double` |
| `rectangularCornerStress` | q, b, l, z | q (Pa), b, l, z (m); result Pa | `double` |
| `rectangularLoadStress` | q, b, l, x, y, z | q (Pa), b, l, x, y, z (m); result Pa | `double` |
| `primaryConsolidationSettlement` | h, e0, cc, cr, sigma0, dSigma, pc | h (m), stresses (Pa) | `double` |
| `consolidationTimeFactor` | cv, t, hDr | cv (m^2/s), t (s), h_dr (m) | `double` |
| `degreeOfConsolidation` | tv | tv (no unit) | `double` |
| `timeFactorFromDegree` | u | u (no unit) | `double` |
| `degreeOfConsolidationAtDepth` | zOverH, tv | z/H, tv (no unit) | `double` |
| `degreeOfConsolidationHand` | tv | tv (no unit) | `double` |
| `immediateElasticSettlement` | q, b, es, nu, influence | q (Pa), b (m), es (Pa) | `double` |
| `cornerInfluenceFactor` | lOverB | m (no unit) | `double` |
| `centreInfluenceFactor` | lOverB | m (no unit) | `double` |
| `secondaryCompressionSettlement` | cAlpha, eP, h, t1, t2 | h (m), t1, t2 (same unit) | `double` |
| `infiniteSlopeSafety` | beta, h, gamma, c, phi | dimensionless; beta, phi in rad, h in m, gamma in N/m^3, c in Pa | `double` |
| `infiniteSlopeSafetyWater` | beta, h, gamma, gammaSat, gammaW, c, phi, m | dimensionless; beta, phi in rad, h in m, unit weights in N/m^3, c in Pa, m dimensionless | `double` |
| `pileAlphaSide` | alpha, cu, p, l | N; cu in Pa, p and l in m | `double` |
| `pileBeta` | k, delta | dimensionless; delta in rad | `double` |
| `pileBetaSide` | beta, sigmaVEff, p, l | N; sigma_v_eff in Pa, p and l in m | `double` |
| `pileTip` | area, c, nc, sigmaVEff, nq | N; area in m^2, stresses in Pa | `double` |
| `pileAllowableLoad` | qUlt, fs | N | `double` |
| `pileAlphaTransition` | su, pa, coefficient, exponent | dimensionless; su, pa in the same unit | `double` |
| `pileBlockCapacity` | b, l, z, sideShear, baseResistance | N; lengths in m, stresses in Pa | `double` |
| `pileGroupCapacity` | n, single, efficiency, block | N | `double` |
| `cyclicStressRatio` | aMaxOverG, sigmaV, sigmaVEff, rD | dimensionless; stresses in Pa | `double` |
| `magnitudeScalingFactor` | m, n | dimensionless | `double` |
| `liquefactionSafety` | crr75, msf, csr | dimensionless | `double` |

The uncertain forms (`Measured` in, `Uncertain` out): `atRestCoefficientU`, `basePressureMaxU`, `basePressureMinU`, `centreInfluenceFactorU`, `circularLoadStressAtU`, `circularLoadStressU`, `consolidationTimeFactorU`, `cornerInfluenceFactorU`, `coulombKaU`, `coulombKpU`, `criticalHydraulicGradientU`, `cyclicStressRatioU`, `cyclicStressRatioWithU`, `darcyFlowU`, `darcyVelocityU`, `degreeOfConsolidationAtDepthU`, `degreeOfConsolidationHandU`, `degreeOfConsolidationU`, `degreeOfSaturationU`, `eccentricityU`, `effectiveVerticalStressU`, `exitGradientSafetyU`, `generalBearingCapacityU`, `grossFactorOfSafetyU`, `hansenBearingCapacityU`, `immediateElasticSettlementU`, `infiniteSlopeSafetyU`, `infiniteSlopeSafetyWaterU`, `lineLoadStressU`, `liquefactionSafetyU`, `magnitudeScalingFactorU`, `meyerhofBearingCapacityU`, `mohrCoulombSafetyU`, `mohrCoulombShearStrengthU`, `mononobeOkabeForceU`, `mononobeOkabeKaU`, `mononobeOkabeKpU`, `netFactorOfSafetyU`, `overturningSafetyFactorU`, `pileAllowableLoadU`, `pileAlphaSideU`, `pileAlphaTransitionU`, `pileBetaSideU`, `pileBetaU`, `pileBlockCapacityU`, `pileGroupCapacityU`, `pileTipU`, `pointLoadStressU`, `porosityFromVoidRatioU`, `porosityFromVolumesU`, `primaryConsolidationSettlementU`, `rankineKaU`, `rankineKpU`, `rankineTensionCrackDepthU`, `rectangularCornerStressU`, `rectangularLoadStressU`, `relativeDensityU`, `saturationFromWaterContentU`, `secondaryCompressionSettlementU`, `seepageVelocityU`, `slidingSafetyFactorU`, `stripLoadStressU`, `terzaghiBearingCapacityU`, `timeFactorFromDegreeU`, `unitWeightBuoyantU`, `unitWeightDryU`, `unitWeightMoistU`, `unitWeightSaturatedU`, `voidRatioFromPorosityU`, `voidRatioFromVolumesU`, `waterContentU`.

The forms with correlation (`Propagated` out): `atRestCoefficientPropagate`, `basePressureMaxPropagate`, `basePressureMinPropagate`, `centreInfluenceFactorPropagate`, `circularLoadStressAtPropagate`, `circularLoadStressPropagate`, `consolidationTimeFactorPropagate`, `cornerInfluenceFactorPropagate`, `coulombKaPropagate`, `coulombKpPropagate`, `criticalHydraulicGradientPropagate`, `cyclicStressRatioPropagate`, `darcyFlowPropagate`, `darcyVelocityPropagate`, `degreeOfConsolidationAtDepthPropagate`, `degreeOfConsolidationHandPropagate`, `degreeOfConsolidationPropagate`, `degreeOfSaturationPropagate`, `eccentricityPropagate`, `effectiveVerticalStressPropagate`, `exitGradientSafetyPropagate`, `generalBearingCapacityPropagate`, `grossFactorOfSafetyPropagate`, `hansenBearingCapacityPropagate`, `immediateElasticSettlementPropagate`, `infiniteSlopeSafetyPropagate`, `infiniteSlopeSafetyWaterPropagate`, `lineLoadStressPropagate`, `liquefactionSafetyPropagate`, `magnitudeScalingFactorPropagate`, `meyerhofBearingCapacityPropagate`, `mohrCoulombSafetyPropagate`, `mohrCoulombShearStrengthPropagate`, `mononobeOkabeForcePropagate`, `mononobeOkabeKaPropagate`, `mononobeOkabeKpPropagate`, `netFactorOfSafetyPropagate`, `overturningSafetyFactorPropagate`, `pileAllowableLoadPropagate`, `pileAlphaSidePropagate`, `pileAlphaTransitionPropagate`, `pileBetaPropagate`, `pileBetaSidePropagate`, `pileBlockCapacityPropagate`, `pileGroupCapacityPropagate`, `pileTipPropagate`, `pointLoadStressPropagate`, `porosityFromVoidRatioPropagate`, `porosityFromVolumesPropagate`, `primaryConsolidationSettlementPropagate`, `rankineKaPropagate`, `rankineKpPropagate`, `rankineTensionCrackDepthPropagate`, `rectangularCornerStressPropagate`, `rectangularLoadStressPropagate`, `relativeDensityPropagate`, `saturationFromWaterContentPropagate`, `secondaryCompressionSettlementPropagate`, `seepageVelocityPropagate`, `slidingSafetyFactorPropagate`, `stripLoadStressPropagate`, `terzaghiBearingCapacityPropagate`, `timeFactorFromDegreePropagate`, `unitWeightBuoyantPropagate`, `unitWeightDryPropagate`, `unitWeightMoistPropagate`, `unitWeightSaturatedPropagate`, `voidRatioFromPorosityPropagate`, `voidRatioFromVolumesPropagate`, `waterContentPropagate`.

The batch forms (`double[]` in and out): `criticalHydraulicGradientBatch`, `darcyVelocityBatch`, `effectiveVerticalStressBatch`, `mohrCoulombShearStrengthBatch`, `unitWeightDryBatch`, `unitWeightSaturatedBatch`, `voidRatioFromPorosityBatch`.
<!-- /functions -->

## Release notes

- 0.1.0: first version. One method for each function of the C library, a record for each result,
  `GeotechException`, `Settings`, the uncertain forms and the batch forms. It is not in a registry: build it from the
  source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
