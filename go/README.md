<!-- user-page -->
# ricemath-geotech for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-geotech/blob/main/docs/pages/under-construction.md#vb)

This library has the soil, bearing, wall, settlement, slope, pile and liquefaction functions, the settings and the uncertain numbers listed below.

## Install

Use the source folder `go/` of this repository. In your `go.mod`, add
`require github.com/ricemath/ricemath-geotech/go v0.0.0` and
`replace github.com/ricemath/ricemath-geotech/go => ./go`.

## Example

```go
package main

import (
	"fmt"

	geotech "github.com/ricemath/ricemath-geotech/go"
)

func main() {
	e, err := geotech.VoidRatioFromPorosity(0.5)
	fmt.Println(e, err)
}
```

Output:

```
1 <nil>
```

## Errors

Each function gives a value and an error. Use `errors.Is(err, geotech.ErrOutOfRange)` to test the kind.
Use `errors.As(err, &e)` with `var e *geotech.Error` to read `e.Argument`, the name of the argument.

## Functions

All units are SI. A ratio has no unit.

- `VoidRatioFromPorosity(porosity)`: void ratio from porosity (0 up to, not including, 1).
- `PorosityFromVoidRatio(voidRatio)`: porosity from void ratio.
- `VoidRatioFromVolumes(voidVolume, solidVolume)`: void ratio from volumes in m^3.
- `PorosityFromVolumes(voidVolume, totalVolume)`: porosity from volumes in m^3.
- `DegreeOfSaturation(waterVolume, voidVolume)`: degree of saturation from volumes in m^3.
- `WaterContent(waterMass, solidMass)`: water content as a ratio, masses in kg.
- `SaturationFromWaterContent(waterContent, specificGravity, voidRatio)`: degree of saturation.
- `DarcyVelocity(permeability, gradient)`: velocity in m/s, permeability in m/s.
- `EffectiveVerticalStress(totalStress, porePressure)`: stress in Pa.
- `DarcyFlow(permeability, gradient, area)`: flow in m^3/s.
- `SeepageVelocity(permeability, gradient, porosity)`: velocity in m/s.
- `CriticalHydraulicGradient(specificGravity, voidRatio)`: critical gradient.
- `ExitGradientSafety(criticalGradient, exitGradient)`: safety factor.
- `RelativeDensityValue(voidRatio, eMax, eMin)`: relative density as a number.
- `MohrCoulombShearStrength(cohesion, effectiveStress, frictionAngle)`: shear strength in Pa; angle in radians, 0 up to, not including, pi/2.
- `MohrCoulombSafety(majorStress, minorStress, cohesion, frictionAngle)`: safety factor; the major stress must be above the minor stress.
- `UnitWeightDry(specificGravity, voidRatio)`: dry unit weight in N/m^3.
- `UnitWeightMoist(specificGravity, voidRatio, saturation)`: moist unit weight in N/m^3; saturation 0 to 1.
- `UnitWeightSaturated(specificGravity, voidRatio)`: saturated unit weight in N/m^3.
- `UnitWeightBuoyant(specificGravity, voidRatio)`: buoyant unit weight in N/m^3.
- `UnitWeightsOf(specificGravity, voidRatio, saturation)` and `UnitWeightsWith(settings, ...)`: the four unit weights in one result (`Dry`, `Moist`, `Saturated`, `Buoyant`), N/m^3.
- `RelativeDensity(voidRatio, eMax, eMin)`: relative density (`Value`) and `OutsideLimits`, which is true when the value is below 0 or above 1.
- `LayeredVerticalStress(thickness, unitWeight, waterDepth, z)` and `LayeredVerticalStressWith(settings, ...)`: total stress, pore pressure and effective stress in Pa at depth z (m). Give `math.Inf(1)` as water depth for no water table.
- `DarcySeepage(k, i, area, porosity)`: Darcy velocity, flow and seepage velocity.
- `EquivalentPermeability(thickness, k)`: permeability along and across the layers, m/s.

Wall (earth pressure and gravity walls). Angles are in radians; `phi` is the friction angle of the soil, `delta` the friction angle between soil and wall, `beta` the slope of the backfill and `theta` the angle of the back of the wall from the vertical. Forces are in N per m of wall, moments in N m per m, lengths in m, pressures in Pa. Each function below has a `U` and a `Propagate` form (see "Uncertain forms"); no wall function uses a setting, so there is no `With` form. The array calls (`_batch`): not in Go: use a loop.

