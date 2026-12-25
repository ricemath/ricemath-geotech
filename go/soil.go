package geotech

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
