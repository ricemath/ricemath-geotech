package geotech

import "math"

// This file ports src/bearing.rs: the bearing capacity of shallow footings (Terzaghi, Meyerhof, Brinch Hansen,
// the general form), the groundwater correction, the effective footing and the factors of safety.

// Bearing is the answer of a bearing capacity function: q_ult = c Nc Pc + q Nq Pq + 0.5 g B Ng Pg.
type Bearing struct {
	// QUlt is the ultimate bearing capacity (Pa).
	QUlt float64
	// TermC is the cohesion term c Nc Pc (Pa); TermQ is q Nq Pq (Pa); TermG is 0.5 g B Ng Pg (Pa).
	TermC, TermQ, TermG float64
	// Nc, Nq and Ng are the bearing capacity factors.
	Nc, Nq, Ng float64
	// Pc, Pq and Pg are the products of the shape, depth, inclination, base and ground factors.
	Pc, Pq, Pg float64
}

// UfcTable52 is the calibration set of the column Ng of Terzaghi (Table 5-2 of UFC 3-220-20): the values at the
// nodes of ufcTable52Degrees, with the range of validity (rad).
type UfcTable52 struct {
	Key, Citation            string
	NgTerzaghi               [41]Measured
	Scatter                  float64
	ValidMinPhi, ValidMaxPhi float64
}

// UfcTable52ByKey gives the set with this key, or false.
func UfcTable52ByKey(key string) (UfcTable52, bool) {
	if key == UfcTable52DefaultKey {
		return UfcTable52Default(), true
	}
	return UfcTable52{}, false
}

// TerzaghiShape is the shape of the footing for the shape factors of Table 5-5.
type TerzaghiShape int

const (
	// TerzaghiContinuous is a strip: sc = sq = sg = 1.
	TerzaghiContinuous TerzaghiShape = iota
	// TerzaghiSquare is a square: sc = 1.3, sq = 1, sg = 0.8.
	TerzaghiSquare
	// TerzaghiCircular is a circle: sc = 1.3, sq = 1, sg = 0.6.
	TerzaghiCircular
)

var (
	minPositive = 2.2250738585072014e-308
	limMinPos   = Limit{minPositive, math.Inf(1)}
	piF         = math.Pi
	halfPiF     = math.Pi / 2
	deg180      = 180.0
)

type bout struct {
	q, tc, tq, tg dual
	n, p          [3]dual
}

func assemble(c, q, gamma, b dual, n, p [3]dual) (bout, error) {
	tc := c.mul(n[0]).mul(p[0])
	tq := q.mul(n[1]).mul(p[1])
	tg := dc(0.5).mul(gamma).mul(b).mul(n[2]).mul(p[2])
	total := tc.add(tq).add(tg)
	var o bout
	var err error
	if o.q, err = finiteD(total, "q_ult"); err != nil {
		return bout{}, err
	}
	if o.tc, err = finiteD(tc, "q_ult"); err != nil {
		return bout{}, err
	}
	if o.tq, err = finiteD(tq, "q_ult"); err != nil {
		return bout{}, err
	}
	if o.tg, err = finiteD(tg, "q_ult"); err != nil {
		return bout{}, err
	}
	o.n, o.p = n, p
	return o, nil
}

func bearingOf(o bout) Bearing {
	return Bearing{QUlt: o.q.v, TermC: o.tc.v, TermQ: o.tq.v, TermG: o.tg.v,
		Nc: o.n[0].v, Nq: o.n[1].v, Ng: o.n[2].v, Pc: o.p[0].v, Pq: o.p[1].v, Pg: o.p[2].v}
}

func consts(x ...float64) []dual {
	r := make([]dual, len(x))
	for i, v := range x {
		r[i] = dc(v)
	}
	return r
}

type bearingEval func(x []dual) (bout, error)