- `RankineKa(phi, beta)` and `RankineKp(phi, beta)`: Rankine active and passive coefficients; `0 <= beta <= phi <= pi/2`.
- `RankineCoefficients(phi, beta)`: both in one result (`Ka`, `Kp`).
- `RankineTensionCrackDepth(c, gamma, ka)`: depth of the tension crack in m; `c` in Pa, `gamma` in N/m^3.
- `RankineLateralForce(k, gamma, h, c, surcharge, active)`: pressure at the top and bottom (Pa), and the force (N/m) and its height above the base (m) with the tension zone kept (`ForceKept`, `ArmKept`) and left out (`ForceCut`, `ArmCut`). An arm is `nil` when the force is 0. `RankineLateralForceU(output, active, ...)` and `RankineLateralForcePropagate(output, active, ...)` give one result, chosen with `TopPressure`, `BottomPressure`, `ForceKept`, `ArmKept`, `ForceCut` or `ArmCut`.
- `CoulombKa(phi, delta, beta, theta)` and `CoulombKp(phi, delta, beta, theta)`: Coulomb coefficients.
- `CoulombCoefficients(phi, delta, beta, theta)`: both in one result (`Ka`, `Kp`).
- `AtRestCoefficient(phi, ocr)`: `(1 - sin phi) OCR^(sin phi)`; the over-consolidation ratio is 1 or more.
- `MononobeOkabeKa(phi, delta, beta, theta, kh, kv)` and `MononobeOkabeKp(...)`: seismic coefficients; `kh` and `kv` are the horizontal and vertical seismic coefficients (no unit).
- `MononobeOkabeForce(phi, delta, beta, theta, kh, kv, gamma, h)`: active force `gamma h^2 (1 - kv) Kae / 2` in N per m.
- `OverturningSafetyFactor(resistingMoment, overturningMoment)`: ratio of the moments.
- `SlidingSafetyFactor(vertical, baseFriction, adhesion, b, passive, horizontal)`: safety factor against sliding; `baseFriction` in rad, `adhesion` in Pa, `b` in m, forces in N per m.
- `Eccentricity(b, resistingMoment, overturningMoment, vertical)`: eccentricity of the base load in m.
- `BasePressureMax(vertical, b, e)` and `BasePressureMin(vertical, b, e)`: largest and smallest pressure under the base in Pa.
- `RetainingWallStability(forces, b, baseFriction, adhesion, passive)`: sums a list of `WallForce` (`Vertical`, `Horizontal`, `ArmX`, `ArmY`) and gives the sums, the moments, and the results of the five functions above (`Overturning`, `Sliding`, `Eccentricity`, `QMax`, `QMin`).

- Each unit weight function has a `...With(settings, ...)` form. Use `DefaultSettings()` to get the unit weight of water (9806.65 N/m^3).

## Settlement functions

All units are SI: lengths in m, loads in N, pressures in Pa, times in s. Each function gives a value and an error. Each has a `U` form and a `Propagate` form (for example `PointLoadStressU`, `PointLoadStressPropagate`), and no `With` form, because no settlement function uses a setting.

