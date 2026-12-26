package geotech

import "math"

// This file ports src/wall.rs: earth pressure coefficients, wall forces and the stability of a gravity
// retaining wall. Units are SI (m, N/m^3, Pa, N per m of wall, rad). No wall function uses a setting. The
// plain, `U` and `Propagate` forms of the single-result functions are in wall_forms_gen.go; the partial
// derivatives are exact (forward-mode differentiation of the formula, as in the Rust crate).

// dn is a value and its exact partial derivatives.
type dn struct {
	v float64
	d []float64
}

func dconst(v float64, n int) dn { return dn{v: v, d: make([]float64, n)} }

func dvar(v float64, i, n int) dn {
	x := dconst(v, n)
	x.d[i] = 1
	return x
}

// k makes a constant with the length of the derivatives of a.
func (a dn) k(v float64) dn { return dconst(v, len(a.d)) }

func (a dn) chain(v, dv float64) dn {
	d := make([]float64, len(a.d))
	for i, x := range a.d {
		d[i] = x * dv
	}
	return dn{v: v, d: d}
}

func (a dn) sin() dn { return a.chain(math.Sin(a.v), math.Cos(a.v)) }
func (a dn) cos() dn { return a.chain(math.Cos(a.v), -math.Sin(a.v)) }
func (a dn) atan() dn { return a.chain(math.Atan(a.v), 1/(1+a.v*a.v)) }

func (a dn) sqrt() dn {
	s := math.Sqrt(a.v)
	return a.chain(s, 1/(2*s))
}

func (a dn) neg() dn { return a.k(0).sub(a) }

func (a dn) abs() dn {
	if a.v < 0 {
		return a.neg()
	}
	return a
}

func (a dn) add(b dn) dn {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i] + b.d[i]
	}
	return dn{v: a.v + b.v, d: d}
}

func (a dn) sub(b dn) dn {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i] - b.d[i]
	}
	return dn{v: a.v - b.v, d: d}
}

func (a dn) mul(b dn) dn {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i]*b.v + a.v*b.d[i]
	}
	return dn{v: a.v * b.v, d: d}
}

func (a dn) div(b dn) dn {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = (a.d[i]*b.v - a.v*b.d[i]) / (b.v * b.v)
	}
	return dn{v: a.v / b.v, d: d}
}

// pow gives a to the power p, for a above 0.
func (a dn) pow(p dn) dn {
	value := math.Pow(a.v, p.v)
	dx := p.v * math.Pow(a.v, p.v-1)
	dp := value * math.Log(a.v)
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = dx*a.d[i] + dp*p.d[i]
	}
	return dn{v: value, d: d}
}

// wallEval is the formula of one function on values with derivatives.
type wallEval func(x []dn) (dn, error)

func within(x, lo, hi float64, arg string) error {
	if isFinite(x) && x >= lo && x <= hi {
		return nil
	}
	return outOfRange(arg)
}

var limKv = Limit{-1, 1}

// wallValue gives the plain value of a formula.
func wallValue(eval wallEval, values []float64) (float64, error) {
	x := make([]dn, len(values))
	for i, v := range values {
		x[i] = dvar(v, i, len(values))
	}
	r, err := eval(x)
	if err != nil {
		return 0, err
	}
	return result(r.v)
}

// wallPropagate gives the value, the standard deviation and the gradient of a formula.
func wallPropagate(eval wallEval, names []string, limits []Limit, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if len(values) != len(names) {
		return Propagated{}, outOfRange("values")
	}
	return propagate(Settings{}, values, stdDevs, corr, names, limits, func(_ Settings, v []float64) (evalResult, error) {
		x := make([]dn, len(v))
		for i := range v {
			x[i] = dvar(v[i], i, len(v))
		}
		r, err := eval(x)
		if err != nil {
			return evalResult{}, err
		}
		return evalOK(r.v, r.d, 0)
	})
}

// Rankine

func rankineCheck(phi, beta float64) error {
	if err := within(phi, 0, math.Pi/2, "phi"); err != nil {
		return err
	}
	if err := within(beta, 0, math.Pi/2, "beta"); err != nil {
		return err
	}
	if beta > phi {
		return outOfRange("beta")
	}
	return nil
}

func rankineS(phi, beta dn) dn {
	cb, cp := beta.cos(), phi.cos()
	return cb.mul(cb).sub(cp.mul(cp)).sqrt()
}