// runBearing is the common Propagate form: the first n inputs have a correlation, the further variables (a
// setting) are independent. values and stdDevs have the length of names.
func runBearing(n int, values, stdDevs []float64, corr [][]float64, names []string, limits []Limit,
	eval bearingEval) (Propagated, error) {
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
	k := len(values)
	x := make([]dual, k)
	for i := range x {
		x[i] = dvar(values[i], i, k)
	}
	out, err := eval(x)
	if err != nil {
		return Propagated{}, err
	}
	g := out.q.g
	variance := 0.0
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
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
	for i := n; i < k; i++ {
		variance += (g[i] * stdDevs[i]) * (g[i] * stdDevs[i])
	}
	sd := math.Sqrt(math.Max(variance, 0))
	if !isFinite(variance) {
		sd = varianceStdDev(g, stdDevs, corr)
	}
	if !isFinite(sd) {
		return Propagated{}, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	var warning *Warning
	for i := 0; i < n; i++ {
		if values[i]-2*stdDevs[i] < limits[i].Lo || values[i]+2*stdDevs[i] > limits[i].Hi {
			warning = &Warning{Kind: NearLimit, Input: names[i]}
			break
		}
	}
	return Propagated{Output: Uncertain{Value: out.q.v, StdDev: sd, Warning: warning}, Gradient: gradOf(out.q, n)}, nil
}

func checkLens(n int, values, stdDevs []float64) error {
	if len(values) != n {
		return outOfRange("values")
	}
	if len(stdDevs) != n {
		return outOfRange("std_devs")
	}
	return nil
}

func measuredSplit(a ...Measured) (v, s []float64) {
	v, s = make([]float64, len(a)), make([]float64, len(a))
	for i, m := range a {
		v[i], s[i] = m.value, m.stdDev
	}
	return v, s
}

// nMeyerhofHansen gives Kp, Nq and Nc. Nc is written without the cancellation at phi = 0; Nc(0) = pi + 2.
func nMeyerhofHansen(phi dual) (kp, nq, nc dual) {
	s := dsin(phi)
	one := dc(1)
	kp = one.add(s).div(one.sub(s))
	x := dc(piF).mul(dtan(phi))
	ex := dexp(x)
	nq = kp.mul(ex)
	nc = dc(2).mul(dcos(phi)).mul(ex).div(one.sub(s)).add(dc(piF).mul(dexpm1OverX(x)))
	return kp, nq, nc
}

// ngTerzaghi interpolates ln Ng of the table at phi (rad). Between 0 and 2 degrees Ng is linear from 0.
func ngTerzaghi(phi dual, table *UfcTable52) dual {
	deg := phi.mul(dc(deg180 / piF))
	last := len(ufcTable52Degrees) - 1
	i := 0
	for i+2 <= last && deg.v >= ufcTable52Degrees[i+1] {
		i++
	}
	d0, d1 := ufcTable52Degrees[i], ufcTable52Degrees[i+1]
	g0, g1 := table.NgTerzaghi[i].value, table.NgTerzaghi[i+1].value
	t := deg.sub(dc(d0)).div(dc(d1 - d0))
	if g0 <= 0 {
		return dc(g1).mul(t)
	}
	return dexp(dc(math.Log(g0)).add(t.mul(dc(math.Log(g1) - math.Log(g0)))))
}

// evalTerzaghi has the inputs c, q, gamma, b, phi and the local shear fraction (last).
func evalTerzaghi(x []dual, shape TerzaghiShape, local bool, table *UfcTable52) (bout, error) {
	for _, chk := range []error{nonneg(x[0].v, "c"), nonneg(x[1].v, "q"), nonneg(x[2].v, "gamma"),
		positive(x[3].v, "b"), angle(x[4].v, "phi")} {
		if chk != nil {
			return bout{}, chk
		}
	}
	if !(isFinite(x[5].v) && x[5].v > 0 && x[5].v <= 1) {
		return bout{}, outOfRange("local_shear_fraction")
	}
	c, phi := x[0], x[4]
	if local {
		c, phi = x[5].mul(x[0]), datan(x[5].mul(dtan(x[4])))
	}
	one := dc(1)
	w := dc(3 * halfPiF).sub(phi)
	a := w.mul(dtan(phi))
	den := one.sub(dsin(phi))
	nq := dexp(a).div(den)
	nc := w.mul(dexpm1OverX(a)).add(dcos(phi)).div(den)
	ng := ngTerzaghi(phi, table)
	sc, sg := 1.0, 1.0
	switch shape {
	case TerzaghiSquare:
		sc, sg = 13.0/10.0, 4.0/5.0
	case TerzaghiCircular:
		sc, sg = 13.0/10.0, 3.0/5.0
	}
	return assemble(c, x[1], x[2], x[3], [3]dual{nc, nq, ng}, [3]dual{dc(sc), one, dc(sg)})
}

func terzaghiPlain(s Settings, table UfcTable52, c, q, gamma, b, phi float64, shape TerzaghiShape,
	local bool) (Bearing, error) {
	o, err := evalTerzaghi(consts(c, q, gamma, b, phi, s.LocalShearFraction.value), shape, local, &table)
	if err != nil {
		return Bearing{}, err
	}
	return bearingOf(o), nil
}

// TerzaghiBearingCapacity gives the Terzaghi (1943) bearing capacity with the default settings and the printed
// Table 5-2. c is the cohesion (Pa), q the surcharge at the base (Pa), gamma the unit weight for the width term
// (N/m^3), b the width (m) and phi the friction angle (rad, 0 up to, not including, pi/2). localShear applies c
// and tan(phi) times the setting local_shear_fraction.
func TerzaghiBearingCapacity(c, q, gamma, b, phi float64, shape TerzaghiShape, localShear bool) (Bearing, error) {
	return terzaghiPlain(DefaultSettings(), UfcTable52Default(), c, q, gamma, b, phi, shape, localShear)
}

// TerzaghiBearingCapacityWith is TerzaghiBearingCapacity with the settings of the caller.
func TerzaghiBearingCapacityWith(s Settings, c, q, gamma, b, phi float64, shape TerzaghiShape,
	localShear bool) (Bearing, error) {
	return terzaghiPlain(s, UfcTable52Default(), c, q, gamma, b, phi, shape, localShear)
}

// TerzaghiBearingCapacityTable is TerzaghiBearingCapacityWith with a set of Table 5-2 of the caller.
func TerzaghiBearingCapacityTable(s Settings, table UfcTable52, c, q, gamma, b, phi float64, shape TerzaghiShape,
	localShear bool) (Bearing, error) {
	return terzaghiPlain(s, table, c, q, gamma, b, phi, shape, localShear)
}

// TerzaghiBearingCapacityPropagate gives q_ult with its standard deviation and the gradient for the inputs
// c, q, gamma, b, phi. The standard deviation of local_shear_fraction (a setting) is part of the result. A
// friction angle outside the table gives the warning outside_calibration for phi. Give corr as nil for inputs
// that are not correlated.
func TerzaghiBearingCapacityPropagate(s Settings, values, stdDevs []float64, corr [][]float64,
	shape TerzaghiShape, localShear bool) (Propagated, error) {
	if err := checkLens(5, values, stdDevs); err != nil {
		return Propagated{}, err
	}
	v := append(append([]float64{}, values...), s.LocalShearFraction.value)
	sd := append(append([]float64{}, stdDevs...), s.LocalShearFraction.stdDev)
	names := []string{"c", "q", "gamma", "b", "phi", "local_shear_fraction"}
	limits := []Limit{limPos, limPos, limPos, limMinPos, limFriction}
	table := UfcTable52Default()
	p, err := runBearing(5, v, sd, corr, names, limits, func(x []dual) (bout, error) {
		return evalTerzaghi(x, shape, localShear, &table)
	})
	if err != nil {
		return Propagated{}, err
	}
	if p.Output.Warning == nil && (values[4] < table.ValidMinPhi || values[4] > table.ValidMaxPhi) {
		p.Output.Warning = &Warning{Kind: OutsideCalibration, Input: "phi"}
	}
	return p, nil
}

// TerzaghiBearingCapacityU is TerzaghiBearingCapacityPropagate with a standard deviation for each input; the
// result is q_ult.
func TerzaghiBearingCapacityU(s Settings, c, q, gamma, b, phi Measured, shape TerzaghiShape,
	localShear bool) (Uncertain, error) {
	v, sd := measuredSplit(c, q, gamma, b, phi)
	p, err := TerzaghiBearingCapacityPropagate(s, v, sd, nil, shape, localShear)
	return p.Output, err
}

// evalMeyerhof has the inputs c, q, gamma, b, l, df, phi, theta (load inclination, rad).
func evalMeyerhof(x []dual) (bout, error) {
	for _, chk := range []error{nonneg(x[0].v, "c"), nonneg(x[1].v, "q"), nonneg(x[2].v, "gamma"),
		positive(x[3].v, "b")} {
		if chk != nil {
			return bout{}, chk
		}
	}
	if math.IsNaN(x[4].v) || x[4].v < x[3].v {
		return bout{}, outOfRange("l")
	}
	for _, chk := range []error{nonneg(x[5].v, "df"), angle(x[6].v, "phi"), angle(x[7].v, "theta")} {
		if chk != nil {
			return bout{}, chk
		}
	}
	b, l, df, phi, theta := x[3], x[4], x[5], x[6], x[7]
	if phi.v > 0 && theta.v > phi.v {
		return bout{}, outOfRange("theta")
	}
	one := dc(1)
	var nc, nq, ng, sc, sq, dcf, dq, ig dual
	kk := df.div(b)
	br := dc(0)
	if !math.IsInf(l.v, 0) {
		br = b.div(l)
	}
	inclined := theta.v > 0
	ic := dpowi(one.sub(dc(2/piF).mul(theta)), 2)
	if phi.v == 0 {
		_, _, nc = nMeyerhofHansen(phi)
		nq, ng = one, dc(0)
		sc = one.add(dc(1.0 / 5.0).mul(br))
		sq = one
		dcf = one.add(dc(1.0 / 5.0).mul(kk))
		dq, ig = one, one
	} else {
		var kp dual
		kp, nq, nc = nMeyerhofHansen(phi)
		ng = nq.sub(one).mul(dtan(dc(7.0 / 5.0).mul(phi)))
		r := dsqrt(kp)
		sc = one.add(dc(1.0 / 5.0).mul(br).mul(kp))
		sq = one.add(dc(1.0 / 10.0).mul(br).mul(kp))
		dcf = one.add(dc(1.0 / 5.0).mul(kk).mul(r))
		dq = one.add(dc(1.0 / 10.0).mul(kk).mul(r))
		ig = dpowi(one.sub(theta.div(phi)), 2)
	}
	sg := sq
	if inclined {
		// Table 5-6, note A: no shape factors together with an inclined load.
		sc, sq, sg = one, one, one
	}
	var pc, pq, pg dual
	if inclined {
		pc, pq, pg = sc.mul(dcf).mul(ic), sq.mul(dq).mul(ic), sg.mul(dq).mul(ig)
	} else {
		pc, pq, pg = sc.mul(dcf), sq.mul(dq), sg.mul(dq)
	}
	return assemble(x[0], x[1], x[2], b, [3]dual{nc, nq, ng}, [3]dual{pc, pq, pg})
}

// MeyerhofBearingCapacity gives the Meyerhof (1963) bearing capacity (Table 5-6). c, q (Pa), gamma (N/m^3),
// b the width and l the length (m, l at least b), df the depth (m), phi the friction angle (rad) and theta the
// load inclination atan(H/V) (rad, at most phi when phi > 0). phi = 0 is the undrained column. With theta > 0
// the shape factors are 1.
func MeyerhofBearingCapacity(c, q, gamma, b, l, df, phi, theta float64) (Bearing, error) {
	o, err := evalMeyerhof(consts(c, q, gamma, b, l, df, phi, theta))
	if err != nil {
		return Bearing{}, err
	}
	return bearingOf(o), nil
}

var meyerhofNames = []string{"c", "q", "gamma", "b", "l", "df", "phi", "theta"}
var meyerhofLimits = []Limit{limPos, limPos, limPos, limMinPos, limMinPos, limPos, limFriction, limFriction}

// MeyerhofBearingCapacityPropagate gives q_ult with its standard deviation and the gradient for the inputs
// c, q, gamma, b, l, df, phi, theta. Give corr as nil for inputs that are not correlated.
func MeyerhofBearingCapacityPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if err := checkLens(8, values, stdDevs); err != nil {
		return Propagated{}, err
	}
	return runBearing(8, values, stdDevs, corr, meyerhofNames, meyerhofLimits, evalMeyerhof)
}