- `PointLoadStress(load, r, z)`: Boussinesq vertical stress in Pa under a point load (N) at the horizontal distance `r` and depth `z`.
- `LineLoadStress(load, x, z)`: vertical stress in Pa under a line load (N/m) at the horizontal distance `x` and depth `z`.
- `StripLoadStress(q, x, z, b)`: vertical stress in Pa at the distance `x` from the centre line of a strip of width `b` and pressure `q` (Pa), at depth `z`.
- `CircularLoadStress(q, z, a)`: stress in Pa under the centre of a circle of radius `a` with pressure `q`, at depth `z`.
- `CircularLoadStressAt(q, z, r, a)`: the same at the distance `r` from the centre.
- `RectangularCornerStress(q, b, l, z)`: stress in Pa under the corner of a rectangle `b` by `l` with pressure `q`, at depth `z`.
- `RectangularLoadStress(q, b, l, x, y, z)`: stress in Pa at any point `(x, y)` (the load covers 0 to `b` and 0 to `l`), at depth `z`.
- `PrimaryConsolidationSettlement(h, e0, cc, cr, sigma0, dSigma, pc)`: settlement in m of a layer of thickness `h` (m), with initial void ratio `e0`, indices `cc` and `cr`, effective stress `sigma0`, increase `dSigma` and preconsolidation pressure `pc` (Pa; not below `sigma0`).
- `ConsolidationTimeFactor(cv, t, hDr)`: time factor `T = cv t / hDr^2`; `cv` in m^2/s, `t` in s, drainage path `hDr` in m.
- `DegreeOfConsolidation(tv)`: average degree of consolidation (0 to 1) from the time factor.
- `TimeFactorFromDegree(u)`: the time factor for a degree `u` from 0 up to, not including, 1.
- `DegreeOfConsolidationAtDepth(zOverH, tv)`: degree of consolidation at the relative depth `zOverH` (0 to 2).
- `DegreeOfConsolidationHand(tv)`: the two short hand formulas for the average degree.
- `ImmediateElasticSettlement(q, b, es, nu, influence)`: settlement in m, `q B (1 - nu^2) I / Es`; `q` and `es` in Pa, `b` in m, Poisson ratio `nu` 0 to 0.5.
- `CornerInfluenceFactor(lOverB)` and `CentreInfluenceFactor(lOverB)`: the factor `I` of a flexible rectangle for the corner and for the centre.
- `SecondaryCompressionSettlement(cAlpha, eP, h, t1, t2)`: settlement in m, `Ca H/(1 + ep) log10(t2/t1)`; `t2` not below `t1`, both in the same unit.

`PrimaryConsolidationSettlementU` and `DegreeOfConsolidationHandU` give the note `near_limit` when the formula changes within two standard deviations. A result whose derivative is not finite, or whose formula changes by a large step there, gives `geotech.ErrUnavailable`.

## Bearing capacity functions

Pressures are in Pa, unit weights in N/m^3, lengths in m and angles in radians (0 up to, not including, pi/2).
Each bearing capacity function gives a `Bearing`: `QUlt`, the three terms `TermC`, `TermQ` and `TermG`, the factors
`Nc`, `Nq` and `Ng`, and the products `Pc`, `Pq` and `Pg` of the shape, depth, inclination, base and ground factors.

- `TerzaghiBearingCapacity(c, q, gamma, b, phi, shape, localShear)`: Terzaghi (1943). `shape` is `TerzaghiContinuous`, `TerzaghiSquare` or `TerzaghiCircular`; `localShear` uses the setting `local_shear_fraction`. `TerzaghiBearingCapacityWith(settings, ...)` takes the settings and `TerzaghiBearingCapacityTable(settings, table, ...)` a set of Table 5-2 (`UfcTable52Default()` or `UfcTable52ByKey(key)`).
- `MeyerhofBearingCapacity(c, q, gamma, b, l, df, phi, theta)`: Meyerhof (1963); `0 < b <= l`; `theta` is the load inclination and is at most `phi`.
- `HansenBearingCapacity(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta)`: Brinch Hansen (1970); `v` and `h` are loads in N, `ca` is the base adhesion in Pa, `eta` is the base tilt and `beta` the ground slope. Give `math.Inf(1)` as `l` for a strip.
- `GeneralBearingCapacity(c, q, gamma, b, nc, nq, ng, pc, pq, pg)`: q_ult = c Nc Pc + q Nq Pq + 0.5 gamma B Ng Pg for a method that is not in the library.
- `GroundwaterBearingCorrection(gamma, gammaSat, df, b, dw)` and `GroundwaterBearingCorrectionWith(settings, ...)`: the surcharge (`Surcharge`, Pa) and the unit weight for the width term (`Weight`, N/m^3) for a water table at depth `dw`.
- `EffectiveFootingOf(b, l, eB, eL)`: effective width `B - 2 eB` and length `L - 2 eL` in m.
- `GrossFactorOfSafety(qUlt, qApplied)`: `qUlt / qApplied`.
- `NetFactorOfSafety(qUlt, qApplied, q0)`: `(qUlt - q0) / (qApplied - q0)`.
- Uncertain forms: `TerzaghiBearingCapacityU(settings, c, q, gamma, b, phi, shape, localShear)`, `MeyerhofBearingCapacityU`, `HansenBearingCapacityU`, `GeneralBearingCapacityU`, `GroundwaterBearingCorrectionU(settings, ...)`, `EffectiveFootingU`, `GrossFactorOfSafetyU` and `NetFactorOfSafetyU` take a `Measured` for each input. The `Propagate` forms (`TerzaghiBearingCapacityPropagate(settings, values, stdDevs, corr, shape, localShear)`, `MeyerhofBearingCapacityPropagate`, `HansenBearingCapacityPropagate`, `GeneralBearingCapacityPropagate`, `GroundwaterBearingCorrectionPropagate(settings, ...)`, `EffectiveFootingPropagate`, `GrossFactorOfSafetyPropagate` and `NetFactorOfSafetyPropagate`) take slices and give the gradient. `TerzaghiBearingCapacityU` gives the note `outside_calibration` for a friction angle outside Table 5-2.