func evalRankineKa(x []dn) (dn, error) {
	if err := rankineCheck(x[0].v, x[1].v); err != nil {
		return dn{}, err
	}
	s, cb := rankineS(x[0], x[1]), x[1].cos()
	return cb.mul(cb.sub(s)).div(cb.add(s)), nil
}

func evalRankineKp(x []dn) (dn, error) {
	if err := rankineCheck(x[0].v, x[1].v); err != nil {
		return dn{}, err
	}
	s, cb := rankineS(x[0], x[1]), x[1].cos()
	return cb.mul(cb.add(s)).div(cb.sub(s)), nil
}

func evalCrack(x []dn) (dn, error) {
	if err := atLeast(x[0].v, 0, "c"); err != nil {
		return dn{}, err
	}
	if err := above(x[1].v, 0, "gamma"); err != nil {
		return dn{}, err
	}
	if err := above(x[2].v, 0, "ka"); err != nil {
		return dn{}, err
	}
	return x[0].mul(x[0].k(2)).div(x[1].mul(x[2].sqrt())), nil
}

// RankineCoefficients are the active and passive Rankine coefficients.
type RankineCoefficients struct{ Ka, Kp float64 }

// RankineCoefficientsOf gives Ka and Kp for the friction angle phi and the backfill slope beta (rad).
func RankineCoefficientsOf(phi, beta float64) (RankineCoefficients, error) {
	ka, err := RankineKa(phi, beta)
	if err != nil {
		return RankineCoefficients{}, err
	}
	kp, err := RankineKp(phi, beta)
	if err != nil {
		return RankineCoefficients{}, err
	}
	return RankineCoefficients{Ka: ka, Kp: kp}, nil
}

// LateralOutput selects one result of RankineLateralForce for the U and Propagate forms.
type LateralOutput int

// The results of RankineLateralForce.
const (
	// TopPressure is the pressure at the top (Pa); negative for tension.
	TopPressure LateralOutput = iota + 1
	// BottomPressure is the pressure at the bottom (Pa).
	BottomPressure
	// ForceKept is the force (N/m) with the tension zone kept.
	ForceKept
	// ArmKept is the height of its line of action above the base (m).
	ArmKept
	// ForceCut is the force (N/m) with the tension zone left out.
	ForceCut
	// ArmCut is the height of its line of action above the base (m), tension zone left out.
	ArmCut
)

func evalLateral(out LateralOutput, active bool, x []dn) (dn, error) {
	k, g, h, c, q := x[0], x[1], x[2], x[3], x[4]
	for _, ck := range []struct {
		v    float64
		arg  string
		zero bool
	}{{k.v, "k", false}, {g.v, "gamma", false}, {h.v, "h", false}, {c.v, "c", true}, {q.v, "surcharge", true}} {
		var err error
		if ck.zero {
			err = atLeast(ck.v, 0, ck.arg)
		} else {
			err = above(ck.v, 0, ck.arg)
		}
		if err != nil {
			return dn{}, err
		}
	}
	twoCRk := c.mul(c.k(2)).mul(k.sqrt())
	top := k.mul(q).add(twoCRk)
	if active {
		top = k.mul(q).sub(twoCRk)
	}
	bottom := top.add(k.mul(g).mul(h))
	keptF := h.mul(top.add(bottom)).div(h.k(2))
	sum := top.add(bottom)
	keptArm := func() (dn, error) {
		if math.Abs(sum.v) > 0 {
			return h.mul(top.mul(top.k(2)).add(bottom)).div(sum.mul(sum.k(3))), nil
		}
		return dn{}, outOfRange("surcharge")
	}
	cut := top.v < 0 && active
	hp := bottom.div(k.mul(g))
	cutF := keptF
	if cut {
		cutF = bottom.mul(hp).div(bottom.k(2))
		if bottom.v <= 0 {
			cutF = bottom.k(0)
		}
	}
	cutArm := func() (dn, error) {
		switch {
		case !cut:
			return keptArm()
		case bottom.v <= 0:
			return dn{}, outOfRange("h")
		}
		return hp.div(hp.k(3)), nil
	}
	switch out {
	case TopPressure:
		return top, nil
	case BottomPressure:
		return bottom, nil
	case ForceKept:
		return keptF, nil
	case ArmKept:
		return keptArm()
	case ForceCut:
		return cutF, nil
	case ArmCut:
		return cutArm()
	}
	return dn{}, outOfRange("output")
}

// LateralForce holds the results of RankineLateralForce. An arm is nil when the force is 0.
type LateralForce struct {
	TopPressure, BottomPressure, ForceKept float64
	ArmKept                                *float64
	ForceCut                               float64
	ArmCut                                 *float64
}

