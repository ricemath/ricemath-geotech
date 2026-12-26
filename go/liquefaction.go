package geotech

import "math"

// MsfSet is a named exponent of the magnitude scaling factor MSF = (M/7.5)^n.
type MsfSet struct {
	// Key is the name of the set.
	Key string
	// Citation is the source and the locator.
	Citation string
	// N is the exponent.
	N float64
	// ValidMaxM is the highest magnitude of the stated range (+Inf when the source states none).
	ValidMaxM float64
}

// MsfSetKeys are the keys of the named sets.
var MsfSetKeys = []string{"nceer_msf_lower", "nceer_msf_upper"}

// NCEERLower is the lower bound of the 1996 NCEER workshop range: n = -2.56, used for every magnitude.
var NCEERLower = MsfSet{
	Key:       "nceer_msf_lower",
	Citation:  "NIST GCR 99-777 (PB99117897), section 2.4.1, Eq. 2.13 with n = -2.56; read: direct",
	N:         -64.0 / 25.0,
	ValidMaxM: math.Inf(1),
}

// NCEERUpper is the upper bound of the 1996 NCEER workshop range: n = -3.3, for M at or below 7.5.
var NCEERUpper = MsfSet{
	Key:       "nceer_msf_upper",
	Citation:  "NIST GCR 99-777 (PB99117897), section 2.4.1, Eq. 2.13 with n = -3.3 (M at or below 7.5); read: direct",
	N:         -33.0 / 10.0,
	ValidMaxM: 7.5,
}

// MsfSetByKey finds a named set; the second result is false for an unknown key.
func MsfSetByKey(key string) (MsfSet, bool) {
	switch key {
	case NCEERLower.Key:
		return NCEERLower, true
	case NCEERUpper.Key:
		return NCEERUpper, true
	}
	return MsfSet{}, false
}

// MagnitudeScalingFactorSet gives the magnitude scaling factor with a named exponent set. The magnitude must be
// at most the upper end of the range of the set.
func MagnitudeScalingFactorSet(m float64, set MsfSet) (float64, error) {
	if m > set.ValidMaxM {
		return 0, outOfRange("m")
	}
	return MagnitudeScalingFactor(m, set.N)
}

var csrNames = []string{"equivalent_stress_fraction", "a_max_over_g", "sigma_v", "sigma_v_eff", "r_d"}
var csrLimits = []Limit{limUnit, limPos, limPos, limPos, limUnit}

func evalCyclicStressRatio(_ Settings, v []float64) (evalResult, error) {
	f, a, sv, sve, rd := v[0], v[1], v[2], v[3], v[4]
	if !(isFinite(f) && f > 0 && f <= 1) {
		return evalResult{}, outOfRange("equivalent_stress_fraction")
	}
	if err := atLeast(a, 0, "a_max_over_g"); err != nil {
		return evalResult{}, err
	}
	if err := above(sv, 0, "sigma_v"); err != nil {
		return evalResult{}, err
	}
	if err := above(sve, 0, "sigma_v_eff"); err != nil {
		return evalResult{}, err
	}
	if !(isFinite(rd) && rd >= 0 && rd <= 1) {
		return evalResult{}, outOfRange("r_d")
	}
	r := sv / sve
	return evalOK(f*a*r*rd, []float64{a * r * rd, f * r * rd, f * a * rd / sve, -f * a * sv * rd / (sve * sve), f * a * r}, 0)
}

// CyclicStressRatio gives CSR = f a/g (sigma_v/sigma_v') r_d with the default equivalent_stress_fraction
// f = 0.65. sigmaV and sigmaVEff are in Pa; the other arguments and the result have no unit.
func CyclicStressRatio(aMaxOverG, sigmaV, sigmaVEff, rD float64) (float64, error) {
	return CyclicStressRatioWith(DefaultSettings(), aMaxOverG, sigmaV, sigmaVEff, rD)
}

// CyclicStressRatioWith is CyclicStressRatio with the settings of the caller (equivalent_stress_fraction).
func CyclicStressRatioWith(s Settings, aMaxOverG, sigmaV, sigmaVEff, rD float64) (float64, error) {
	e, err := evalCyclicStressRatio(s, []float64{s.EquivalentStressFraction.value, aMaxOverG, sigmaV, sigmaVEff, rD})
	if err != nil {
		return 0, err
	}
	return e.value, nil
}

// CyclicStressRatioU is CyclicStressRatio with a standard deviation for each input; the fraction is exact.
func CyclicStressRatioU(aMaxOverG, sigmaV, sigmaVEff, rD Measured) (Uncertain, error) {
	return CyclicStressRatioWithU(DefaultSettings(), aMaxOverG, sigmaV, sigmaVEff, rD)
}

// CyclicStressRatioWithU is CyclicStressRatioU with the settings of the caller; their standard deviation counts.
func CyclicStressRatioWithU(s Settings, aMaxOverG, sigmaV, sigmaVEff, rD Measured) (Uncertain, error) {
	f := s.EquivalentStressFraction
	prop, err := CyclicStressRatioPropagate(
		[]float64{f.value, aMaxOverG.value, sigmaV.value, sigmaVEff.value, rD.value},
		[]float64{f.stdDev, aMaxOverG.stdDev, sigmaV.stdDev, sigmaVEff.stdDev, rD.stdDev}, nil)
	if err != nil {
		return Uncertain{}, err
	}
	return prop.Output, nil
}

// CyclicStressRatioPropagate is the low-level form. The slices have 5 entries, in the order
// equivalent_stress_fraction, a_max_over_g, sigma_v, sigma_v_eff, r_d. Give corr as nil for inputs that are not correlated.
func CyclicStressRatioPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if len(values) != 5 {
		return Propagated{}, outOfRange("values")
	}
	return propagate(DefaultSettings(), values, stdDevs, corr, csrNames, csrLimits, evalCyclicStressRatio)
}
