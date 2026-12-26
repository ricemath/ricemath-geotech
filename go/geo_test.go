package geotech_test

import (
	"errors"
	"math"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
	"github.com/ricemath/ricemath-geotech/go/internal/fixture"
)

type geoFunc struct {
	plain func(x []float64) (float64, error)
	prop  func(v, sd []float64, corr [][]float64) (geotech.Propagated, error)
	bad   []float64 // one invalid input
	arg   string    // the argument that the invalid input breaks
}

// geoFuncs has the plain and the Propagate form of each function of the slope, pile and liquefaction tables.
var geoFuncs = map[string]geoFunc{
	"infinite_slope_safety": {
		plain: func(x []float64) (float64, error) { return geotech.InfiniteSlopeSafety(x[0], x[1], x[2], x[3], x[4]) },
		prop:  geotech.InfiniteSlopeSafetyPropagate,
		bad:   []float64{0, 5, 18e3, 5e3, 0.5}, arg: "beta",
	},
	"infinite_slope_safety_water": {
		plain: func(x []float64) (float64, error) {
			return geotech.InfiniteSlopeSafetyWater(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
		},
		prop: geotech.InfiniteSlopeSafetyWaterPropagate,
		bad:  []float64{0.3, 5, 18e3, 20e3, 9810, 0, 0.5, 1.5}, arg: "m",
	},
	"pile_alpha_side": {
		plain: func(x []float64) (float64, error) { return geotech.PileAlphaSide(x[0], x[1], x[2], x[3]) },
		prop:  geotech.PileAlphaSidePropagate,
		bad:   []float64{0.5, 50e3, 0, 10}, arg: "p",
	},
	"pile_beta": {
		plain: func(x []float64) (float64, error) { return geotech.PileBeta(x[0], x[1]) },
		prop:  geotech.PileBetaPropagate,
		bad:   []float64{1, math.Pi / 2}, arg: "delta",
	},
	"pile_beta_side": {
		plain: func(x []float64) (float64, error) { return geotech.PileBetaSide(x[0], x[1], x[2], x[3]) },
		prop:  geotech.PileBetaSidePropagate,
		bad:   []float64{-0.1, 100e3, 1, 5}, arg: "beta",
	},
	"pile_tip": {
		plain: func(x []float64) (float64, error) { return geotech.PileTip(x[0], x[1], x[2], x[3], x[4]) },
		prop:  geotech.PileTipPropagate,
		bad:   []float64{0, 50e3, 9, 0, 0}, arg: "area",
	},
	"pile_allowable_load": {
		plain: func(x []float64) (float64, error) { return geotech.PileAllowableLoad(x[0], x[1]) },
		prop:  geotech.PileAllowableLoadPropagate,
		bad:   []float64{900e3, 0}, arg: "fs",
	},
	"pile_alpha_transition": {
		plain: func(x []float64) (float64, error) { return geotech.PileAlphaTransition(x[0], x[1], x[2], x[3]) },
		prop:  geotech.PileAlphaTransitionPropagate,
		bad:   []float64{1, 1, 0.28, math.NaN()}, arg: "exponent",
	},
	"pile_block_capacity": {
		plain: func(x []float64) (float64, error) { return geotech.PileBlockCapacity(x[0], x[1], x[2], x[3], x[4]) },
		prop:  geotech.PileBlockCapacityPropagate,
		bad:   []float64{3, 3, 10, -1, 450e3}, arg: "side_shear",
	},
	"pile_group_capacity": {
		plain: func(x []float64) (float64, error) { return geotech.PileGroupCapacity(x[0], x[1], x[2], x[3]) },
		prop:  geotech.PileGroupCapacityPropagate,
		bad:   []float64{0.5, 300e3, 0.8, 1}, arg: "n",
	},
	"cyclic_stress_ratio": {
		plain: func(x []float64) (float64, error) { return geotech.CyclicStressRatio(x[1], x[2], x[3], x[4]) },
		prop:  geotech.CyclicStressRatioPropagate,
		bad:   []float64{0.65, 0.2, 100e3, 60e3, 1.5}, arg: "r_d",
	},
	"magnitude_scaling_factor": {
		plain: func(x []float64) (float64, error) { return geotech.MagnitudeScalingFactor(x[0], x[1]) },
		prop:  geotech.MagnitudeScalingFactorPropagate,
		bad:   []float64{0, -2.56}, arg: "m",
	},
	"liquefaction_safety": {
		plain: func(x []float64) (float64, error) { return geotech.LiquefactionSafety(x[0], x[1], x[2]) },
		prop:  geotech.LiquefactionSafetyPropagate,
		bad:   []float64{0.25, 2, 0}, arg: "csr",
	},
}

func closeTo(got, want float64) bool {
	return math.Abs(got-want) <= 1e-9*math.Max(math.Abs(want), 1e-12)
}

func TestGeoReplay(t *testing.T) {
	seen := map[string]int{}
	for _, module := range []string{"slope", "pile", "liquefaction"} {
		rows, err := fixture.Read("../tests/data", module)
		if err != nil {
			t.Fatal(err)
		}
		for _, r := range rows {
			f, ok := geoFuncs[r.Name]
			if !ok {
				t.Fatalf("%s: no Go function for the table row", r.Name)
			}
			got, err := f.plain(r.Inputs)
			if err != nil {
				t.Fatalf("%s %v: %v", r.Name, r.Inputs, err)
			}
			// the same tolerance as the Rust tests of the module
			tol := 1e-9
			if module != "slope" {
				tol = 1e-12
			}
			if math.Abs(got-r.Value) > tol*math.Max(math.Abs(r.Value), 1e-12) {
				t.Errorf("%s %v: got %v want %v", r.Name, r.Inputs, got, r.Value)
			}
			want, err := fixture.Floats(r.Fields[3])
			if err != nil {
				t.Fatal(err)
			}
			p, err := f.prop(r.Inputs, make([]float64, len(r.Inputs)), nil)
			if err != nil {
				t.Fatalf("%s propagate: %v", r.Name, err)
			}
			if p.Output.Value != got {
				t.Errorf("%s: Propagate value %v differs from the plain call %v", r.Name, p.Output.Value, got)
			}
			scale := 0.0
			for _, g := range want {
				scale = math.Max(scale, math.Abs(g))
			}
			if len(p.Gradient) != len(want) {
				t.Fatalf("%s: gradient length %d want %d", r.Name, len(p.Gradient), len(want))
			}
			for i := range want {
				if math.Abs(p.Gradient[i]-want[i]) > 1e-9*math.Max(scale, 1e-300) {
					t.Errorf("%s d%d: got %v want %v", r.Name, i, p.Gradient[i], want[i])
				}
			}
			seen[r.Name]++
		}
	}
	for name := range geoFuncs {
		if seen[name] == 0 {
			t.Errorf("no table row replayed for %s", name)
		}
	}
}

func TestGeoInvalidInput(t *testing.T) {
	for name, f := range geoFuncs {
		_, err := f.plain(f.bad)
		wantOutOfRange(t, name, f.arg, err)
		if !errors.Is(err, geotech.ErrOutOfRange) {
			t.Errorf("%s: errors.Is failed", name)
		}
		if _, err := f.prop(f.bad, make([]float64, len(f.bad)), nil); err == nil {
			t.Errorf("%s: Propagate accepted the invalid input", name)
		}
	}
}

func wantOutOfRange(t *testing.T, name, arg string, err error) {
	t.Helper()
	var e *geotech.Error
	if !errors.As(err, &e) || e.Kind != geotech.KindOutOfRange || e.Argument != arg {
		t.Errorf("%s: error %v, want out of range for %s", name, err, arg)
	}
}

func TestPileTotalCapacity(t *testing.T) {
	got, err := geotech.PileTotalCapacity([]float64{100, 50}, 25)
	if err != nil || got != 175 {
		t.Errorf("got %v %v", got, err)
	}
	_, err = geotech.PileTotalCapacity([]float64{100, -1}, 25)
	wantOutOfRange(t, "pile_total_capacity", "side", err)
	_, err = geotech.PileTotalCapacity(nil, -1)
	wantOutOfRange(t, "pile_total_capacity", "tip", err)
	_, err = geotech.PileTotalCapacity([]float64{math.MaxFloat64, math.MaxFloat64}, 0)
	var e *geotech.Error
	if !errors.As(err, &e) || e.Kind != geotech.KindNotFinite {
		t.Errorf("overflow: %v", err)
	}
}

func TestMagnitudeScalingFactorSet(t *testing.T) {
	got, err := geotech.MagnitudeScalingFactorSet(6, geotech.NCEERUpper)
	if err != nil || math.Abs(got-math.Pow(6.0/7.5, -3.3)) > 1e-12 {
		t.Errorf("upper: %v %v", got, err)
	}
	_, err = geotech.MagnitudeScalingFactorSet(8, geotech.NCEERUpper)
	wantOutOfRange(t, "magnitude_scaling_factor_set", "m", err)
	if _, err = geotech.MagnitudeScalingFactorSet(8, geotech.NCEERLower); err != nil {
		t.Error(err)
	}
	if s, ok := geotech.MsfSetByKey("nceer_msf_lower"); !ok || s.N != -2.56 {
		t.Errorf("by key: %v %v", s, ok)
	}
	if _, ok := geotech.MsfSetByKey("nope"); ok {
		t.Error("unknown key found")
	}
}

func TestCyclicStressRatioSettingsAndUncertain(t *testing.T) {
	s := geotech.DefaultSettings()
	s.EquivalentStressFraction = geotech.Exact(0.5)
	a, _ := geotech.CyclicStressRatio(0.2, 100e3, 60e3, 0.95)
	b, err := geotech.CyclicStressRatioWith(s, 0.2, 100e3, 60e3, 0.95)
	if err != nil || math.Abs(a/b-0.65/0.5) > 1e-14 {
		t.Errorf("settings: %v %v %v", a, b, err)
	}
	m := func(v, sd float64) geotech.Measured { x, _ := geotech.NewMeasured(v, sd); return x }
	u, err := geotech.CyclicStressRatioU(m(0.2, 0.02), m(100e3, 1e3), m(60e3, 1e3), geotech.Exact(0.95))
	if err != nil || u.Value != a || !(u.StdDev > 0) {
		t.Errorf("U: %v %v", u, err)
	}
	if _, err := geotech.CyclicStressRatioWithU(s, m(0.2, 0.02), m(100e3, 1e3), m(60e3, 1e3), geotech.Exact(0.95)); err != nil {
		t.Error(err)
	}
	if _, err := geotech.CyclicStressRatioPropagate([]float64{0.65, 0.2, 1e5, 6e4, 0.95}, []float64{0, -1, 0, 0, 0}, nil); !errors.Is(err, geotech.ErrBadStdDev) {
		t.Errorf("bad std dev: %v", err)
	}
	if _, err := geotech.CyclicStressRatioPropagate([]float64{0.2}, []float64{0}, nil); err == nil {
		t.Error("wrong length accepted")
	}
}

func TestGeoUncertainForms(t *testing.T) {
	m := func(v, sd float64) geotech.Measured { x, _ := geotech.NewMeasured(v, sd); return x }
	u, err := geotech.PileAlphaSideU(m(0.5, 0.05), m(50e3, 5e3), m(1.2, 0), m(10, 0))
	if err != nil || u.Value != 300e3 || !(u.StdDev > 0) {
		t.Errorf("pile_alpha_side_u: %v %v", u, err)
	}
	if _, err := geotech.InfiniteSlopeSafetyU(m(0.35, 0.01), m(5, 0.1), m(18e3, 500), m(5e3, 500), m(0.52, 0.02)); err != nil {
		t.Error(err)
	}
	if _, err := geotech.MagnitudeScalingFactorU(m(6, 0.1), m(-2.56, 0.1)); err != nil {
		t.Error(err)
	}
	if _, err := geotech.LiquefactionSafetyU(m(0.25, 0.02), m(2, 0.1), m(0.5, 0.05)); err != nil {
		t.Error(err)
	}
	if _, err := geotech.PileGroupCapacityU(m(9, 0), m(300e3, 1e4), m(0.8, 0.05), m(2000e3, 1e5)); err != nil {
		t.Error(err)
	}
}