var lateralNames = []string{"k", "gamma", "h", "c", "surcharge"}
var lateralLimits = []Limit{limPos, limPos, limPos, limPos, limPos}

// RankineLateralForce gives the Rankine lateral pressure on a vertical wall of height h:
// sigma = k (q + gamma z) -+ 2 c sqrt(k) (minus for the active case, plus for the passive case). Units: k
// dimensionless, gamma in N/m^3, h in m, c and surcharge in Pa; forces in N per m of wall.
func RankineLateralForce(k, gamma, h, c, surcharge float64, active bool) (LateralForce, error) {
	v := []float64{k, gamma, h, c, surcharge}
	get := func(o LateralOutput) (float64, error) {
		return wallValue(func(x []dn) (dn, error) { return evalLateral(o, active, x) }, v)
	}
	arm := func(o LateralOutput) (*float64, error) {
		a, err := get(o)
		var e *Error
		if err != nil && asError(err, &e) && e.Kind == KindOutOfRange && (e.Argument == "surcharge" || e.Argument == "h") {
			if _, errF := get(ForceKept); errF == nil {
				return nil, nil
			}
		}
		if err != nil {
			return nil, err
		}
		return &a, nil
	}
	var f LateralForce
	var err error
	for _, p := range []struct {
		to *float64
		o  LateralOutput
	}{{&f.TopPressure, TopPressure}, {&f.BottomPressure, BottomPressure}, {&f.ForceKept, ForceKept}, {&f.ForceCut, ForceCut}} {
		if *p.to, err = get(p.o); err != nil {
			return LateralForce{}, err
		}
	}
	if f.ArmKept, err = arm(ArmKept); err != nil {
		return LateralForce{}, err
	}
	if f.ArmCut, err = arm(ArmCut); err != nil {
		return LateralForce{}, err
	}
	return f, nil
}

// RankineLateralForceU gives one result of RankineLateralForce with a standard deviation for each input.
func RankineLateralForceU(output LateralOutput, active bool, k, gamma, h, c, surcharge Measured) (Uncertain, error) {
	p, err := RankineLateralForcePropagate(output, active, []float64{k.value, gamma.value, h.value, c.value, surcharge.value},
		[]float64{k.stdDev, gamma.stdDev, h.stdDev, c.stdDev, surcharge.stdDev}, nil)
	if err != nil {
		return Uncertain{}, err
	}
	return p.Output, nil
}

// RankineLateralForcePropagate is the low-level form of one result: correlated inputs and the gradient.
func RankineLateralForcePropagate(output LateralOutput, active bool, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return wallPropagate(func(x []dn) (dn, error) { return evalLateral(output, active, x) }, lateralNames, lateralLimits, values, stdDevs, corr)
}

// Coulomb, at rest and Mononobe-Okabe

func trigCheck(phi, delta, beta, theta float64) error {
	if err := within(phi, 0, math.Pi/2, "phi"); err != nil {
		return err
	}
	if err := within(delta, 0, phi, "delta"); err != nil {
		return err
	}
	if err := within(beta, -math.Pi/2, math.Pi/2, "beta"); err != nil {
		return err
	}
	q := math.Pi / 4
	lim := q * 2 / 3 * 2
	return within(theta, -lim, lim, "theta")
}

// activeK is the Coulomb / Mononobe-Okabe active coefficient with the seismic angle psi (0 gives Coulomb).
func activeK(x []dn) (dn, error) {
	phi, delta, beta, theta, psi := x[0], x[1], x[2], x[3], x[4]
	if err := trigCheck(phi.v, delta.v, beta.v, theta.v); err != nil {
		return dn{}, err
	}
	if err := within(psi.v, 0, math.Pi/2, "psi"); err != nil {
		return dn{}, err
	}
	r := phi.sub(beta).sub(psi)
	if r.v < 0 {
		return dn{}, outOfRange("phi-beta-psi")
	}
	num := phi.sub(theta).sub(psi).cos()
	n2 := num.mul(num)
	ct := theta.cos()
	a := delta.add(theta).add(psi).cos()
	root := phi.add(delta).sin().mul(r.sin()).div(a.mul(beta.sub(theta).cos())).sqrt()
	one := root.add(root.k(1))
	return n2.div(psi.cos().mul(ct).mul(ct).mul(a).mul(one).mul(one)), nil
}

