package geotech

import "math"

// VoidRatioFromPorosity gives e = n/(1 - n) from the porosity n (0 up to, not including, 1).
func VoidRatioFromPorosity(porosity float64) (float64, error) {
	if !(isFinite(porosity) && porosity >= 0 && porosity < 1) {
		return 0, outOfRange("porosity")
	}
	return result(porosity / (1 - porosity))
}

// PorosityFromVoidRatio gives n = e/(1 + e) from the void ratio e.
func PorosityFromVoidRatio(voidRatio float64) (float64, error) {
	if err := atLeast(voidRatio, 0, "void_ratio"); err != nil {
		return 0, err
	}
	return result(voidRatio / (1 + voidRatio))
}

// VoidRatioFromVolumes gives e = Vv/Vs from the volumes of voids and solids (m^3).
func VoidRatioFromVolumes(voidVolume, solidVolume float64) (float64, error) {
	if err := atLeast(voidVolume, 0, "void_volume"); err != nil {
		return 0, err
	}
	if err := above(solidVolume, 0, "solid_volume"); err != nil {
		return 0, err
	}
	return result(voidVolume / solidVolume)
}

// PorosityFromVolumes gives n = Vv/V from the volumes of voids and total (m^3).
func PorosityFromVolumes(voidVolume, totalVolume float64) (float64, error) {
	if err := atLeast(voidVolume, 0, "void_volume"); err != nil {
		return 0, err
	}
	if err := above(totalVolume, 0, "total_volume"); err != nil {
		return 0, err
	}
	if voidVolume > totalVolume {
		return 0, outOfRange("void_volume")
	}
	return result(voidVolume / totalVolume)
}

// DegreeOfSaturation gives S = Vw/Vv from the volumes of water and voids (m^3).
func DegreeOfSaturation(waterVolume, voidVolume float64) (float64, error) {
	if err := atLeast(waterVolume, 0, "water_volume"); err != nil {
		return 0, err
	}
	if err := above(voidVolume, 0, "void_volume"); err != nil {
		return 0, err
	}
	if waterVolume > voidVolume {
		return 0, outOfRange("water_volume")
	}
	return result(waterVolume / voidVolume)
}

// WaterContent gives w = mw/ms (a ratio) from the masses of water and solids (kg).
func WaterContent(waterMass, solidMass float64) (float64, error) {
	if err := atLeast(waterMass, 0, "water_mass"); err != nil {
		return 0, err
	}
	if err := above(solidMass, 0, "solid_mass"); err != nil {
		return 0, err
	}
	return result(waterMass / solidMass)
}

// SaturationFromWaterContent gives S = w Gs / e.
func SaturationFromWaterContent(waterContent, specificGravity, voidRatio float64) (float64, error) {
	if err := atLeast(waterContent, 0, "water_content"); err != nil {
		return 0, err
	}
	if err := above(specificGravity, 0, "specific_gravity"); err != nil {
		return 0, err
	}
	if err := above(voidRatio, 0, "void_ratio"); err != nil {
		return 0, err
	}
	s := waterContent * specificGravity / voidRatio
	if s > 1 {
		return 0, outOfRange("water_content")
	}
	return result(s)
}

// DarcyVelocity gives v = k i (m/s) from the permeability k (m/s) and the gradient i.
func DarcyVelocity(permeability, gradient float64) (float64, error) {
	if err := above(permeability, 0, "permeability"); err != nil {
		return 0, err
	}
	if err := finite(gradient, "gradient"); err != nil {
		return 0, err
	}
	return result(permeability * gradient)
}

// EffectiveVerticalStress gives sigma' = sigma - u (Pa). A pore pressure below 0 is allowed.
func EffectiveVerticalStress(totalStress, porePressure float64) (float64, error) {
	if err := atLeast(totalStress, 0, "total_stress"); err != nil {
		return 0, err
	}
	if err := finite(porePressure, "pore_pressure"); err != nil {
		return 0, err
	}
	return result(totalStress - porePressure)
}

