package geotech

import "math"

// Slice is one slice of a slip mass. The same type holds the values, the standard deviations and the gradient of
// one slice. Weight is in N per m of slope length; Width in m; Alpha (the angle of the base to the horizontal) in
// rad, positive when the base falls in the direction of the slide; U (pore pressure at the base) and C in Pa; Phi
// in rad.
type Slice struct {
	Weight, Width, Alpha, U, C, Phi float64
}

func (s Slice) array() [6]float64 { return [6]float64{s.Weight, s.Width, s.Alpha, s.U, s.C, s.Phi} }

func sliceOf(a [6]float64) Slice { return Slice{a[0], a[1], a[2], a[3], a[4], a[5]} }

// BishopOutcome is the result of a Bishop iteration.
type BishopOutcome struct {
	// Factor is the safety factor at the last iteration.
	Factor float64
	// Iterations is the number of iterations that were done.
	Iterations int
	// Converged is true when the change of the last step was within the tolerance.
	Converged bool
	// LowMa is true when m_a is below 0.2 for a slice (the result is not reliable).
	LowMa bool
}

const mALimit = 0.2

func checkSlices(slices []Slice) error {
	if len(slices) == 0 {
		return outOfRange("slices")
	}
	driving := 0.0
	for _, s := range slices {
		if err := atLeast(s.Weight, 0, "weight"); err != nil {
			return err
		}
		if err := above(s.Width, 0, "width"); err != nil {
			return err
		}
		if !(isFinite(s.Alpha) && s.Alpha > -math.Pi/2 && s.Alpha < math.Pi/2) {
			return outOfRange("alpha")
		}
		if err := atLeast(s.U, 0, "u"); err != nil {
			return err
		}
		if err := atLeast(s.C, 0, "c"); err != nil {
			return err
		}
		if !(isFinite(s.Phi) && s.Phi >= 0 && s.Phi < math.Pi/2) {
			return outOfRange("phi")
		}
		driving += s.Weight * math.Sin(s.Alpha)
	}
	if !(driving > 0) {
		return outOfRange("slices") // no driving moment: the factor is not defined
	}
	return nil
}

func drivingSum(slices []Slice) float64 {
	d := 0.0
	for _, s := range slices {
		d += s.Weight * math.Sin(s.Alpha)
	}
	return d
}

// FelleniusSlices gives the safety factor of a slip mass by the ordinary method of slices (Fellenius):
// F = sum(c l + (W cos a - u l) tan phi) / sum(W sin a) with the base length l = b / cos a.
// Range: weight >= 0, width > 0, -pi/2 < alpha < pi/2, u >= 0, c >= 0, 0 <= phi < pi/2, at least one slice, and
// sum(W sin a) > 0.
func FelleniusSlices(slices []Slice) (float64, error) {
	if err := checkSlices(slices); err != nil {
		return 0, err
	}
	num, den := 0.0, 0.0
	for _, s := range slices {
		l := s.Width / math.Cos(s.Alpha)
		num += s.C*l + (s.Weight*math.Cos(s.Alpha)-s.U*l)*math.Tan(s.Phi)
		den += s.Weight * math.Sin(s.Alpha)
	}
	return result(num / den)
}

// slicePartials gives the derivatives of the resisting term and the driving term of one slice
// (weight, width, alpha, u, c, phi, and the factor F for the last entry of the resisting term).
type slicePartials func(s Slice) (dResist [7]float64, dDrive [6]float64)

func felleniusPartials(s Slice) ([7]float64, [6]float64) {
	sa, ca, tp := math.Sin(s.Alpha), math.Cos(s.Alpha), math.Tan(s.Phi)
	l := s.Width / ca
	dl := s.Width * sa / (ca * ca)
	r := [7]float64{
		ca * tp,
		(s.C - s.U*tp) / ca,
		dl*(s.C-s.U*tp) - s.Weight*sa*tp,
		-l * tp,
		l,
		(s.Weight*ca - s.U*l) * (1 + tp*tp),
		0,
	}
	return r, [6]float64{sa, 0, s.Weight * ca, 0, 0, 0}
}

func bishopPartials(f float64) slicePartials {
	return func(s Slice) ([7]float64, [6]float64) {
		sa, ca, tp := math.Sin(s.Alpha), math.Cos(s.Alpha), math.Tan(s.Phi)
		ma := ca + sa*tp/f
		num := s.C*s.Width + (s.Weight-s.U*s.Width)*tp
		dMaA := -sa + ca*tp/f
		sec := 1 + tp*tp
		r := [7]float64{
			tp / ma,
			(s.C - s.U*tp) / ma,
			-num * dMaA / (ma * ma),
			-s.Width * tp / ma,
			s.Width / ma,
			(s.Weight-s.U*s.Width)*sec/ma - num*(sa/f)*sec/(ma*ma),
			num * sa * tp / (f * f * ma * ma),
		}
		return r, [6]float64{sa, 0, s.Weight * ca, 0, 0, 0}
	}
}