// MeyerhofBearingCapacityU is the Propagate form with a standard deviation for each input; the result is q_ult.
func MeyerhofBearingCapacityU(c, q, gamma, b, l, df, phi, theta Measured) (Uncertain, error) {
	v, sd := measuredSplit(c, q, gamma, b, l, df, phi, theta)
	p, err := MeyerhofBearingCapacityPropagate(v, sd, nil)
	return p.Output, err
}

// evalHansen has the inputs c, q, gamma, b, l, df, phi, v, h, ca, eta (base tilt), beta (ground slope).
func evalHansen(x []dual) (bout, error) {
	if err := firstError(nonneg(x[0].v, "c"), nonneg(x[1].v, "q"), nonneg(x[2].v, "gamma"), positive(x[3].v, "b")); err != nil {
		return bout{}, err
	}
	if math.IsNaN(x[4].v) || x[4].v <= 0 {
		return bout{}, outOfRange("l")
	}
	if err := firstError(nonneg(x[5].v, "df"), angle(x[6].v, "phi"), positive(x[7].v, "v"), nonneg(x[8].v, "h"),
		nonneg(x[9].v, "ca"), angle(x[10].v, "eta"), angle(x[11].v, "beta")); err != nil {
		return bout{}, err
	}
	b, l, df, phi, v, h, ca, eta, beta := x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], x[11]
	one := dc(1)
	// A strip has l infinite: B/L is 0 and the loads and the area are for one metre of length.
	strip := math.IsInf(l.v, 0)
	area, br := b, dc(0)
	if !strip {
		area, br = b.mul(l), b.div(l)
	}
	// k = Df/B for Df/B < 1, atan(Df/B) in radians otherwise.
	ratioDB := df.div(b)
	kk := ratioDB
	if !(ratioDB.v < 1) {
		kk = datan(ratioDB)
	}
	half := dc(1.0 / 2.0)
	if phi.v == 0 {
		// Table 5-7: Nc = pi + 2, Nq = 1; the lumped factor of the c term is additive (Eq. 5-21).
		nc := dc(piF + 2)
		ic := dc(0)
		if h.v > 0 {
			if !(area.v*ca.v >= h.v) {
				return bout{}, outOfRange("h")
			}
			ic = half.sub(half.mul(dsqrt(one.sub(h.div(area.mul(ca))))))
		}
		fifth := dc(1.0 / 5.0)
		sc := fifth.mul(br)
		if h.v > 0 {
			sc = fifth.mul(ic).mul(br)
		}
		dcf := dc(2.0 / 5.0).mul(kk)
		scale := dc(halfPiF + 1)
		psi := one.add(sc).add(dcf).sub(ic).sub(eta.div(scale)).sub(beta.div(scale))
		return assemble(x[0], x[1], x[2], b, [3]dual{nc, one, dc(0)}, [3]dual{psi, one, one})
	}
	_, nq, nc := nMeyerhofHansen(phi)
	tanp, sinp := dtan(phi), dsin(phi)
	ng := dc(3.0 / 2.0).mul(nq.sub(one)).mul(tanp)
	// Inclined load (Table 5-8), H along b.
	den := v.add(area.mul(ca).div(tanp))
	hr := h.div(den)
	baseQ := one.sub(half.mul(hr))
	baseG := one.sub(dc(7.0 / 10.0).sub(eta.div(dc(2.5 * piF))).mul(hr))
	if !(baseQ.v > 0 && baseG.v >= 0) {
		return bout{}, outOfRange("h")
	}
	iq, ig := dpowi(baseQ, 5), dpowi(baseG, 5)
	ic := iq.mul(nq).sub(one).div(nq.sub(one))
	// Shape.
	sc := one.add(br.mul(nq.div(nc)).mul(dcos(phi)).mul(ic))
	sq := one.add(sinp.mul(br).mul(iq))
	sg := atLeastD(one.sub(dc(2.0/5.0).mul(br).mul(ig)), 3.0/5.0)
	// Depth.
	t := one.sub(sinp)
	t2 := t.mul(t)
	dcf := one.add(kk.mul(t2).mul(nq.div(nc)))
	dq := one.add(dc(2).mul(kk).mul(tanp).mul(t2))
	// Base and ground.
	bq := dexp(dc(2).mul(eta).mul(tanp).neg())
	bg := dexp(dc(27.0 / 10.0).mul(eta).mul(tanp).neg())
	gq := dpowi(one.sub(half.mul(dtan(beta))), 5)
	if gq.v <= 0 {
		return bout{}, outOfRange("beta")
	}
	return assemble(x[0], x[1], x[2], b, [3]dual{nc, nq, ng},
		[3]dual{sc.mul(dcf).mul(ic), sq.mul(dq).mul(iq).mul(bq).mul(gq), sg.mul(ig).mul(bg).mul(gq)})
}

