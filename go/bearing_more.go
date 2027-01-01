package geotech

import "math"

// GroundwaterCorrection is the surcharge and the unit weight for the width term after the groundwater correction.
type GroundwaterCorrection struct {
	// Surcharge is the surcharge at the base (Pa); Weight is the unit weight for the width term (N/m^3).
	Surcharge, Weight float64
}

// evalGroundwater has the inputs gamma, gamma_sat, df, b, dw and the unit weight of water (last).
func evalGroundwater(x []dual) ([2]dual, error) {
	if err := positive(x[0].v, "gamma"); err != nil {
		return [2]dual{}, err
	}
	if err := positive(x[5].v, "unit_weight_water"); err != nil {
		return [2]dual{}, err
	}
	if !(isFinite(x[1].v) && x[1].v > x[5].v) {
		return [2]dual{}, outOfRange("gamma_sat")
	}
	if err := firstError(nonneg(x[2].v, "df"), positive(x[3].v, "b"), nonneg(x[4].v, "dw")); err != nil {
		return [2]dual{}, err
	}
	gamma, gsat, df, b, dw, gw := x[0], x[1], x[2], x[3], x[4], x[5]
	buoyant := gsat.sub(gw)
	var out [2]dual
	switch {
	case dw.v <= df.v:
		out = [2]dual{gamma.mul(dw).add(buoyant.mul(df.sub(dw))), buoyant}
	case dw.v < df.v+b.v:
		out = [2]dual{gamma.mul(df), buoyant.add(dw.sub(df).div(b).mul(gamma.sub(buoyant)))}
	default:
		out = [2]dual{gamma.mul(df), gamma}
	}
	s, err := finiteD(out[0], "surcharge")
	if err != nil {
		return [2]dual{}, err
	}
	w, err := finiteD(out[1], "weight")
	if err != nil {
		return [2]dual{}, err
	}
	return [2]dual{s, w}, nil
}

// GroundwaterBearingCorrection gives the surcharge and the unit weight for the width term when the water table
// is at depth dw (m); gamma and gammaSat are the unit weights above and below the water (N/m^3), df the depth
// of the footing and b its width (m). It uses the default settings.
func GroundwaterBearingCorrection(gamma, gammaSat, df, b, dw float64) (GroundwaterCorrection, error) {
	return GroundwaterBearingCorrectionWith(DefaultSettings(), gamma, gammaSat, df, b, dw)
}

// GroundwaterBearingCorrectionWith is GroundwaterBearingCorrection with the settings of the caller
// (unit_weight_water).
func GroundwaterBearingCorrectionWith(s Settings, gamma, gammaSat, df, b, dw float64) (GroundwaterCorrection, error) {
	r, err := evalGroundwater(consts(gamma, gammaSat, df, b, dw, s.UnitWeightWater.value))
	if err != nil {
		return GroundwaterCorrection{}, err
	}
	return GroundwaterCorrection{Surcharge: r[0].v, Weight: r[1].v}, nil
}

// GroundwaterPropagated holds the Propagate results of the groundwater correction.
type GroundwaterPropagated struct {
	Surcharge, Weight Propagated
}

// GroundwaterBearingCorrectionPropagate gives the surcharge and the weight with their standard deviations and
// gradients for the inputs gamma, gamma_sat, df, b, dw. The standard deviation of unit_weight_water is part of
// the result. Give corr as nil for inputs that are not correlated.
func GroundwaterBearingCorrectionPropagate(s Settings, values, stdDevs []float64, corr [][]float64) (GroundwaterPropagated, error) {
	if err := checkLens(5, values, stdDevs); err != nil {
		return GroundwaterPropagated{}, err
	}
	v := append(append([]float64{}, values...), s.UnitWeightWater.value)
	sd := append(append([]float64{}, stdDevs...), s.UnitWeightWater.stdDev)
	names := []string{"gamma", "gamma_sat", "df", "b", "dw", "unit_weight_water"}
	limits := []Limit{limMinPos, limMinPos, limPos, limMinPos, limPos}
	one := func(i int) (Propagated, error) {
		return runBearing(5, v, sd, corr, names, limits, func(x []dual) (bout, error) {
			r, err := evalGroundwater(x)
			if err != nil {
				return bout{}, err
			}
			return bout{q: r[i]}, nil
		})
	}
	var r GroundwaterPropagated
	var err error
	if r.Surcharge, err = one(0); err != nil {
		return GroundwaterPropagated{}, err
	}
	if r.Weight, err = one(1); err != nil {
		return GroundwaterPropagated{}, err
	}
	return r, nil
}

