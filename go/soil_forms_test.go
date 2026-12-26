package geotech_test

import (
	"errors"
	"math"
	"strconv"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
	"github.com/ricemath/ricemath-geotech/go/internal/fixture"
)

type propFn func(s geotech.Settings, v, sd []float64) (geotech.Propagated, error)

// plainOf wraps a form without settings.
func plainOf(f func(v, sd []float64, c [][]float64) (geotech.Propagated, error)) propFn {
	return func(_ geotech.Settings, v, sd []float64) (geotech.Propagated, error) { return f(v, sd, nil) }
}

func withOf(f func(s geotech.Settings, v, sd []float64, c [][]float64) (geotech.Propagated, error)) propFn {
	return func(s geotech.Settings, v, sd []float64) (geotech.Propagated, error) { return f(s, v, sd, nil) }
}

// forms maps the name of the plain function (the C name) to its Propagate form.
var forms = map[string]propFn{
	"void_ratio_from_porosity":      plainOf(geotech.VoidRatioFromPorosityPropagate),
	"porosity_from_void_ratio":      plainOf(geotech.PorosityFromVoidRatioPropagate),
	"void_ratio_from_volumes":       plainOf(geotech.VoidRatioFromVolumesPropagate),
	"porosity_from_volumes":         plainOf(geotech.PorosityFromVolumesPropagate),
	"degree_of_saturation":          plainOf(geotech.DegreeOfSaturationPropagate),
	"water_content":                 plainOf(geotech.WaterContentPropagate),
	"saturation_from_water_content": plainOf(geotech.SaturationFromWaterContentPropagate),
	"unit_weight_dry":               withOf(geotech.UnitWeightDryPropagate),
	"unit_weight_moist":             withOf(geotech.UnitWeightMoistPropagate),
	"unit_weight_saturated":         withOf(geotech.UnitWeightSaturatedPropagate),
	"unit_weight_buoyant":           withOf(geotech.UnitWeightBuoyantPropagate),
	"relative_density_value":        plainOf(geotech.RelativeDensityPropagate),
	"effective_vertical_stress":     plainOf(geotech.EffectiveVerticalStressPropagate),
	"darcy_velocity":                plainOf(geotech.DarcyVelocityPropagate),
	"darcy_flow":                    plainOf(geotech.DarcyFlowPropagate),
	"seepage_velocity":              plainOf(geotech.SeepageVelocityPropagate),
	"critical_hydraulic_gradient":   plainOf(geotech.CriticalHydraulicGradientPropagate),
	"exit_gradient_safety":          plainOf(geotech.ExitGradientSafetyPropagate),
	"mohr_coulomb_shear_strength":   plainOf(geotech.MohrCoulombShearStrengthPropagate),
	"mohr_coulomb_safety":           plainOf(geotech.MohrCoulombSafetyPropagate),
}

func relOK(got, want, tol float64) bool {
	return math.Abs(got-want) <= tol*math.Max(math.Abs(want), 1e-300) || (got == 0 && want == 0)
}

func TestSoilFormsEqualTheOracle(t *testing.T) {
	rows, err := fixture.Read("../tests/data", "soil")
	if err != nil {
		t.Fatal(err)
	}
	counts := map[string]int{}
	for _, r := range rows {
		f, ok := forms[r.Name]
		if !ok {
			continue
		}
		grad, err := fixture.Floats(r.Fields[3])
		if err != nil {
			t.Fatal(err)
		}
		zero := make([]float64, len(r.Inputs))
		p, err := f(geotech.DefaultSettings(), r.Inputs, zero)
		if err != nil {
			t.Fatalf("%s %v: %v", r.Name, r.Inputs, err)
		}
		plain, err, _ := geotech.Call(r.Name, r.Inputs...)
		if err != nil || math.Float64bits(p.Output.Value) != math.Float64bits(plain) || p.Output.StdDev != 0 {
			t.Errorf("%s %v: value %v is not the plain value %v", r.Name, r.Inputs, p.Output.Value, plain)
		}
		for i := range grad {
			if !relOK(p.Gradient[i], grad[i], 1e-9) {
				t.Errorf("%s %v d%d: %v vs %v", r.Name, r.Inputs, i, p.Gradient[i], grad[i])
			}
		}
		if r.Fields[4] != "-" {
			want, err := strconv.ParseFloat(r.Fields[4], 64)
			if err != nil {
				t.Fatal(err)
			}
			s := geotech.DefaultSettings()
			if err := s.Set("unit_weight_water_sd", geotech.Exact(1)); err != nil {
				t.Fatal(err)
			}
			q, err := f(s, r.Inputs, zero)
			if err != nil || !relOK(q.Output.StdDev, want, 1e-9) {
				t.Errorf("%s %v d_water: %v vs %v (%v)", r.Name, r.Inputs, q.Output.StdDev, want, err)
			}
		}
		counts[r.Name]++
	}
	for name := range forms {
		if counts[name] < 2 {
			t.Errorf("%s: %d reference lines", name, counts[name])
		}
	}
}

func TestSoilFormsInvalidInput(t *testing.T) {
	for name, f := range forms {
		args := badInputs[name]
		zero := make([]float64, len(args))
		_, err := f(geotech.DefaultSettings(), args, zero)
		var ge *geotech.Error
		if !errors.Is(err, geotech.ErrOutOfRange) || !errors.As(err, &ge) || ge.Argument == "" {
			t.Errorf("%s: bad error %v", name, err)
		}
		_, plainErr, _ := geotech.Call(name, args...)
		var pe *geotech.Error
		if errors.As(plainErr, &pe) && ge != nil && pe.Argument != ge.Argument {
			t.Errorf("%s: argument %q, plain says %q", name, ge.Argument, pe.Argument)
		}
	}
}