func firstError(errs ...error) error {
	for _, e := range errs {
		if e != nil {
			return e
		}
	}
	return nil
}

// HansenBearingCapacity gives the Brinch Hansen (1970) bearing capacity (Tables 5-7 and 5-8). c, q (Pa),
// gamma (N/m^3), b and l (m; l = +Inf is a strip, with the loads for one metre of length), df the depth (m),
// phi (rad; 0 is the undrained branch), v the vertical and h the horizontal load (N), ca the base adhesion
// (Pa), eta the base tilt and beta the ground slope (rad). The horizontal load acts along b; to check the other
// direction give b and l swapped.
func HansenBearingCapacity(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta float64) (Bearing, error) {
	o, err := evalHansen(consts(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta))
	if err != nil {
		return Bearing{}, err
	}
	return bearingOf(o), nil
}

var hansenNames = []string{"c", "q", "gamma", "b", "l", "df", "phi", "v", "h", "ca", "eta", "beta"}
var hansenLimits = []Limit{limPos, limPos, limPos, limMinPos, limMinPos, limPos, limFriction, limMinPos, limPos,
	limPos, limFriction, limFriction}

// HansenBearingCapacityPropagate gives q_ult with its standard deviation and the gradient for the inputs
// c, q, gamma, b, l, df, phi, v, h, ca, eta, beta. Give corr as nil for inputs that are not correlated.
func HansenBearingCapacityPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if err := checkLens(12, values, stdDevs); err != nil {
		return Propagated{}, err
	}
	return runBearing(12, values, stdDevs, corr, hansenNames, hansenLimits, evalHansen)
}