// GroundwaterU holds the two results of the groundwater correction with standard deviations.
type GroundwaterU struct {
	Surcharge, Weight Uncertain
}

// GroundwaterBearingCorrectionU is the Propagate form with a standard deviation for each input.
func GroundwaterBearingCorrectionU(s Settings, gamma, gammaSat, df, b, dw Measured) (GroundwaterU, error) {
	v, sd := measuredSplit(gamma, gammaSat, df, b, dw)
	p, err := GroundwaterBearingCorrectionPropagate(s, v, sd, nil)
	if err != nil {
		return GroundwaterU{}, err
	}
	return GroundwaterU{Surcharge: p.Surcharge.Output, Weight: p.Weight.Output}, nil
}

// EffectiveFooting is the effective width and length of a footing with an eccentric load (m).
type EffectiveFooting struct {
	B, L float64
}

// EffectiveFootingOf gives B - 2 eB and L - 2 eL for the width b, the length l and the eccentricities eB and eL
// (m). The result must be above 0.
func EffectiveFootingOf(b, l, eB, eL float64) (EffectiveFooting, error) {
	if err := firstError(positive(b, "b"), positive(l, "l"), nonneg(eB, "e_b"), nonneg(eL, "e_l")); err != nil {
		return EffectiveFooting{}, err
	}
	r := EffectiveFooting{B: b - 2*eB, L: l - 2*eL}
	if r.B > 0 && r.L > 0 {
		return r, nil
	}
	return EffectiveFooting{}, outOfRange("e_b")
}

// EffectiveFootingUResult holds the effective width and length with standard deviations.
type EffectiveFootingUResult struct {
	B, L Uncertain
}

// EffectiveFootingU is the U form of EffectiveFootingOf: the standard deviation of each result is
// sqrt(sd_b^2 + 4 sd_e^2) for the inputs that are not correlated.
func EffectiveFootingU(b, l, eB, eL Measured) (EffectiveFootingUResult, error) {
	f, err := EffectiveFootingOf(b.value, l.value, eB.value, eL.value)
	if err != nil {
		return EffectiveFootingUResult{}, err
	}
	for _, m := range []struct {
		m Measured
		n string
	}{{b, "b"}, {l, "l"}, {eB, "e_b"}, {eL, "e_l"}} {
		if !(isFinite(m.m.stdDev) && m.m.stdDev >= 0) {
			return EffectiveFootingUResult{}, &UncertainError{Kind: UncertainBadStdDev, Input: m.n}
		}
	}
	w := func(a, e Measured, v float64) Uncertain {
		return Uncertain{Value: v, StdDev: math.Sqrt(a.stdDev*a.stdDev + 4*e.stdDev*e.stdDev)}
	}
	return EffectiveFootingUResult{B: w(b, eB, f.B), L: w(l, eL, f.L)}, nil
}

// EffectiveFootingPropagated holds the Propagate results of EffectiveFootingOf.
type EffectiveFootingPropagated struct {
	B, L Propagated
}