func passiveK(x []dn) (dn, error) {
	phi, delta, beta, theta, psi := x[0], x[1], x[2], x[3], x[4]
	if err := trigCheck(phi.v, delta.v, beta.v, theta.v); err != nil {
		return dn{}, err
	}
	if err := within(psi.v, 0, math.Pi/2, "psi"); err != nil {
		return dn{}, err
	}
	num := phi.add(theta).sub(psi).cos()
	n2 := num.mul(num)
	ct := theta.cos()
	a := delta.sub(theta).add(psi).cos()
	root := phi.add(delta).sin().mul(phi.add(beta).sub(psi).sin()).div(a.mul(beta.sub(theta).cos())).sqrt()
	one := root.k(1).sub(root)
	if one.v <= 0 {
		return dn{}, outOfRange("phi")
	}
	return n2.div(psi.cos().mul(ct).mul(ct).mul(a).mul(one).mul(one)), nil
}

func evalCoulombKa(x []dn) (dn, error) { return activeK([]dn{x[0], x[1], x[2], x[3], x[0].k(0)}) }
func evalCoulombKp(x []dn) (dn, error) { return passiveK([]dn{x[0], x[1], x[2], x[3], x[0].k(0)}) }

// CoulombCoefficients are the active and passive Coulomb coefficients.
type CoulombCoefficients struct{ Ka, Kp float64 }

// CoulombCoefficientsOf gives Ka and Kp for phi, delta, beta and theta (rad).
func CoulombCoefficientsOf(phi, delta, beta, theta float64) (CoulombCoefficients, error) {
	ka, err := CoulombKa(phi, delta, beta, theta)
	if err != nil {
		return CoulombCoefficients{}, err
	}
	kp, err := CoulombKp(phi, delta, beta, theta)
	if err != nil {
		return CoulombCoefficients{}, err
	}
	return CoulombCoefficients{Ka: ka, Kp: kp}, nil
}

func evalAtRest(x []dn) (dn, error) {
	if err := within(x[0].v, 0, math.Pi/2, "phi"); err != nil {
		return dn{}, err
	}
	if !(isFinite(x[1].v) && x[1].v >= 1) {
		return dn{}, outOfRange("ocr")
	}
	s := x[0].sin()
	return s.k(1).sub(s).mul(x[1].pow(s)), nil
}

func evalMO(passive bool, x []dn) (dn, error) {
	kh, kv := x[4], x[5]
	if err := atLeast(kh.v, 0, "kh"); err != nil {
		return dn{}, err
	}
	if err := within(kv.v, -1, 1, "kv"); err != nil {
		return dn{}, err
	}
	if kv.v >= 1 {
		return dn{}, outOfRange("kv")
	}
	psi := kh.div(kv.k(1).sub(kv)).atan()
	y := []dn{x[0], x[1], x[2], x[3], psi}
	if passive {
		return passiveK(y)
	}
	return activeK(y)
}

func evalMoKa(x []dn) (dn, error) { return evalMO(false, x) }
func evalMoKp(x []dn) (dn, error) { return evalMO(true, x) }

func evalMoForce(x []dn) (dn, error) {
	if err := above(x[6].v, 0, "gamma"); err != nil {
		return dn{}, err
	}
	if err := above(x[7].v, 0, "h"); err != nil {
		return dn{}, err
	}
	k, err := evalMO(false, x[:6])
	if err != nil {
		return dn{}, err
	}
	return x[6].mul(x[7]).mul(x[7]).mul(x[5].k(1).sub(x[5])).mul(k).div(k.k(2)), nil
}

// Stability of a gravity wall

func evalOverturning(x []dn) (dn, error) {
	if err := above(x[0].v, 0, "resisting_moment"); err != nil {
		return dn{}, err
	}
	if err := above(x[1].v, 0, "overturning_moment"); err != nil {
		return dn{}, err
	}
	return x[0].div(x[1]), nil
}

func evalSliding(x []dn) (dn, error) {
	for _, ck := range []struct {
		v    float64
		arg  string
		zero bool
	}{{x[0].v, "vertical", false}, {x[2].v, "adhesion", true}, {x[3].v, "b", false}, {x[4].v, "passive", true}, {x[5].v, "horizontal", false}} {
		var err error
		if ck.zero {
			err = atLeast(ck.v, 0, ck.arg)
		} else {
			err = above(ck.v, 0, ck.arg)
		}
		if err != nil {
			return dn{}, err
		}
	}
	if err := within(x[1].v, 0, math.Pi/2, "base_friction"); err != nil {
		return dn{}, err
	}
	t := x[1].sin().div(x[1].cos())
	return x[0].mul(t).add(x[2].mul(x[3])).add(x[4]).div(x[5]), nil
}

