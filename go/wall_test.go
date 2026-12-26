package geotech_test

import (
	"errors"
	"math"
	"strings"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
	"github.com/ricemath/ricemath-geotech/go/internal/fixture"
)

type wallFn struct {
	plain func(v []float64) (float64, error)
	prop  func(v, sd []float64) (geotech.Propagated, error)
}

func single(plain func(v []float64) (float64, error), prop func(v, sd []float64, c [][]float64) (geotech.Propagated, error)) wallFn {
	return wallFn{plain, func(v, sd []float64) (geotech.Propagated, error) { return prop(v, sd, nil) }}
}

var wallFns = map[string]wallFn{
	"rankine_ka": single(func(v []float64) (float64, error) { return geotech.RankineKa(v[0], v[1]) }, geotech.RankineKaPropagate),
	"rankine_kp": single(func(v []float64) (float64, error) { return geotech.RankineKp(v[0], v[1]) }, geotech.RankineKpPropagate),
	"rankine_tension_crack_depth": single(func(v []float64) (float64, error) {
		return geotech.RankineTensionCrackDepth(v[0], v[1], v[2])
	}, geotech.RankineTensionCrackDepthPropagate),
	"coulomb_ka": single(func(v []float64) (float64, error) { return geotech.CoulombKa(v[0], v[1], v[2], v[3]) }, geotech.CoulombKaPropagate),
	"coulomb_kp": single(func(v []float64) (float64, error) { return geotech.CoulombKp(v[0], v[1], v[2], v[3]) }, geotech.CoulombKpPropagate),
	"at_rest_coefficient": single(func(v []float64) (float64, error) { return geotech.AtRestCoefficient(v[0], v[1]) },
		geotech.AtRestCoefficientPropagate),
	"mononobe_okabe_ka": single(func(v []float64) (float64, error) {
		return geotech.MononobeOkabeKa(v[0], v[1], v[2], v[3], v[4], v[5])
	}, geotech.MononobeOkabeKaPropagate),
	"mononobe_okabe_kp": single(func(v []float64) (float64, error) {
		return geotech.MononobeOkabeKp(v[0], v[1], v[2], v[3], v[4], v[5])
	}, geotech.MononobeOkabeKpPropagate),
	"mononobe_okabe_force": single(func(v []float64) (float64, error) {
		return geotech.MononobeOkabeForce(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
	}, geotech.MononobeOkabeForcePropagate),
	"overturning_safety_factor": single(func(v []float64) (float64, error) { return geotech.OverturningSafetyFactor(v[0], v[1]) },
		geotech.OverturningSafetyFactorPropagate),
	"sliding_safety_factor": single(func(v []float64) (float64, error) {
		return geotech.SlidingSafetyFactor(v[0], v[1], v[2], v[3], v[4], v[5])
	}, geotech.SlidingSafetyFactorPropagate),
	"eccentricity": single(func(v []float64) (float64, error) { return geotech.Eccentricity(v[0], v[1], v[2], v[3]) },
		geotech.EccentricityPropagate),
	"base_pressure_max": single(func(v []float64) (float64, error) { return geotech.BasePressureMax(v[0], v[1], v[2]) },
		geotech.BasePressureMaxPropagate),
	"base_pressure_min": single(func(v []float64) (float64, error) { return geotech.BasePressureMin(v[0], v[1], v[2]) },
		geotech.BasePressureMinPropagate),
}

var lateralOutputs = map[string]geotech.LateralOutput{
	"top": geotech.TopPressure, "bottom": geotech.BottomPressure, "kept": geotech.ForceKept,
	"arm_kept": geotech.ArmKept, "cut": geotech.ForceCut, "arm_cut": geotech.ArmCut,
}

// wallRow finds the functions of a line of tests/data/wall.tsv.
func wallRow(name string) (wallFn, bool) {
	if f, ok := wallFns[name]; ok {
		return f, true
	}
	rest, ok := strings.CutPrefix(name, "lateral_")
	if !ok {
		return wallFn{}, false
	}
	i := strings.LastIndex(rest, "_")
	out, active := lateralOutputs[rest[:i]], rest[i+1:] == "active"
	return wallFn{
		plain: func(v []float64) (float64, error) {
			f, err := geotech.RankineLateralForce(v[0], v[1], v[2], v[3], v[4], active)
			if err != nil {
				return 0, err
			}
			pick := map[geotech.LateralOutput]float64{geotech.TopPressure: f.TopPressure, geotech.BottomPressure: f.BottomPressure,
				geotech.ForceKept: f.ForceKept, geotech.ForceCut: f.ForceCut}
			if out == geotech.ArmKept && f.ArmKept != nil {
				return *f.ArmKept, nil
			}
			if out == geotech.ArmCut && f.ArmCut != nil {
				return *f.ArmCut, nil
			}
			return pick[out], nil
		},
		prop: func(v, sd []float64) (geotech.Propagated, error) {
			return geotech.RankineLateralForcePropagate(out, active, v, sd, nil)
		},
	}, true
}

func TestWallEqualsTheOracle(t *testing.T) {
	rows, err := fixture.Read("../tests/data", "wall")
	if err != nil {
		t.Fatal(err)
	}
	counts := map[string]int{}
	for _, r := range rows {
		f, ok := wallRow(r.Name)
		if !ok {
			t.Errorf("no Go function for the line %s", r.Name)
			continue
		}
		counts[r.Name]++
		grad, err := fixture.Floats(r.Fields[3])
		if err != nil {
			t.Fatal(err)
		}
		got, err := f.plain(r.Inputs)
		if err != nil {
			t.Fatalf("%s %v: %v", r.Name, r.Inputs, err)
		}
		if !relOK(got, r.Value, 1e-9) {
			t.Errorf("%s %v: %v vs %v", r.Name, r.Inputs, got, r.Value)
		}
		p, err := f.prop(r.Inputs, make([]float64, len(r.Inputs)))
		if err != nil {
			t.Fatalf("%s %v: %v", r.Name, r.Inputs, err)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(got) || p.Output.StdDev != 0 {
			t.Errorf("%s %v: propagated value %v is not the plain value %v", r.Name, r.Inputs, p.Output.Value, got)
		}
		scale := 0.0
		for _, g := range grad {
			scale = math.Max(scale, math.Abs(g))
		}
		for i := range grad {
			if math.Abs(p.Gradient[i]-grad[i]) > 1e-9*math.Max(scale, 1e-300) {
				t.Errorf("%s %v d%d: %v vs %v", r.Name, r.Inputs, i, p.Gradient[i], grad[i])
			}
		}
	}
	for name := range wallFns {
		if counts[name] == 0 {
			t.Errorf("no line of %s in tests/data/wall.tsv", name)
		}
	}
	if len(counts) < 14+12 {
		t.Errorf("only %d kinds of lines replayed", len(counts))
	}
}

// outOfRangeFor checks the kind and the argument name of an error.
func outOfRangeFor(t *testing.T, what string, err error, arg string) {
	t.Helper()
	var e *geotech.Error
	if !errors.As(err, &e) || e.Kind != geotech.KindOutOfRange || e.Argument != arg || !errors.Is(err, geotech.ErrOutOfRange) {
		t.Errorf("%s: error %v, want out of range for %s", what, err, arg)
	}
}

func TestWallInvalidInputs(t *testing.T) {
	const phi = 0.5
	cases := map[string]struct {
		v   []float64
		arg string
	}{
		"rankine_ka":                  {[]float64{phi, 0.6}, "beta"},
		"rankine_kp":                  {[]float64{-1, 0}, "phi"},
		"rankine_tension_crack_depth": {[]float64{1, 1, 0}, "ka"},
		"coulomb_ka":                  {[]float64{phi, 0.6, 0, 0}, "delta"},
		"coulomb_kp":                  {[]float64{phi, 0.2, 0, 2}, "theta"},
		"at_rest_coefficient":         {[]float64{phi, 0.5}, "ocr"},
		"mononobe_okabe_ka":           {[]float64{phi, 0.2, 0, 0, -1, 0}, "kh"},
		"mononobe_okabe_kp":           {[]float64{phi, 0.2, 0, 0, 0.1, 1}, "kv"},
		"mononobe_okabe_force":        {[]float64{phi, 0.2, 0, 0, 0.1, 0, 0, 5}, "gamma"},
		"overturning_safety_factor":   {[]float64{0, 1}, "resisting_moment"},
		"sliding_safety_factor":       {[]float64{1, phi, 0, 1, 0, 0}, "horizontal"},
		"eccentricity":                {[]float64{1, 1, 1, 0}, "vertical"},
		"base_pressure_max":           {[]float64{1, 1, 0.5}, "e"},
		"base_pressure_min":           {[]float64{1, 0, 0.1}, "b"},
	}
	for name, c := range cases {
		f := wallFns[name]
		_, err := f.plain(c.v)
		outOfRangeFor(t, name, err, c.arg)
		_, err = f.prop(c.v, make([]float64, len(c.v)))
		outOfRangeFor(t, name+" propagate", err, c.arg)
	}
	_, err := geotech.RankineLateralForce(0.3, 18000, 0, 0, 0, true)
	outOfRangeFor(t, "rankine_lateral_force", err, "h")
	_, err = geotech.RankineCoefficients(0.2, 0.5)
	outOfRangeFor(t, "rankine_coefficients", err, "beta")
	_, err = geotech.CoulombCoefficients(0.2, 0.5, 0, 0)
	outOfRangeFor(t, "coulomb_coefficients", err, "delta")
	_, err = geotech.RetainingWallStability(nil, 3, 0.5, 0, 0)
	outOfRangeFor(t, "retaining_wall_stability", err, "forces")
	_, err = geotech.RetainingWallStability([]geotech.WallForce{{Vertical: math.NaN()}}, 3, 0.5, 0, 0)
	outOfRangeFor(t, "retaining_wall_stability", err, "vertical")
}

func TestWallUncertainForms(t *testing.T) {
	phi, _ := geotech.NewMeasured(math.Pi/6, 0.03)
	u, err := geotech.RankineKaU(phi, geotech.Exact(0))
	if err != nil || math.Abs(u.Value-1.0/3) > 1e-12 || !(u.StdDev > 0) {
		t.Errorf("RankineKaU: %v %v", u, err)
	}
	bad := geotech.Measured{}
	if m, err := geotech.NewMeasured(1, -1); err == nil || !errors.Is(err, geotech.ErrBadStdDev) {
		t.Errorf("negative std dev: %v %v", m, err)
	}
	_, err = geotech.RankineKaPropagate([]float64{0.5, 0}, []float64{-1, 0}, nil)
	if !errors.Is(err, geotech.ErrBadStdDev) {
		t.Errorf("bad std dev: %v", err)
	}
	_ = bad
	_, err = geotech.RankineKaPropagate([]float64{0.5, 0}, []float64{0, 0}, [][]float64{{1, 2}, {2, 1}})
	if !errors.Is(err, geotech.ErrBadCorrelation) {
		t.Errorf("bad correlation: %v", err)
	}
	if _, err = geotech.RankineLateralForceU(geotech.ForceKept, true, geotech.Exact(1.0/3), geotech.Exact(18000), geotech.Exact(5),
		geotech.Exact(0), geotech.Exact(0)); err != nil {
		t.Error(err)
	}
}

func TestWallNumbersOfTheTask(t *testing.T) {
	f, err := geotech.RankineLateralForce(1.0/3, 18000, 5, 0, 0, true)
	if err != nil || math.Abs(f.ForceKept-18000*25.0/6) > 1e-6 || f.ArmKept == nil || math.Abs(*f.ArmKept-5.0/3) > 1e-12 {
		t.Errorf("lateral force: %+v %v", f, err)
	}
	k, err := geotech.RankineCoefficients(math.Pi/6, 0)
	if err != nil || math.Abs(k.Ka*k.Kp-1) > 1e-12 {
		t.Errorf("rankine pair: %+v %v", k, err)
	}
	c, err := geotech.CoulombCoefficients(math.Pi/6, 0, 0, 0)
	if err != nil || math.Abs(c.Ka-1.0/3) > 1e-12 || math.Abs(c.Kp-3) > 1e-12 {
		t.Errorf("coulomb pair: %+v %v", c, err)
	}
	s, err := geotech.RetainingWallStability([]geotech.WallForce{{Vertical: 100000, ArmX: 1.5}, {Horizontal: 20000, ArmY: 2}}, 3, math.Pi/6, 0, 10000)
	if err != nil || s.Vertical != 100000 || s.Horizontal != 20000 || s.ResistingMoment != 150000 || s.OverturningMoment != 40000 ||
		math.Abs(s.Overturning-3.75) > 1e-12 {
		t.Errorf("stability: %+v %v", s, err)
	}
}