// EffectiveFootingPropagate gives the effective width and length with standard deviations and gradients for the
// inputs b, l, e_b, e_l. Give corr as nil for inputs that are not correlated.
func EffectiveFootingPropagate(values, stdDevs []float64, corr [][]float64) (EffectiveFootingPropagated, error) {
	if err := checkLens(4, values, stdDevs); err != nil {
		return EffectiveFootingPropagated{}, err
	}
	f, err := EffectiveFootingOf(values[0], values[1], values[2], values[3])
	if err != nil {
		return EffectiveFootingPropagated{}, err
	}
	for i, n := range []string{"b", "l", "e_b", "e_l"} {
		if !(isFinite(stdDevs[i]) && stdDevs[i] >= 0) {
			return EffectiveFootingPropagated{}, &UncertainError{Kind: UncertainBadStdDev, Input: n}
		}
	}
	if corr != nil {
		if len(corr) != 4 {
			return EffectiveFootingPropagated{}, badCorrelation("is not square")
		}
		if err := CheckCorrelation(corr); err != nil {
			return EffectiveFootingPropagated{}, err
		}
	}
	sd := func(g [4]float64) float64 {
		variance := 0.0
		for i := 0; i < 4; i++ {
			for j := 0; j < 4; j++ {
				r := 0.0
				switch {
				case corr != nil:
					r = corr[i][j]
				case i == j:
					r = 1
				}
				variance += g[i] * g[j] * stdDevs[i] * stdDevs[j] * r
			}
		}
		if isFinite(variance) {
			return math.Sqrt(math.Max(variance, 0))
		}
		return varianceStdDev(g[:], stdDevs, corr)
	}
	gb, gl := [4]float64{1, 0, -2, 0}, [4]float64{0, 1, 0, -2}
	return EffectiveFootingPropagated{
		B: Propagated{Output: Uncertain{Value: f.B, StdDev: sd(gb)}, Gradient: gb[:]},
		L: Propagated{Output: Uncertain{Value: f.L, StdDev: sd(gl)}, Gradient: gl[:]},
	}, nil
}

func evalGross(x []dual) (dual, error) {
	if err := firstError(nonneg(x[0].v, "q_ult"), positive(x[1].v, "q_applied")); err != nil {
		return dual{}, err
	}
	return finiteD(x[0].div(x[1]), "factor")
}

func evalNet(x []dual) (dual, error) {
	if err := firstError(nonneg(x[0].v, "q_ult"), nonneg(x[2].v, "q0")); err != nil {
		return dual{}, err
	}
	if !(isFinite(x[1].v) && x[1].v > x[2].v) {
		return dual{}, outOfRange("q_applied")
	}
	return finiteD(x[0].sub(x[2]).div(x[1].sub(x[2])), "factor")
}

// GrossFactorOfSafety gives q_ult/q_applied (Pa over Pa). qApplied must be above 0.
func GrossFactorOfSafety(qUlt, qApplied float64) (float64, error) {
	r, err := evalGross(consts(qUlt, qApplied))
	return r.v, err
}

// NetFactorOfSafety gives (q_ult - q0)/(q_applied - q0). q0 is the overburden stress at the base (Pa);
// qApplied must be above q0.
func NetFactorOfSafety(qUlt, qApplied, q0 float64) (float64, error) {
	r, err := evalNet(consts(qUlt, qApplied, q0))
	return r.v, err
}

// GrossFactorOfSafetyPropagate gives the factor with its standard deviation and the gradient for the inputs
// q_ult, q_applied. Give corr as nil for inputs that are not correlated.
func GrossFactorOfSafetyPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if err := checkLens(2, values, stdDevs); err != nil {
		return Propagated{}, err
	}
	return runBearing(2, values, stdDevs, corr, []string{"q_ult", "q_applied"}, []Limit{limPos, limMinPos},
		func(x []dual) (bout, error) {
			r, err := evalGross(x)
			return bout{q: r}, err
		})
}

// GrossFactorOfSafetyU is the Propagate form with a standard deviation for each input.
func GrossFactorOfSafetyU(qUlt, qApplied Measured) (Uncertain, error) {
	v, sd := measuredSplit(qUlt, qApplied)
	p, err := GrossFactorOfSafetyPropagate(v, sd, nil)
	return p.Output, err
}

// NetFactorOfSafetyPropagate gives the factor with its standard deviation and the gradient for the inputs
// q_ult, q_applied, q0. Give corr as nil for inputs that are not correlated.
func NetFactorOfSafetyPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if err := checkLens(3, values, stdDevs); err != nil {
		return Propagated{}, err
	}
	return runBearing(3, values, stdDevs, corr, []string{"q_ult", "q_applied", "q0"}, []Limit{limPos, limPos, limPos},
		func(x []dual) (bout, error) {
			r, err := evalNet(x)
			return bout{q: r}, err
		})
}

// NetFactorOfSafetyU is the Propagate form with a standard deviation for each input.
func NetFactorOfSafetyU(qUlt, qApplied, q0 Measured) (Uncertain, error) {
	v, sd := measuredSplit(qUlt, qApplied, q0)
	p, err := NetFactorOfSafetyPropagate(v, sd, nil)
	return p.Output, err
}