// DarcyFlow gives Q = k i A (m^3/s).
func DarcyFlow(permeability, gradient, area float64) (float64, error) {
	if err := above(permeability, 0, "permeability"); err != nil {
		return 0, err
	}
	if err := finite(gradient, "gradient"); err != nil {
		return 0, err
	}
	if err := above(area, 0, "area"); err != nil {
		return 0, err
	}
	return result(permeability * gradient * area)
}

// SeepageVelocity gives vs = k i / n (m/s).
func SeepageVelocity(permeability, gradient, porosity float64) (float64, error) {
	if err := above(permeability, 0, "permeability"); err != nil {
		return 0, err
	}
	if err := finite(gradient, "gradient"); err != nil {
		return 0, err
	}
	if err := above(porosity, 0, "porosity"); err != nil {
		return 0, err
	}
	if porosity > 1 {
		return 0, outOfRange("porosity")
	}
	return result(permeability * gradient / porosity)
}

// CriticalHydraulicGradient gives ic = (Gs - 1)/(1 + e).
func CriticalHydraulicGradient(specificGravity, voidRatio float64) (float64, error) {
	if err := atLeast(specificGravity, 1, "specific_gravity"); err != nil {
		return 0, err
	}
	if err := atLeast(voidRatio, 0, "void_ratio"); err != nil {
		return 0, err
	}
	return result((specificGravity - 1) / (1 + voidRatio))
}

// ExitGradientSafety gives the factor ic / ie.
func ExitGradientSafety(criticalGradient, exitGradient float64) (float64, error) {
	if err := atLeast(criticalGradient, 0, "critical_gradient"); err != nil {
		return 0, err
	}
	if err := above(exitGradient, 0, "exit_gradient"); err != nil {
		return 0, err
	}
	return result(criticalGradient / exitGradient)
}

// RelativeDensityValue gives (e_max - e)/(e_max - e_min), not cut to 0 and 1.
func RelativeDensityValue(voidRatio, eMax, eMin float64) (float64, error) {
	if err := atLeast(voidRatio, 0, "void_ratio"); err != nil {
		return 0, err
	}
	if err := atLeast(eMin, 0, "e_min"); err != nil {
		return 0, err
	}
	if err := finite(eMax, "e_max"); err != nil {
		return 0, err
	}
	if eMax <= eMin {
		return 0, outOfRange("e_max")
	}
	return result((eMax - voidRatio) / (eMax - eMin))
}

// frictionAngle checks 0 <= phi < pi/2 (radians).
func frictionAngle(phi float64) error {
	if !(isFinite(phi) && phi >= 0 && phi < math.Pi/2) {
		return outOfRange("friction_angle")
	}
	return nil
}

// MohrCoulombShearStrength gives tau = c + sigma' tan(phi) (Pa); phi is in radians.
func MohrCoulombShearStrength(cohesion, effectiveStress, frictionAngleRad float64) (float64, error) {
	if err := atLeast(cohesion, 0, "cohesion"); err != nil {
		return 0, err
	}
	if err := atLeast(effectiveStress, 0, "effective_stress"); err != nil {
		return 0, err
	}
	if err := frictionAngle(frictionAngleRad); err != nil {
		return 0, err
	}
	return result(cohesion + effectiveStress*math.Tan(frictionAngleRad))
}

// MohrCoulombSafety gives the factor (c cos(phi) + p sin(phi)) / q with p, q the mean and half difference of the stresses (Pa).
func MohrCoulombSafety(majorStress, minorStress, cohesion, frictionAngleRad float64) (float64, error) {
	if err := atLeast(minorStress, 0, "minor_stress"); err != nil {
		return 0, err
	}
	if err := finite(majorStress, "major_stress"); err != nil {
		return 0, err
	}
	if majorStress <= minorStress {
		return 0, outOfRange("major_stress")
	}
	if err := atLeast(cohesion, 0, "cohesion"); err != nil {
		return 0, err
	}
	if err := frictionAngle(frictionAngleRad); err != nil {
		return 0, err
	}
	p := (majorStress + minorStress) / 2
	q := (majorStress - minorStress) / 2
	return result((cohesion*math.Cos(frictionAngleRad) + p*math.Sin(frictionAngleRad)) / q)
}

