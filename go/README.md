<!-- user-page -->
# ricemath-geotech for Go

This library has the soil, bearing and wall functions, the settings and the uncertain numbers listed below. The modules settlement, slope, pile and liquefaction are not yet available.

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

### Bearing capacity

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

- The array calls (`_batch`): not in Go, use a loop.
- The modules settlement, slope, pile and liquefaction.
- The array calls (`_batch`) of the bearing functions: not in Go, use a loop.

## Release notes

- First version: twenty soil functions, and the soil functions that give a result with several values.
- The wall functions with the plain, `U` and `Propagate` forms.
- The `With`, `U` and `Propagate` forms of the soil functions, the settings, config text and the uncertain numbers.
- The bearing capacity functions with their `With`, `U` and `Propagate` forms.