func TestPropagateRules(t *testing.T) {
	// A bad standard deviation names the input.
	_, err := geotech.DarcyVelocityPropagate([]float64{1e-5, 0.5}, []float64{-1, 0}, nil)
	var ue *geotech.UncertainError
	if !errors.Is(err, geotech.ErrBadStdDev) || !errors.As(err, &ue) || ue.Input != "permeability" {
		t.Fatalf("bad std dev: %v", err)
	}
	if _, err := geotech.NewMeasured(1, math.NaN()); !errors.Is(err, geotech.ErrBadStdDev) {
		t.Fatalf("NewMeasured: %v", err)
	}
	// Correlated inputs: v = k i with correlation 1 and equal relative errors gives 2 times the relative error.
	corr := [][]float64{{1, 1}, {1, 1}}
	p, err := geotech.DarcyVelocityPropagate([]float64{2, 3}, []float64{0.2, 0.3}, corr)
	if err != nil || math.Abs(p.Output.StdDev-1.2) > 1e-12 {
		t.Fatalf("correlated: %v %v", p, err)
	}
	q, _ := geotech.DarcyVelocityPropagate([]float64{2, 3}, []float64{0.2, 0.3}, nil)
	if math.Abs(q.Output.StdDev-math.Hypot(0.6, 0.6)) > 1e-12 {
		t.Fatalf("independent: %v", q)
	}
	for _, bad := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 2}, {2, 1}}, {{1, 0}}} {
		if _, err := geotech.DarcyVelocityPropagate([]float64{2, 3}, []float64{0.2, 0.3}, bad); !errors.Is(err, geotech.ErrBadCorrelation) {
			t.Errorf("matrix %v: %v", bad, err)
		}
	}
	// A wrong number of values is refused; the note near_limit names the input.
	if _, err := geotech.DarcyVelocityPropagate([]float64{2}, []float64{0.2}, nil); !errors.Is(err, geotech.ErrOutOfRange) {
		t.Errorf("length: %v", err)
	}
	u, err := geotech.PorosityFromVoidRatioU(geotech.Exact(0.1))
	if err != nil || u.Warning != nil {
		t.Fatalf("no warning expected: %v %v", u, err)
	}
	m, _ := geotech.NewMeasured(0.5, 0.3)
	n, err := geotech.SeepageVelocityU(geotech.Exact(1e-5), geotech.Exact(1), m)
	if err != nil || n.Warning == nil || n.Warning.Kind != geotech.NearLimit || n.Warning.Input != "porosity" ||
		n.Warning.String() != "near_limit: porosity" {
		t.Fatalf("warning: %v %v", n, err)
	}
	// The water setting adds its own part.
	s := geotech.DefaultSettings()
	if err := s.Set("unit_weight_water_sd", geotech.Exact(100)); err != nil {
		t.Fatal(err)
	}
	w, err := geotech.UnitWeightDryU(s, geotech.Exact(2.7), geotech.Exact(0.6))
	if err != nil || math.Abs(w.StdDev-100*2.7/1.6) > 1e-9 {
		t.Fatalf("water part: %v %v", w, err)
	}
}

func TestStructForms(t *testing.T) {
	g, e, sat := geotech.Exact(2.7), geotech.Exact(0.6), geotech.Exact(0.5)
	r, err := geotech.UnitWeightsU(geotech.DefaultSettings(), g, e, sat)
	w, _ := geotech.UnitWeightsOf(2.7, 0.6, 0.5)
	if err != nil || r.Dry.Value != w.Dry || r.Moist.Value != w.Moist || r.Saturated.Value != w.Saturated ||
		r.Buoyant.Value != w.Buoyant {
		t.Fatalf("unit weights %v %v", r, err)
	}
	if _, err := geotech.UnitWeightsU(geotech.DefaultSettings(), g, e, geotech.Exact(2)); !errors.Is(err, geotech.ErrOutOfRange) {
		t.Fatalf("saturation: %v", err)
	}
	s, err := geotech.DarcySeepageU(geotech.Exact(1e-5), geotech.Exact(0.5), geotech.Exact(2), geotech.Exact(0.5))
	if err != nil || s.Velocity.Value != 5e-6 || s.SeepageVelocity.Value != 1e-5 {
		t.Fatalf("seepage %v %v", s, err)
	}
	if _, err := geotech.DarcySeepageU(geotech.Exact(1e-5), geotech.Exact(0.5), geotech.Exact(0), geotech.Exact(0.5)); err == nil {
		t.Fatal("area 0 must fail")
	}
	d, lo, hi := geotech.LinearFromLog10(geotech.Exact(2))
	if math.Abs(d-100) > 1e-9 || lo != d || hi != d {
		t.Fatalf("linear: %v %v %v", d, lo, hi)
	}
	m, err := geotech.Log10FromLinear(100, 0)
	if err != nil || math.Abs(m.Value()-2) > 1e-12 {
		t.Fatalf("log10: %v %v", m, err)
	}
	if _, err := geotech.Log10FromLinear(0, 0); !errors.Is(err, geotech.ErrOutOfRange) {
		t.Fatalf("log10 of 0: %v", err)
	}
}
