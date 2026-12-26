package geotech

import "math"

// This file ports src/settlement.rs: stress increase under loads, consolidation and settlement. Units are SI.
// No function of this module uses a setting. The plain calls, the `U` forms and the `Propagate` forms are in
// settlement_forms_gen.go; this file has the formulas and their derivatives.

const (
	// settleTiny is the stopping tolerance of a series.
	settleTiny = 1.0 / 1e20
	// settleEps is the tolerance of the Newton iteration.
	settleEps = 1.0 / 1e16
	// ringSteps is the number of intervals of the half circle for the integrals of CircularLoadStressAt.
	ringSteps = 2048
	// timeSwitch is the value of the time factor where the series of the degree of consolidation changes.
	timeSwitch = 1.0 / 5
)

// seam is a place where the formula changes: the seam is at g = 0.
type seam struct {
	g       float64
	gGrad   []float64
	altGrad []float64
	step    float64
	input   string
}

type settleEval struct {
	value float64
	grad  []float64
	seam  *seam
}

type settleFn func(v []float64) (settleEval, error)

func settleOK(value float64, grad []float64) (settleEval, error) {
	if !isFinite(value) {
		return settleEval{}, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	return settleEval{value: value, grad: grad}, nil
}

func settleVariance(grad, stdDevs []float64, corr [][]float64) float64 {
	v := 0.0
	for i := range grad {
		for j := range grad {
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1
			}
			v += grad[i] * grad[j] * stdDevs[i] * stdDevs[j] * r
		}
	}
	return math.Max(v, 0)
}