func evalEccentricity(x []dn) (dn, error) {
	if err := above(x[0].v, 0, "b"); err != nil {
		return dn{}, err
	}
	if err := atLeast(x[1].v, 0, "resisting_moment"); err != nil {
		return dn{}, err
	}
	if err := atLeast(x[2].v, 0, "overturning_moment"); err != nil {
		return dn{}, err
	}
	if err := above(x[3].v, 0, "vertical"); err != nil {
		return dn{}, err
	}
	return x[0].div(x[0].k(2)).sub(x[1].sub(x[2]).div(x[3])), nil
}

func evalQMax(x []dn) (dn, error) {
	if err := above(x[0].v, 0, "vertical"); err != nil {
		return dn{}, err
	}
	if err := above(x[1].v, 0, "b"); err != nil {
		return dn{}, err
	}
	if !isFinite(x[2].v) {
		return dn{}, outOfRange("e")
	}
	v, b := x[0], x[1]
	ea := x[2].abs()
	arm := b.div(b.k(2)).sub(ea)
	if arm.v <= 0 {
		return dn{}, outOfRange("e")
	}
	if ea.v <= b.v/6 {
		return v.div(b).mul(ea.mul(ea.k(6)).div(b).add(ea.k(1))), nil
	}
	return v.mul(v.k(2)).div(arm.mul(arm.k(3))), nil
}

func evalQMin(x []dn) (dn, error) {
	if err := above(x[0].v, 0, "vertical"); err != nil {
		return dn{}, err
	}
	if err := above(x[1].v, 0, "b"); err != nil {
		return dn{}, err
	}
	if !isFinite(x[2].v) || math.Abs(x[2].v) >= x[1].v/2 {
		return dn{}, outOfRange("e")
	}
	v, b := x[0], x[1]
	ea := x[2].abs()
	if ea.v <= b.v/6 {
		return v.div(b).mul(ea.k(1).sub(ea.mul(ea.k(6)).div(b))), nil
	}
	return ea.k(0), nil
}

// WallForce is one force on the wall (N per m) with its arms (m) about the toe.
type WallForce struct{ Vertical, Horizontal, ArmX, ArmY float64 }

// WallStability holds the sums and the checks of RetainingWallStability.
type WallStability struct {
	Vertical, Horizontal, ResistingMoment, OverturningMoment float64
	Overturning, Sliding, Eccentricity, QMax, QMin           float64
}

// RetainingWallStability sums the forces and gives the safety factors against overturning and sliding, the
// eccentricity and the base pressures. b is the base width (m); baseFriction is in rad; adhesion and passive
// follow SlidingSafetyFactor.
func RetainingWallStability(forces []WallForce, b, baseFriction, adhesion, passive float64) (WallStability, error) {
	if len(forces) == 0 {
		return WallStability{}, outOfRange("forces")
	}
	var v, h, mr, mo float64
	for _, f := range forces {
		for _, c := range []struct {
			x float64
			n string
		}{{f.Vertical, "vertical"}, {f.Horizontal, "horizontal"}, {f.ArmX, "arm_x"}, {f.ArmY, "arm_y"}} {
			if !isFinite(c.x) {
				return WallStability{}, outOfRange(c.n)
			}
		}
		v += f.Vertical
		h += f.Horizontal
		if m := f.Vertical*f.ArmX - f.Horizontal*f.ArmY; m >= 0 {
			mr += m
		} else {
			mo -= m
		}
	}
	s := WallStability{Vertical: v, Horizontal: h, ResistingMoment: mr, OverturningMoment: mo}
	var err error
	if s.Overturning, err = OverturningSafetyFactor(mr, mo); err != nil {
		return WallStability{}, err
	}
	if s.Sliding, err = SlidingSafetyFactor(v, baseFriction, adhesion, b, passive, h); err != nil {
		return WallStability{}, err
	}
	if s.Eccentricity, err = Eccentricity(b, mr, mo, v); err != nil {
		return WallStability{}, err
	}
	if s.QMax, err = BasePressureMax(v, b, s.Eccentricity); err != nil {
		return WallStability{}, err
	}
	if s.QMin, err = BasePressureMin(v, b, s.Eccentricity); err != nil {
		return WallStability{}, err
	}
	return s, nil
}
