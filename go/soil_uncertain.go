package geotech

// UnitWeightsUResult holds the four unit weights with their standard deviations.
type UnitWeightsUResult struct {
	Dry, Moist, Saturated, Buoyant Uncertain
}

// UnitWeightsU gives the four unit weights with standard deviations. Each result has its own standard deviation:
// the results share their inputs, so use the Propagate form of a single weight when the correlation matters.
func UnitWeightsU(s Settings, gs, e, sat Measured) (UnitWeightsUResult, error) {
	var r UnitWeightsUResult
	var err error
	if r.Dry, err = UnitWeightDryU(s, gs, e); err != nil {
		return UnitWeightsUResult{}, err
	}
	if r.Moist, err = UnitWeightMoistU(s, gs, e, sat); err != nil {
		return UnitWeightsUResult{}, err
	}
	if r.Saturated, err = UnitWeightSaturatedU(s, gs, e); err != nil {
		return UnitWeightsUResult{}, err
	}
	if r.Buoyant, err = UnitWeightBuoyantU(s, gs, e); err != nil {
		return UnitWeightsUResult{}, err
	}
	return r, nil
}

// SeepageU holds the three results of Darcy's law with standard deviations.
type SeepageU struct {
	Velocity, Flow, SeepageVelocity Uncertain
}

// DarcySeepageU gives the three results of Darcy's law with standard deviations. Each result has its own
// standard deviation; use the Propagate form of a single result when the correlation between results matters.
func DarcySeepageU(k, i, area, porosity Measured) (SeepageU, error) {
	var r SeepageU
	var err error
	if r.Velocity, err = DarcyVelocityU(k, i); err != nil {
		return SeepageU{}, err
	}
	if r.Flow, err = DarcyFlowU(k, i, area); err != nil {
		return SeepageU{}, err
	}
	if r.SeepageVelocity, err = SeepageVelocityU(k, i, porosity); err != nil {
		return SeepageU{}, err
	}
	return r, nil
}
