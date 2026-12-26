package geotech

import "math"

// UnitWeights holds the four unit weights (N/m^3).
type UnitWeights struct {
	Dry, Moist, Saturated, Buoyant float64
}

// UnitWeightsWith gives the four unit weights with the given settings.
func UnitWeightsWith(s Settings, gs, e, sat float64) (UnitWeights, error) {
	var r UnitWeights
	var err error
	if r.Dry, err = UnitWeightDryWith(s, gs, e); err != nil {
		return UnitWeights{}, err
	}
	if r.Moist, err = UnitWeightMoistWith(s, gs, e, sat); err != nil {
		return UnitWeights{}, err
	}
	if r.Saturated, err = UnitWeightSaturatedWith(s, gs, e); err != nil {
		return UnitWeights{}, err
	}
	if r.Buoyant, err = UnitWeightBuoyantWith(s, gs, e); err != nil {
		return UnitWeights{}, err
	}
	return r, nil
}

// UnitWeightsOf gives the four unit weights with the default settings.
func UnitWeightsOf(gs, e, sat float64) (UnitWeights, error) {
	return UnitWeightsWith(DefaultSettings(), gs, e, sat)
}

// RelativeDensityResult is a relative density and the flag for a value outside 0 to 1.
type RelativeDensityResult struct {
	Value         float64
	OutsideLimits bool
}

// RelativeDensity gives (e_max - e)/(e_max - e_min); a value outside 0 to 1 is flagged, not cut.
func RelativeDensity(e, eMax, eMin float64) (RelativeDensityResult, error) {
	v, err := RelativeDensityValue(e, eMax, eMin)
	if err != nil {
		return RelativeDensityResult{}, err
	}
	return RelativeDensityResult{Value: v, OutsideLimits: !(v >= 0 && v <= 1)}, nil
}

// StressProfile holds total stress, pore pressure and effective stress (Pa).
type StressProfile struct {
	Total, Pore, Effective float64
}

// LayeredVerticalStressWith gives the stresses at depth z (m) in layers, with the given settings.
// Give math.Inf(1) as the water depth for a profile with no water table.
func LayeredVerticalStressWith(s Settings, thickness, unitWeight []float64, waterDepth, z float64) (StressProfile, error) {
	if len(thickness) == 0 || len(thickness) != len(unitWeight) {
		return StressProfile{}, outOfRange("thickness")
	}
	if math.IsNaN(waterDepth) || waterDepth < 0 {
		return StressProfile{}, outOfRange("water_depth")
	}
	gw, err := waterWeight(s)
	if err != nil {
		return StressProfile{}, err
	}
	top, total := 0.0, 0.0
	for i, h := range thickness {
		if err := above(h, 0, "thickness"); err != nil {
			return StressProfile{}, err
		}
		if err := above(unitWeight[i], 0, "unit_weight"); err != nil {
			return StressProfile{}, err
		}
		inside := math.Min(math.Max(z-top, 0), h)
		total += inside * unitWeight[i]
		top += h
	}
	if !(isFinite(z) && z >= 0 && z <= top) {
		return StressProfile{}, outOfRange("z")
	}
	pore := gw * math.Max(z-waterDepth, 0)
	if !isFinite(total) || !isFinite(pore) {
		return StressProfile{}, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	return StressProfile{Total: total, Pore: pore, Effective: total - pore}, nil
}

// LayeredVerticalStress gives the stresses at depth z with the default settings.
func LayeredVerticalStress(thickness, unitWeight []float64, waterDepth, z float64) (StressProfile, error) {
	return LayeredVerticalStressWith(DefaultSettings(), thickness, unitWeight, waterDepth, z)
}

// Seepage holds Darcy velocity, flow and seepage velocity.
type Seepage struct {
	Velocity, Flow, SeepageVelocity float64
}

// DarcySeepage gives k i, k i A and k i/n.
func DarcySeepage(k, i, area, porosity float64) (Seepage, error) {
	var r Seepage
	var err error
	if r.Velocity, err = DarcyVelocity(k, i); err != nil {
		return Seepage{}, err
	}
	if r.Flow, err = DarcyFlow(k, i, area); err != nil {
		return Seepage{}, err
	}
	if r.SeepageVelocity, err = SeepageVelocity(k, i, porosity); err != nil {
		return Seepage{}, err
	}
	return r, nil
}

// EquivalentPermeabilityResult is the permeability along and across layers (m/s).
type EquivalentPermeabilityResult struct {
	Along, Across float64
}

// EquivalentPermeability gives sum(k h)/sum(h) and sum(h)/sum(h/k) for the layers.
func EquivalentPermeability(thickness, k []float64) (EquivalentPermeabilityResult, error) {
	if len(thickness) == 0 || len(thickness) != len(k) {
		return EquivalentPermeabilityResult{}, outOfRange("thickness")
	}
	hSum, kh, resistance := 0.0, 0.0, 0.0
	for i, h := range thickness {
		if err := above(h, 0, "thickness"); err != nil {
			return EquivalentPermeabilityResult{}, err
		}
		if err := above(k[i], 0, "permeability"); err != nil {
			return EquivalentPermeabilityResult{}, err
		}
		hSum += h
		kh += k[i] * h
		resistance += h / k[i]
	}
	r := EquivalentPermeabilityResult{Along: kh / hSum, Across: hSum / resistance}
	if !isFinite(r.Along) || !isFinite(r.Across) || !(r.Across > 0) {
		return EquivalentPermeabilityResult{}, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	return r, nil
}