// HansenBearingCapacityU is the Propagate form with a standard deviation for each input; the result is q_ult.
func HansenBearingCapacityU(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta Measured) (Uncertain, error) {
	vv, sd := measuredSplit(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta)
	p, err := HansenBearingCapacityPropagate(vv, sd, nil)
	return p.Output, err
}

var generalNames = []string{"c", "q", "gamma", "b", "nc", "nq", "ng", "pc", "pq", "pg"}
var generalLimits = []Limit{limPos, limPos, limPos, limMinPos, limPos, limPos, limPos, limPos, limPos, limPos}

// evalGeneral has the inputs c, q, gamma, b, nc, nq, ng, pc, pq, pg.
func evalGeneral(x []dual) (bout, error) {
	for i, name := range generalNames {
		var err error
		if i == 3 {
			err = positive(x[i].v, name)
		} else {
			err = nonneg(x[i].v, name)
		}
		if err != nil {
			return bout{}, err
		}
	}
	return assemble(x[0], x[1], x[2], x[3], [3]dual{x[4], x[5], x[6]}, [3]dual{x[7], x[8], x[9]})
}

// GeneralBearingCapacity gives q_ult = c Nc Pc + q Nq Pq + 0.5 g B Ng Pg for a method that is not in the library:
// the caller gives the three N values and the three products P of the factors. All arguments are at least 0 and
// b is above 0.
func GeneralBearingCapacity(c, q, gamma, b, nc, nq, ng, pc, pq, pg float64) (Bearing, error) {
	o, err := evalGeneral(consts(c, q, gamma, b, nc, nq, ng, pc, pq, pg))
	if err != nil {
		return Bearing{}, err
	}
	return bearingOf(o), nil
}

// GeneralBearingCapacityPropagate gives q_ult with its standard deviation and the gradient for the inputs
// c, q, gamma, b, nc, nq, ng, pc, pq, pg. Give corr as nil for inputs that are not correlated.
func GeneralBearingCapacityPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if err := checkLens(10, values, stdDevs); err != nil {
		return Propagated{}, err
	}
	return runBearing(10, values, stdDevs, corr, generalNames, generalLimits, evalGeneral)
}

// GeneralBearingCapacityU is the Propagate form with a standard deviation for each input; the result is q_ult.
func GeneralBearingCapacityU(c, q, gamma, b, nc, nq, ng, pc, pq, pg Measured) (Uncertain, error) {
	v, sd := measuredSplit(c, q, gamma, b, nc, nq, ng, pc, pq, pg)
	p, err := GeneralBearingCapacityPropagate(v, sd, nil)
	return p.Output, err
}