// propagateSeam is the propagation of src/settlement.rs: the standard deviation, the gradient, and the rule for a
// formula that changes inside two standard deviations.
func propagateSeam(values, stdDevs []float64, corr [][]float64, names []string, limits []Limit,
	eval settleFn) (Propagated, error) {
	n := len(values)
	if len(stdDevs) != n {
		return Propagated{}, outOfRange("std_devs")
	}
	for i, sd := range stdDevs {
		if !(isFinite(sd) && sd >= 0) {
			return Propagated{}, &UncertainError{Kind: UncertainBadStdDev, Input: names[i]}
		}
	}
	if corr != nil {
		if len(corr) != n {
			return Propagated{}, badCorrelation("is not square")
		}
		if err := CheckCorrelation(corr); err != nil {
			return Propagated{}, err
		}
	}
	e, err := eval(values)
	if err != nil {
		return Propagated{}, err
	}
	for _, g := range e.grad {
		if !isFinite(g) {
			return Propagated{}, &UncertainError{Kind: UncertainUnavailable, Reason: "derivative is not finite"}
		}
	}
	sd := math.Sqrt(settleVariance(e.grad, stdDevs, corr))
	var warning *Warning
	if e.seam != nil {
		sdG := math.Sqrt(settleVariance(e.seam.gGrad, stdDevs, corr))
		if sdG > 0 && math.Abs(e.seam.g) <= 2*sdG {
			alt := math.Sqrt(settleVariance(e.seam.altGrad, stdDevs, corr))
			larger := math.Max(sd, alt)
			if e.seam.step > larger*(1.0/100) {
				return Propagated{}, &UncertainError{Kind: UncertainUnavailable,
					Reason: "the formula changes within two standard deviations"}
			}
			sd = larger
			warning = &Warning{Kind: NearLimit, Input: e.seam.input}
		}
	}
	if !isFinite(sd) {
		return Propagated{}, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	if warning == nil {
		for i, lim := range limits {
			if values[i]-2*stdDevs[i] < lim.Lo || values[i]+2*stdDevs[i] > lim.Hi {
				warning = &Warning{Kind: NearLimit, Input: names[i]}
				break
			}
		}
	}
	return Propagated{Output: Uncertain{Value: e.value, StdDev: sd, Warning: warning}, Gradient: e.grad}, nil
}

func evalPointLoadStress(v []float64) (settleEval, error) {
	p, r, z := v[0], v[1], v[2]
	if err := finite(p, "load"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(r, 0, "r"); err != nil {
		return settleEval{}, err
	}
	if err := above(z, 0, "z"); err != nil {
		return settleEval{}, err
	}
	d := r*r + z*z
	k := 3 * z * z * z / (2 * math.Pi * d * d * math.Sqrt(d))
	d35 := d * d * d * math.Sqrt(d)
	return settleOK(p*k, []float64{
		k,
		-15 * p * z * z * z * r / (2 * math.Pi * d35),
		3 * p * z * z * (3*r*r - 2*z*z) / (2 * math.Pi * d35),
	})
}

func evalLineLoadStress(v []float64) (settleEval, error) {
	q, x, z := v[0], v[1], v[2]
	if err := finite(q, "load"); err != nil {
		return settleEval{}, err
	}
	if err := finite(x, "x"); err != nil {
		return settleEval{}, err
	}
	if err := above(z, 0, "z"); err != nil {
		return settleEval{}, err
	}
	d := x*x + z*z
	k := 2 * z * z * z / (math.Pi * d * d)
	return settleOK(q*k, []float64{
		k,
		-8 * q * z * z * z * x / (math.Pi * d * d * d),
		2 * q * z * z * (3*x*x - z*z) / (math.Pi * d * d * d),
	})
}

func evalStripLoadStress(v []float64) (settleEval, error) {
	q, x, z, b := v[0], v[1], v[2], v[3]
	if err := finite(q, "q"); err != nil {
		return settleEval{}, err
	}
	if err := finite(x, "x"); err != nil {
		return settleEval{}, err
	}
	if err := above(z, 0, "z"); err != nil {
		return settleEval{}, err
	}
	if err := above(b, 0, "b"); err != nil {
		return settleEval{}, err
	}
	h := b / 2
	t1, t2 := math.Atan2(x+h, z), math.Atan2(x-h, z)
	d1, d2 := (x+h)*(x+h)+z*z, (x-h)*(x-h)+z*z
	alpha, delta := t1-t2, t2
	phase := alpha + 2*delta
	phi := alpha + math.Sin(alpha)*math.Cos(phase)
	phiA := 1 + math.Cos(2*alpha+2*delta)
	phiD := -2 * math.Sin(alpha) * math.Sin(phase)
	// d(phi) = phiA (d t1 - d t2) + phiD d t2
	f1 := phiA
	f2 := phiD - phiA
	return settleOK(q*phi/math.Pi, []float64{
		phi / math.Pi,
		q / math.Pi * (f1*z/d1 + f2*z/d2),
		q / math.Pi * (f1*-(x+h)/d1 + f2*-(x-h)/d2),
		q / math.Pi * (f1*0.5*z/d1 - f2*0.5*z/d2),
	})
}

func evalCircularLoadStress(v []float64) (settleEval, error) {
	q, z, a := v[0], v[1], v[2]
	if err := finite(q, "q"); err != nil {
		return settleEval{}, err
	}
	if err := above(z, 0, "z"); err != nil {
		return settleEval{}, err
	}
	if err := above(a, 0, "a"); err != nil {
		return settleEval{}, err
	}
	t := a / z
	s := 1 + t*t
	w := 1 / (s * math.Sqrt(s))
	dA := 3 * q * t / (z * s * s * math.Sqrt(s))
	return settleOK(q*(1-w), []float64{1 - w, -a * dA / z, dA})
}

// evalCircularLoadStressAt integrates the point load over the disc with the trapezoid rule on the half circle
// (the integrand is periodic and analytic); the derivatives are integrals of the point load kernel over the circle.
func evalCircularLoadStressAt(v []float64) (settleEval, error) {
	q, z, r, a := v[0], v[1], v[2], v[3]
	if err := finite(q, "q"); err != nil {
		return settleEval{}, err
	}
	if err := above(z, 0, "z"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(r, 0, "r"); err != nil {
		return settleEval{}, err
	}
	if err := above(a, 0, "a"); err != nil {
		return settleEval{}, err
	}
	step := math.Pi / ringSteps
	var f, ka, kr float64
	for i := 0; i <= ringSteps; i++ {
		w := 1.0
		if i == 0 || i == ringSteps {
			w = 0.5
		}
		psi := step * float64(i)
		s := math.Sin(psi / 2)
		c := math.Cos(psi)
		r2 := (a-r)*(a-r) + 4*a*r*s*s
		u := r2 / (z * z)
		var h float64
		if r2 == 0 {
			h = 1.5 / (z * z)
		} else {
			h = -math.Expm1(-1.5*math.Log1p(u)) / r2
		}
		f += w * a * (a - r*c) * h
		dd := r2 + z*z
		kern := 3 * z * z * z / (2 * math.Pi * dd * dd * math.Sqrt(dd))
		ka += w * kern * a
		kr += w * kern * a * c
	}
	f = f * step / math.Pi
	dA := 2 * ka * step
	dR := -2 * kr * step
	dZ := -(r*dR + a*dA) / z
	return settleOK(q*f, []float64{f, q * dZ, q * dR, q * dA})
}

func cornerI(b, l, z float64) float64 {
	m, n := b/z, l/z
	v := m*m + n*n + 1
	mn := m * n
	sv := math.Sqrt(v)
	first := 2 * mn * sv / (v + mn*mn) * (v + 1) / v
	second := math.Atan2(2*mn*sv, v-mn*mn)
	return (first + second) / (4 * math.Pi)
}

func cornerIB(b, l, z float64) float64 {
	c2 := b*b + z*z
	d := c2 + l*l
	return z * z * z * l * (2*l*l + 3*c2) / (2 * math.Pi * c2 * c2 * d * math.Sqrt(d))
}

func sgn(u float64) float64 {
	switch {
	case u > 0:
		return 1
	case u < 0:
		return -1
	}
	return 0
}

func signedCorner(u, v, z float64) (value, dU, dV float64) {
	au, av := math.Abs(u), math.Abs(v)
	return sgn(u) * sgn(v) * cornerI(au, av, z), sgn(v) * cornerIB(au, av, z), sgn(u) * cornerIB(av, au, z)
}

func evalRectangularCornerStress(v []float64) (settleEval, error) {
	q, b, l, z := v[0], v[1], v[2], v[3]
	if err := finite(q, "q"); err != nil {
		return settleEval{}, err
	}
	if err := above(b, 0, "b"); err != nil {
		return settleEval{}, err
	}
	if err := above(l, 0, "l"); err != nil {
		return settleEval{}, err
	}
	if err := above(z, 0, "z"); err != nil {
		return settleEval{}, err
	}
	i := cornerI(b, l, z)
	ib, il := cornerIB(b, l, z), cornerIB(l, b, z)
	return settleOK(q*i, []float64{i, q * ib, q * il, -q * (b*ib + l*il) / z})
}

func evalRectangularLoadStress(v []float64) (settleEval, error) {
	q, b, l, x, y, z := v[0], v[1], v[2], v[3], v[4], v[5]
	if err := finite(q, "q"); err != nil {
		return settleEval{}, err
	}
	if err := above(b, 0, "b"); err != nil {
		return settleEval{}, err
	}
	if err := above(l, 0, "l"); err != nil {
		return settleEval{}, err
	}
	if err := finite(x, "x"); err != nil {
		return settleEval{}, err
	}
	if err := finite(y, "y"); err != nil {
		return settleEval{}, err
	}
	if err := above(z, 0, "z"); err != nil {
		return settleEval{}, err
	}
	t10, t11, t12 := signedCorner(b-x, l-y, z)
	t20, t21, t22 := signedCorner(x, l-y, z)
	t30, t31, t32 := signedCorner(b-x, y, z)
	t40, t41, t42 := signedCorner(x, y, z)
	f := t10 + t20 + t30 + t40
	fB := t11 + t31
	fL := t12 + t22
	fX := -t11 + t21 - t31 + t41
	fY := -t12 - t22 + t32 + t42
	fZ := -(b*fB + l*fL + x*fX + y*fY) / z
	return settleOK(q*f, []float64{f, q * fB, q * fL, q * fX, q * fY, q * fZ})
}

// consolidationGrad gives the gradient of the settlement for the branch with the preconsolidation pressure
// passed (past) or not.
func consolidationGrad(h, e0, cc, cr, s0, pc, sf float64, past bool) []float64 {
	k := h / (1 + e0)
	lA, lB := math.Log10(sf/s0), math.Log10(pc/s0)
	sumA := cr * lA
	sumB := cr*lB + cc*math.Log10(sf/pc)
	if past {
		return []float64{
			sumB / (1 + e0),
			-sumB * h / ((1 + e0) * (1 + e0)),
			k * math.Log10(sf/pc),
			k * lB,
			k * (-cr/s0 + cc/sf) / math.Ln10,
			k * cc / (math.Ln10 * sf),
			k * (cr - cc) / (math.Ln10 * pc),
		}
	}
	return []float64{
		sumA / (1 + e0),
		-sumA * h / ((1 + e0) * (1 + e0)),
		0,
		k * lA,
		k * cr * (1/sf - 1/s0) / math.Ln10,
		k * cr / (math.Ln10 * sf),
		0,
	}
}

func evalPrimaryConsolidationSettlement(v []float64) (settleEval, error) {
	h, e0, cc, cr, s0, ds, pc := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	if err := atLeast(h, 0, "h"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(e0, 0, "e0"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(cc, 0, "cc"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(cr, 0, "cr"); err != nil {
		return settleEval{}, err
	}
	if err := above(s0, 0, "sigma0"); err != nil {
		return settleEval{}, err
	}
	if err := finite(ds, "d_sigma"); err != nil {
		return settleEval{}, err
	}
	if err := above(pc, 0, "pc"); err != nil {
		return settleEval{}, err
	}
	if pc < s0 {
		return settleEval{}, outOfRange("pc")
	}
	sf := s0 + ds
	if err := above(sf, 0, "d_sigma"); err != nil {
		return settleEval{}, err
	}
	k := h / (1 + e0)
	sumA := cr * math.Log10(sf/s0)
	sumB := cr*math.Log10(pc/s0) + cc*math.Log10(sf/pc)
	past := sf > pc
	sum := sumA
	if past {
		sum = sumB
	}
	e, err := settleOK(k*sum, consolidationGrad(h, e0, cc, cr, s0, pc, sf, past))
	if err != nil {
		return e, err
	}
	e.seam = &seam{
		g:       sf - pc,
		gGrad:   []float64{0, 0, 0, 0, 1, 1, -1},
		altGrad: consolidationGrad(h, e0, cc, cr, s0, pc, sf, !past),
		input:   "d_sigma",
	}
	return e, nil
}

func evalConsolidationTimeFactor(v []float64) (settleEval, error) {
	cv, t, h := v[0], v[1], v[2]
	if err := atLeast(cv, 0, "cv"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(t, 0, "t"); err != nil {
		return settleEval{}, err
	}
	if err := above(h, 0, "h_dr"); err != nil {
		return settleEval{}, err
	}
	return settleOK(cv*t/(h*h), []float64{t / (h * h), cv / (h * h), -2 * cv * t / (h * h * h)})
}

// degreeAndSlope gives the average degree of consolidation and its slope in the time factor t.
func degreeAndSlope(t float64) (degree, slope float64) {
	if t >= timeSwitch {
		var s, d float64
		for k := 0; k < 200; k++ {
			m := (2*float64(k) + 1) * math.Pi / 2
			e := math.Exp(-m * m * t)
			s += 2 / (m * m) * e
			d += 2 * e
			if e < settleTiny {
				break
			}
		}
		return 1 - s, d
	}
	// Poisson sum of the series: U = 2 sqrt(T) (1/sqrt(pi) + 2 sum (-1)^n ierfc(n/sqrt(T))).
	sq := math.Sqrt(t)
	isp := 1 / math.Sqrt(math.Pi)
	s, d := isp, 0.5*isp
	sign := -1.0
	for n := 1; n < 40; n++ {
		x := float64(n) / sq
		ex := math.Exp(-x * x)
		if ex < settleTiny {
			break
		}
		s += 2 * sign * (ex*isp - x*math.Erfc(x))
		d += sign * ex * isp
		sign = -sign
	}
	return 2 * sq * s, 2 * d / sq
}

func evalDegreeOfConsolidation(v []float64) (settleEval, error) {
	t := v[0]
	if err := atLeast(t, 0, "tv"); err != nil {
		return settleEval{}, err
	}
	if t == 0 {
		return settleOK(0, []float64{math.Inf(1)})
	}
	u, du := degreeAndSlope(t)
	return settleOK(u, []float64{du})
}

func evalTimeFactorFromDegree(v []float64) (settleEval, error) {
	u := v[0]
	if !(isFinite(u) && u >= 0 && u < 1) {
		return settleEval{}, outOfRange("u")
	}
	if u == 0 {
		return settleOK(0, []float64{0})
	}
	var t float64
	if u < 3.0/5 {
		t = math.Pi * u * u / 4
	} else {
		t = -math.Log((1-u)*math.Pi*math.Pi/8) / (math.Pi * math.Pi / 4)
	}
	lo, hi := 0.0, 1000.0
	for i := 0; i < 200; i++ {
		value, d := degreeAndSlope(t)
		f := value - u
		if f > 0 {
			hi = t
		} else {
			lo = t
		}
		next := t - f/d
		if !(next > lo && next < hi) {
			next = 0.5 * (lo + hi)
		}
		done := math.Abs(next-t) <= settleEps*next || hi-lo <= settleEps*hi
		t = next
		if done {
			break
		}
	}
	_, d := degreeAndSlope(t)
	return settleOK(t, []float64{1 / d})
}

func evalDegreeAtDepth(v []float64) (settleEval, error) {
	zh, t := v[0], v[1]
	if !(isFinite(zh) && zh >= 0 && zh <= 2) {
		return settleEval{}, outOfRange("z_over_h")
	}
	if err := above(t, 0, "tv"); err != nil {
		return settleEval{}, err
	}
	var s, dz, dt float64
	for k := 0; k < 400000; k++ {
		m := (2*float64(k) + 1) * math.Pi / 2
		e := math.Exp(-m * m * t)
		sn, cs := math.Sin(m*zh), math.Cos(m*zh)
		s += 2 / m * sn * e
		dz += 2 * cs * e
		dt += 2 * m * sn * e
		if e*m < settleTiny {
			break
		}
	}
	return settleOK(1-s, []float64{-dz, dt})
}

func handSeam() float64 { return 9.0 / 25 * math.Pi / 4 }

func handSecond(t float64) (value, slope float64) {
	a, b := 1781.0/1000, 933.0/1000
	p := math.Pow(10, (a-t)/b-2)
	return 1 - p, math.Ln10 * p / b
}

func evalDegreeHand(v []float64) (settleEval, error) {
	t := v[0]
	if err := atLeast(t, 0, "tv"); err != nil {
		return settleEval{}, err
	}
	ts := handSeam()
	firstV, firstD := math.Sqrt(4*t/math.Pi), 1/math.Sqrt(math.Pi*t)
	secondV, secondD := handSecond(t)
	mainV, mainD, altD := firstV, firstD, secondD
	if t > ts {
		mainV, mainD, altD = secondV, secondD, firstD
	}
	e, err := settleOK(mainV, []float64{mainD})
	if err != nil {
		return e, err
	}
	sv, _ := handSecond(ts)
	e.seam = &seam{
		g:       t - ts,
		gGrad:   []float64{1},
		altGrad: []float64{altD},
		step:    math.Abs(math.Sqrt(4*ts/math.Pi) - sv),
		input:   "tv",
	}
	return e, nil
}

func evalImmediateElasticSettlement(v []float64) (settleEval, error) {
	q, b, es, nu, inf := v[0], v[1], v[2], v[3], v[4]
	if err := finite(q, "q"); err != nil {
		return settleEval{}, err
	}
	if err := above(b, 0, "b"); err != nil {
		return settleEval{}, err
	}
	if err := above(es, 0, "es"); err != nil {
		return settleEval{}, err
	}
	if !(isFinite(nu) && nu >= 0 && nu <= 0.5) {
		return settleEval{}, outOfRange("nu")
	}
	if err := atLeast(inf, 0, "influence"); err != nil {
		return settleEval{}, err
	}
	c := 1 - nu*nu
	value := q * b * c * inf / es
	return settleOK(value, []float64{
		b * c * inf / es,
		q * c * inf / es,
		-value / es,
		-2 * nu * q * b * inf / es,
		q * b * c / es,
	})
}

func evalCornerInfluenceFactor(v []float64) (settleEval, error) {
	m := v[0]
	if err := above(m, 0, "l_over_b"); err != nil {
		return settleEval{}, err
	}
	s := math.Sqrt(1 + m*m)
	value := (m*math.Log((1+s)/m) + math.Log(m+s)) / math.Pi
	return settleOK(value, []float64{math.Log((1+s)/m) / math.Pi})
}

func evalCentreInfluenceFactor(v []float64) (settleEval, error) {
	e, err := evalCornerInfluenceFactor(v)
	if err != nil {
		return e, err
	}
	return settleOK(2*e.value, []float64{2 * e.grad[0]})
}

func evalSecondaryCompressionSettlement(v []float64) (settleEval, error) {
	ca, ep, h, t1, t2 := v[0], v[1], v[2], v[3], v[4]
	if err := atLeast(ca, 0, "c_alpha"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(ep, 0, "e_p"); err != nil {
		return settleEval{}, err
	}
	if err := atLeast(h, 0, "h"); err != nil {
		return settleEval{}, err
	}
	if err := above(t1, 0, "t1"); err != nil {
		return settleEval{}, err
	}
	if !(isFinite(t2) && t2 >= t1) {
		return settleEval{}, outOfRange("t2")
	}
	k := 1 + ep
	lg := math.Log10(t2 / t1)
	value := ca * h * lg / k
	return settleOK(value, []float64{
		h * lg / k,
		-value / k,
		ca * lg / k,
		-ca * h / (k * math.Ln10 * t1),
		ca * h / (k * math.Ln10 * t2),
	})
}