func slicesUncertain(slices, stdDevs, gradient []Slice, value, denominator float64, partial slicePartials,
	fPartial float64, lowMa bool) (Uncertain, error) {
	if len(stdDevs) != len(slices) {
		return Uncertain{}, outOfRange("std_devs")
	}
	if gradient != nil && len(gradient) != len(slices) {
		return Uncertain{}, outOfRange("gradient")
	}
	variance := 0.0
	allGradient := make([]float64, 0, len(slices)*6)
	allStdDevs := make([]float64, 0, len(slices)*6)
	for i, s := range slices {
		sd := stdDevs[i].array()
		for _, v := range sd {
			if !(isFinite(v) && v >= 0) {
				return Uncertain{}, &UncertainError{Kind: UncertainBadStdDev, Input: "slices"}
			}
		}
		dr, dd := partial(s)
		var g [6]float64
		for k := 0; k < 6; k++ {
			g[k] = (dr[k] - value*dd[k]) / denominator / fPartial
			variance += g[k] * g[k] * sd[k] * sd[k]
			allGradient = append(allGradient, g[k])
			allStdDevs = append(allStdDevs, sd[k])
			if !isFinite(g[k]) {
				return Uncertain{}, &UncertainError{Kind: UncertainUnavailable, Reason: "the derivative is not finite at this point"}
			}
		}
		if gradient != nil {
			gradient[i] = sliceOf(g)
		}
	}
	stdDev := math.Sqrt(variance)
	if !isFinite(variance) {
		stdDev = varianceStdDev(allGradient, allStdDevs, nil)
	}
	out := Uncertain{Value: value, StdDev: stdDev}
	if lowMa {
		out.Warning = &Warning{Kind: NearLimit, Input: "alpha"}
	}
	return out, nil
}

// FelleniusSlicesU is FelleniusSlices with a standard deviation for each value of each slice (independent).
func FelleniusSlicesU(slices, stdDevs []Slice) (Uncertain, error) {
	return felleniusRun(slices, stdDevs, nil)
}

// FelleniusSlicesPropagate is the low-level form: it also writes the exact gradient of F for each slice into gradient.
func FelleniusSlicesPropagate(slices, stdDevs, gradient []Slice) (Uncertain, error) {
	if gradient == nil {
		gradient = []Slice{}
	}
	return felleniusRun(slices, stdDevs, gradient)
}

func felleniusRun(slices, stdDevs, gradient []Slice) (Uncertain, error) {
	f, err := FelleniusSlices(slices)
	if err != nil {
		return Uncertain{}, err
	}
	return slicesUncertain(slices, stdDevs, gradient, f, drivingSum(slices), felleniusPartials, 1, false)
}

func bishopValue(slices []Slice, f float64) (float64, bool) {
	num, den, low := 0.0, 0.0, false
	for _, s := range slices {
		tp := math.Tan(s.Phi)
		ma := math.Cos(s.Alpha) + math.Sin(s.Alpha)*tp/f
		low = low || ma < mALimit
		num += (s.C*s.Width + (s.Weight-s.U*s.Width)*tp) / ma
		den += s.Weight * math.Sin(s.Alpha)
	}
	return num / den, low
}

// BishopSimplifiedSlices gives the safety factor by the simplified method of Bishop, by iteration:
// F = sum((c b + (W - u b) tan phi) / m_a) / sum(W sin a) with m_a = cos a + sin a tan phi / F.
// The iteration starts at the ordinary-method value (or 1 when that is not positive) and stops when the relative
// change is at most tolerance, or after maxIterations steps. Range: that of FelleniusSlices, maxIterations >= 1,
// tolerance > 0.
func BishopSimplifiedSlices(slices []Slice, maxIterations int, tolerance float64) (BishopOutcome, error) {
	if err := checkSlices(slices); err != nil {
		return BishopOutcome{}, err
	}
	if maxIterations < 1 {
		return BishopOutcome{}, outOfRange("max_iterations")
	}
	if err := above(tolerance, 0, "tolerance"); err != nil {
		return BishopOutcome{}, err
	}
	f := 1.0
	if v, err := FelleniusSlices(slices); err == nil && v > 0 {
		f = v
	}
	iterations, converged, low := 0, false, false
	for iterations < maxIterations {
		next, l := bishopValue(slices, f)
		iterations++
		low = l
		if !(isFinite(next) && next > 0) {
			return BishopOutcome{}, &Error{Kind: KindNotFinite, Argument: "result"}
		}
		done := math.Abs(next-f) <= tolerance*next
		f = next
		if done {
			converged = true
			break
		}
	}
	_, lowFinal := bishopValue(slices, f)
	return BishopOutcome{Factor: f, Iterations: iterations, Converged: converged, LowMa: low || lowFinal}, nil
}