func phaseInputs(gs, e float64) error {
	if err := above(gs, 0, "specific_gravity"); err != nil {
		return err
	}
	return atLeast(e, 0, "void_ratio")
}

func waterWeight(s Settings) (float64, error) {
	if err := above(s.UnitWeightWater.value, 0, "unit_weight_water"); err != nil {
		return 0, err
	}
	return s.UnitWeightWater.value, nil
}

// UnitWeightDryWith gives Gs gw/(1 + e) (N/m^3) with the given settings.
func UnitWeightDryWith(s Settings, specificGravity, voidRatio float64) (float64, error) {
	if err := phaseInputs(specificGravity, voidRatio); err != nil {
		return 0, err
	}
	gw, err := waterWeight(s)
	if err != nil {
		return 0, err
	}
	return result(specificGravity * gw / (1 + voidRatio))
}

// UnitWeightDry gives Gs gw/(1 + e) (N/m^3) with the default settings.
func UnitWeightDry(specificGravity, voidRatio float64) (float64, error) {
	return UnitWeightDryWith(DefaultSettings(), specificGravity, voidRatio)
}

// UnitWeightMoistWith gives (Gs + S e) gw/(1 + e) (N/m^3) with the given settings.
func UnitWeightMoistWith(s Settings, specificGravity, voidRatio, saturation float64) (float64, error) {
	if err := phaseInputs(specificGravity, voidRatio); err != nil {
		return 0, err
	}
	if err := atLeast(saturation, 0, "saturation"); err != nil {
		return 0, err
	}
	if saturation > 1 {
		return 0, outOfRange("saturation")
	}
	gw, err := waterWeight(s)
	if err != nil {
		return 0, err
	}
	return result((specificGravity + saturation*voidRatio) * gw / (1 + voidRatio))
}

// UnitWeightMoist gives (Gs + S e) gw/(1 + e) (N/m^3) with the default settings.
func UnitWeightMoist(specificGravity, voidRatio, saturation float64) (float64, error) {
	return UnitWeightMoistWith(DefaultSettings(), specificGravity, voidRatio, saturation)
}

// UnitWeightSaturatedWith gives (Gs + e) gw/(1 + e) (N/m^3) with the given settings.
func UnitWeightSaturatedWith(s Settings, specificGravity, voidRatio float64) (float64, error) {
	if err := phaseInputs(specificGravity, voidRatio); err != nil {
		return 0, err
	}
	gw, err := waterWeight(s)
	if err != nil {
		return 0, err
	}
	return result((specificGravity + voidRatio) * gw / (1 + voidRatio))
}

// UnitWeightSaturated gives (Gs + e) gw/(1 + e) (N/m^3) with the default settings.
func UnitWeightSaturated(specificGravity, voidRatio float64) (float64, error) {
	return UnitWeightSaturatedWith(DefaultSettings(), specificGravity, voidRatio)
}

// UnitWeightBuoyantWith gives the saturated unit weight minus gw (N/m^3) with the given settings.
func UnitWeightBuoyantWith(s Settings, specificGravity, voidRatio float64) (float64, error) {
	sat, err := UnitWeightSaturatedWith(s, specificGravity, voidRatio)
	if err != nil {
		return 0, err
	}
	return result(sat - s.UnitWeightWater.value)
}

// UnitWeightBuoyant gives the saturated unit weight minus gw (N/m^3) with the default settings.
func UnitWeightBuoyant(specificGravity, voidRatio float64) (float64, error) {
	return UnitWeightBuoyantWith(DefaultSettings(), specificGravity, voidRatio)
}
