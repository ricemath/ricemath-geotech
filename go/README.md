<!-- user-page -->
# ricemath-geotech for Go

This library is not complete. The Go port has the soil functions listed below. Other modules are not yet available.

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
- Each unit weight function has a `...With(settings, ...)` form. Use `DefaultSettings()` to get the unit weight of water (9806.65 N/m^3).

## Settings and uncertain numbers

Not yet available in the Go library.

## Release notes

- First version: twenty soil functions, and the soil functions that give a result with several values.