### Slope

- `InfiniteSlopeSafety(beta, h, gamma, c, phi)`: safety factor of an infinite slope without water. Angles in rad (`0 < beta < pi/2`, `0 <= phi <= pi/2`), `h` in m, `gamma` in N/m^3, `c` in Pa.
- `InfiniteSlopeSafetyWater(beta, h, gamma, gammaSat, gammaW, c, phi, m)`: safety factor with a water table at the part `m` (0 to 1) of the depth `h` above the slip plane; unit weights in N/m^3.
- `FelleniusSlices(slices)`: safety factor by the ordinary method of slices. A `Slice` has `Weight` (N per m of slope), `Width` (m), `Alpha` (rad), `U` and `C` (Pa) and `Phi` (rad).
- `BishopSimplifiedSlices(slices, maxIterations, tolerance)`: safety factor by the simplified method of Bishop, as `BishopOutcome` (`Factor`, `Iterations`, `Converged`, `LowMa`).
- `CircleSlices(height, beta, xc, yc, radius, xLeft, xRight, gamma, c, phi, ru, out)`: fills `out` with equal-width slices of a circular slip surface under a straight slope (lengths in m, `gamma` in N/m^3, `c` in Pa, angles in rad, `ru` 0 to 1).
- The slice functions have `FelleniusSlicesU`, `FelleniusSlicesPropagate`, `BishopSimplifiedSlicesU` and `BishopSimplifiedSlicesPropagate`, with a `Slice` of standard deviations (and a `Slice` slice for the gradient). A result that did not converge gives `geotech.ErrUnavailable`.

### Pile

All results are forces in N. Lengths are in m, areas in m^2, stresses in Pa, angles in rad.

- `PileAlphaSide(alpha, cu, p, l)`: side resistance in clay, `alpha cu p L`.
- `PileBeta(k, delta)`: the coefficient `K tan(delta)`, `0 <= delta < pi/2`.
- `PileBetaSide(beta, sigmaVEff, p, l)`: side resistance `beta sigma' p L`.
- `PileTip(area, c, nc, sigmaVEff, nq)`: tip resistance `A (c Nc + sigma' Nq)`.
- `PileTotalCapacity(side, tip)`: the sum of the side resistances of the segments and the tip (no `U` form).
- `PileAllowableLoad(qUlt, fs)`: `Q_ult / FS`.
- `PileAlphaTransition(su, pa, coefficient, exponent)`: `alpha = a (su/Pa)^n`; no number is stored, give the coefficient and the exponent.
- `PileBlockCapacity(b, l, z, sideShear, baseResistance)`: block resistance `2 (B + L) Z tau + B L q_b`.
- `PileGroupCapacity(n, single, efficiency, block)`: `min(n eta R, R_block)`; `n >= 1`, `0 < efficiency <= 1`.

### Liquefaction

- `CyclicStressRatio(aMaxOverG, sigmaV, sigmaVEff, rD)`: cyclic stress ratio with the setting `equivalent_stress_fraction` (default 0.65); stresses in Pa. `CyclicStressRatioWith(settings, ...)` and `CyclicStressRatioWithU(settings, ...)` use settings of your own.
- `MagnitudeScalingFactor(m, n)`: `(M/7.5)^n`.
- `MagnitudeScalingFactorSet(m, set)`: the same with a named exponent set, `geotech.NCEERLower` (n = -2.56) or `geotech.NCEERUpper` (n = -3.3, for M up to 7.5). `geotech.MsfSetByKey(key)` finds a set.
- `LiquefactionSafety(crr75, msf, csr)`: factor of safety `CRR7.5 MSF / CSR`; you give CRR7.5.