// BishopSimplifiedSlicesU is BishopSimplifiedSlices with a standard deviation for each value of each slice.
// The derivative follows from the implicit equation F = G(F, x): dF/dx = (dG/dx) / (1 - dG/dF). The warning
// NearLimit on alpha is set when m_a is below 0.2. A result that did not converge gives an Unavailable error.
func BishopSimplifiedSlicesU(slices, stdDevs []Slice, maxIterations int, tolerance float64) (Uncertain, error) {
	return bishopRun(slices, stdDevs, maxIterations, tolerance, nil)
}

// BishopSimplifiedSlicesPropagate is the low-level form: it also writes the exact gradient of F for each slice.
func BishopSimplifiedSlicesPropagate(slices, stdDevs []Slice, maxIterations int, tolerance float64,
	gradient []Slice) (Uncertain, error) {
	if gradient == nil {
		gradient = []Slice{}
	}
	return bishopRun(slices, stdDevs, maxIterations, tolerance, gradient)
}

func bishopRun(slices, stdDevs []Slice, maxIterations int, tolerance float64, gradient []Slice) (Uncertain, error) {
	o, err := BishopSimplifiedSlices(slices, maxIterations, tolerance)
	if err != nil {
		return Uncertain{}, err
	}
	if !o.Converged {
		return Uncertain{}, &UncertainError{Kind: UncertainUnavailable, Reason: "the iteration did not converge"}
	}
	f := o.Factor
	den := drivingSum(slices)
	partial := bishopPartials(f)
	dgdf := 0.0
	for _, s := range slices {
		r, _ := partial(s)
		dgdf += r[6]
	}
	dgdf /= den
	return slicesUncertain(slices, stdDevs, gradient, f, den, partial, 1-dgdf, o.LowMa)
}

// CircleSlices cuts a circular slip surface under a straight slope into len(out) slices of equal width.
// The ground is at height `height` for x <= 0, falls at the angle beta to the toe at x = height / tan(beta), and
// is at 0 beyond. The mass slides towards +x. The circle has the centre (xc, yc) and the radius `radius`; the
// slices cover xLeft to xRight. Each slice has the weight gamma h b (h is the ground height above the base at the
// middle of the slice), the base angle alpha = asin((xc - x)/radius) at the middle, the pore pressure
// u = ru gamma h, and the given c and phi. Units: lengths in m, gamma in N/m^3, c in Pa, angles in rad.
func CircleSlices(height, beta, xc, yc, radius, xLeft, xRight, gamma, c, phi, ru float64, out []Slice) error {
	if err := above(height, 0, "height"); err != nil {
		return err
	}
	if !(beta > 0 && beta < math.Pi/2) {
		return outOfRange("beta")
	}
	if !(isFinite(xc) && isFinite(yc)) {
		return outOfRange("xc")
	}
	if err := above(radius, 0, "radius"); err != nil {
		return err
	}
	if !(isFinite(xLeft) && isFinite(xRight) && xLeft < xRight) {
		return outOfRange("x_left")
	}
	if err := above(gamma, 0, "gamma"); err != nil {
		return err
	}
	if err := atLeast(c, 0, "c"); err != nil {
		return err
	}
	if !(isFinite(phi) && phi >= 0 && phi < math.Pi/2) {
		return outOfRange("phi")
	}
	if !(isFinite(ru) && ru >= 0 && ru <= 1) {
		return outOfRange("ru")
	}
	if len(out) == 0 {
		return outOfRange("out")
	}
	width := (xRight - xLeft) / float64(len(out))
	toe := height / math.Tan(beta)
	for i := range out {
		xm := xLeft + width*(float64(i)+0.5)
		dx := xc - xm
		if !(math.Abs(dx) < radius) {
			return outOfRange("x_left")
		}
		ground := 0.0
		switch {
		case xm <= 0:
			ground = height
		case xm < toe:
			ground = height - xm*math.Tan(beta)
		}
		base := yc - math.Sqrt(radius*radius-dx*dx)
		h := ground - base
		if !(h > 0) {
			return outOfRange("x_right")
		}
		s := Slice{Weight: gamma * h * width, Width: width, Alpha: math.Asin(dx / radius), U: ru * gamma * h, C: c, Phi: phi}
		if !isFinite(s.Weight) || !isFinite(s.Alpha) || !isFinite(s.U) {
			return &Error{Kind: KindNotFinite, Argument: "result"}
		}
		out[i] = s
	}
	return nil
}
