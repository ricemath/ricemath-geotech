package geotech

import "math"

// This file ports the forward-mode differentiation of src/bearing.rs: a value and its exact partial derivatives.
// A nil gradient means a constant (the plain calls use no gradient).

type dual struct {
	v float64
	g []float64
}

func dc(v float64) dual { return dual{v: v} }

func dvar(v float64, i, n int) dual {
	g := make([]float64, n)
	g[i] = 1
	return dual{v: v, g: g}
}

func gradOf(a dual, n int) []float64 {
	out := make([]float64, n)
	copy(out, a.g)
	return out
}

func (a dual) mapd(f, df float64) dual {
	if a.g == nil {
		return dual{v: f}
	}
	g := make([]float64, len(a.g))
	for i, x := range a.g {
		g[i] = x * df
	}
	return dual{v: f, g: g}
}

func lenOf(a, b dual) int { return max(len(a.g), len(b.g)) }

func at(g []float64, i int) float64 {
	if i < len(g) {
		return g[i]
	}
	return 0
}

func (a dual) add(o dual) dual {
	n := lenOf(a, o)
	if n == 0 {
		return dual{v: a.v + o.v}
	}
	g := make([]float64, n)
	for i := range g {
		g[i] = at(a.g, i) + at(o.g, i)
	}
	return dual{v: a.v + o.v, g: g}
}

func (a dual) sub(o dual) dual {
	n := lenOf(a, o)
	if n == 0 {
		return dual{v: a.v - o.v}
	}
	g := make([]float64, n)
	for i := range g {
		g[i] = at(a.g, i) - at(o.g, i)
	}
	return dual{v: a.v - o.v, g: g}
}

func (a dual) neg() dual { return a.mapd(-a.v, -1) }

func (a dual) mul(o dual) dual {
	n := lenOf(a, o)
	if n == 0 {
		return dual{v: a.v * o.v}
	}
	g := make([]float64, n)
	for i := range g {
		g[i] = at(a.g, i)*o.v + a.v*at(o.g, i)
	}
	return dual{v: a.v * o.v, g: g}
}

func (a dual) div(o dual) dual {
	q := a.v / o.v
	n := lenOf(a, o)
	if n == 0 {
		return dual{v: q}
	}
	g := make([]float64, n)
	for i := range g {
		g[i] = (at(a.g, i) - q*at(o.g, i)) / o.v
	}
	return dual{v: q, g: g}
}

func dexp(x dual) dual {
	e := math.Exp(x.v)
	return x.mapd(e, e)
}

func dsin(x dual) dual { return x.mapd(math.Sin(x.v), math.Cos(x.v)) }
func dcos(x dual) dual { return x.mapd(math.Cos(x.v), -math.Sin(x.v)) }
func dtan(x dual) dual {
	t := math.Tan(x.v)
	return x.mapd(t, 1+t*t)
}
func datan(x dual) dual { return x.mapd(math.Atan(x.v), 1/(1+x.v*x.v)) }

// dsqrt is the square root. At 0 the derivative is infinite and the caller gets a not-finite error.
func dsqrt(x dual) dual {
	s := math.Sqrt(x.v)
	d := math.Inf(1)
	if x.v > 0 {
		d = 0.5 / s
	}
	return x.mapd(s, d)
}

func dpowi(x dual, n int) dual {
	r := dc(1)
	for i := 0; i < n; i++ {
		r = r.mul(x)
	}
	return r
}

// dexpm1OverX is (exp(x) - 1)/x with the value 1 at 0 (a series for small x).
func dexpm1OverX(x dual) dual {
	t := x.v
	var f, df float64
	if math.Abs(t) < 1.0/1000.0 {
		f = 1 + t*(0.5+t*(1.0/6.0+t*(1.0/24.0+t*(1.0/120.0+t/720.0))))
		df = 0.5 + t*(1.0/3.0+t*(1.0/8.0+t*(1.0/30.0+t/144.0)))
	} else {
		m := math.Expm1(t)
		f, df = m/t, (math.Exp(t)*t-m)/(t*t)
	}
	return x.mapd(f, df)
}

func atLeastD(a dual, floor float64) dual {
	if a.v < floor {
		return dc(floor)
	}
	return a
}

func finiteD(x dual, name string) (dual, error) {
	ok := isFinite(x.v)
	for _, g := range x.g {
		ok = ok && isFinite(g)
	}
	if !ok {
		return dual{}, &Error{Kind: KindNotFinite, Argument: name}
	}
	return x, nil
}

func nonneg(x float64, name string) error { return atLeast(x, 0, name) }

func positive(x float64, name string) error { return above(x, 0, name) }

func angle(x float64, name string) error {
	if isFinite(x) && x >= 0 && x < math.Pi/2 {
		return nil
	}
	return outOfRange(name)
}