Each function of the slope, pile and liquefaction lists, except the functions with slices and `PileTotalCapacity` and `MagnitudeScalingFactorSet`, has a `U` form (a `Measured` for each input) and a `Propagate` form, as in the section on uncertain forms.

## Uncertain forms

Each soil function with plain number inputs has a `U` form and a `Propagate` form, with the same names in PascalCase:
`VoidRatioFromPorosityU`, `UnitWeightDryPropagate`, and so on (twenty functions: the phase relations, the unit
weights, relative density as `RelativeDensityU`, effective stress, Darcy flow, the gradients and the two Mohr-Coulomb
functions).

- `XxxU(a, b)` takes a `Measured` for each input (`geotech.NewMeasured(value, stdDev)` or `geotech.Exact(value)`) and
  gives an `Uncertain` with `Value`, `StdDev` and `Warning` (nil, or the note `near_limit` with the name of the input).
- `XxxPropagate(values, stdDevs, correlation)` takes slices (one entry for each input, in the order of the arguments)
  and an optional correlation matrix (`nil` for inputs that are not correlated). It gives the `Output` and the
  `Gradient`, the partial derivative for each input.
- A function that uses the unit weight of water (the unit weights) takes the settings as first argument:
  `UnitWeightDryU(settings, gs, e)`. The standard deviation of that setting is part of the result.
- `UnitWeightsU(settings, gs, e, saturation)` and `DarcySeepageU(k, i, area, porosity)` give all results of the call.
- A bad standard deviation gives an error with `errors.Is(err, geotech.ErrBadStdDev)`; a correlation matrix that is not
  symmetric, has a diagonal other than 1 or is not positive semidefinite gives `geotech.ErrBadCorrelation`.
- `LinearFromLog10(valueDex)` and `Log10FromLinear(value, stdDev)` change between a linear value and log10 with dex.

## Settings

`geotech.DefaultSettings()` gives the defaults (a `Settings` value with a `Measured` for each number and the set of
constants `codata2022`). A `...With(settings, ...)` function uses a value of your own.

- `settings.ApplyYAML(text)`: apply the section `geotech` of the text of a `.yml` file; gives the number of lines
  applied. `settings.ApplyEnvText(text)` does the same for the text of a `.env` file and `settings.ApplyEnvVar(name,
  value)` for one variable `RICEMATH_GEOTECH_*` (it gives false when the name is not for this library). Nothing
  changes when there is an error; the error is a `*geotech.ConfigError` with `Kind`, `Line` and the byte range.
  The program reads the file and the environment (for example with `os.ReadFile` and `os.Environ`).
- `geotech.SettingsFromYAML(text)`: the defaults with the text applied.
- `settings.Get(key)`, `settings.Set(key, measured)`, `settings.SetFraction(key, num, den)` and
  `settings.SetNamed(key, setName)` read and change one setting. A key `name_sd` is the standard deviation of `name`.
- `settings.Validate()`: each value is finite and in its range.
- `settings.YAML()` writes the settings as config text; `SettingsFromYAML` of it gives equal settings.
  `settings.Fingerprint()` is a 64-bit number that identifies the settings (it is not a security hash).
- `geotech.Info()` describes each setting: key, unit, citation, locator, exact and text.
- `geotech.ConstantsKeys()`, `geotech.ConstantsByKey(key)` and `geotech.NamedSetValue(setName, coefficient)` read the
  named sets of constants.

The format of the text is in the page `docs/pages/settings.md`. The default settings are not global: pass the settings you want.

## Not in Go

- The array calls (`_batch`): not in Go, use a loop. This is also so for the settlement and bearing functions.

## Release notes

- First version: twenty soil functions, and the soil functions that give a result with several values.
- The wall functions with the plain, `U` and `Propagate` forms.
- The `With`, `U` and `Propagate` forms of the soil functions, the settings, config text and the uncertain numbers.
- The settlement module: seventeen functions with the plain, `U` and `Propagate` forms.
- The bearing capacity functions with their `With`, `U` and `Propagate` forms.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
