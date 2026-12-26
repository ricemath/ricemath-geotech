package geotech

// plain maps the C name (without the prefix) of each ported function to its Go function.
var plain = map[string]func(...float64) (float64, error){
	"void_ratio_from_porosity":      wrap1(VoidRatioFromPorosity),
	"porosity_from_void_ratio":      wrap1(PorosityFromVoidRatio),
	"void_ratio_from_volumes":       wrap2(VoidRatioFromVolumes),
	"porosity_from_volumes":         wrap2(PorosityFromVolumes),
	"degree_of_saturation":          wrap2(DegreeOfSaturation),
	"water_content":                 wrap2(WaterContent),
	"saturation_from_water_content": wrap3(SaturationFromWaterContent),
	"darcy_velocity":                wrap2(DarcyVelocity),
	"effective_vertical_stress":     wrap2(EffectiveVerticalStress),
	"darcy_flow":                    wrap3(DarcyFlow),
	"seepage_velocity":              wrap3(SeepageVelocity),
	"critical_hydraulic_gradient":   wrap2(CriticalHydraulicGradient),
	"exit_gradient_safety":          wrap2(ExitGradientSafety),
	"relative_density_value":        wrap3(RelativeDensityValue),
	"mohr_coulomb_shear_strength":   wrap3(MohrCoulombShearStrength),
	"mohr_coulomb_safety":           wrap4(MohrCoulombSafety),
	"unit_weight_dry":               wrap2(UnitWeightDry),
	"unit_weight_moist":             wrap3(UnitWeightMoist),
	"unit_weight_saturated":         wrap2(UnitWeightSaturated),
	"unit_weight_buoyant":           wrap2(UnitWeightBuoyant),
}

func wrap1(f func(float64) (float64, error)) func(...float64) (float64, error) {
	return func(a ...float64) (float64, error) { return f(a[0]) }
}

func wrap2(f func(a, b float64) (float64, error)) func(...float64) (float64, error) {
	return func(a ...float64) (float64, error) { return f(a[0], a[1]) }
}

func wrap3(f func(a, b, c float64) (float64, error)) func(...float64) (float64, error) {
	return func(a ...float64) (float64, error) { return f(a[0], a[1], a[2]) }
}

// Names gives the C names of the ported plain functions.
func Names() []string {
	var out []string
	for k := range plain {
		out = append(out, k)
	}
	return out
}

// Call runs a ported function by its C name.
func Call(name string, args ...float64) (float64, error, bool) {
	f, ok := plain[name]
	if !ok {
		return 0, nil, false
	}
	v, err := f(args...)
	return v, err, true
}

func wrap4(f func(a, b, c, d float64) (float64, error)) func(...float64) (float64, error) {
	return func(a ...float64) (float64, error) { return f(a[0], a[1], a[2], a[3]) }
}
