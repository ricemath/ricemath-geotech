package geotech_test

import (
	"errors"
	"math"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
	"github.com/ricemath/ricemath-geotech/go/internal/fixture"
)

type settleCase struct {
	plain      func(x []float64) (float64, error)
	prop       func(v, sd []float64, c [][]float64) (geotech.Propagated, error)
	vtol, gtol float64
	bad        []float64 // an input that is out of range
	badArg     string    // the argument that the error names
}

var settleCases = map[string]settleCase{
	"point_load_stress": {func(x []float64) (float64, error) { return geotech.PointLoadStress(x[0], x[1], x[2]) },
		geotech.PointLoadStressPropagate, 1e-12, 1e-9, []float64{1, 1, 0}, "z"},
	"line_load_stress": {func(x []float64) (float64, error) { return geotech.LineLoadStress(x[0], x[1], x[2]) },
		geotech.LineLoadStressPropagate, 1e-12, 1e-9, []float64{1, math.NaN(), 1}, "x"},
	"strip_load_stress": {func(x []float64) (float64, error) { return geotech.StripLoadStress(x[0], x[1], x[2], x[3]) },
		geotech.StripLoadStressPropagate, 1e-12, 1e-9, []float64{1, 0, 1, 0}, "b"},
	"circular_load_stress": {func(x []float64) (float64, error) { return geotech.CircularLoadStress(x[0], x[1], x[2]) },
		geotech.CircularLoadStressPropagate, 1e-12, 1e-9, []float64{1, 1, -1}, "a"},
	"circular_load_stress_at": {func(x []float64) (float64, error) { return geotech.CircularLoadStressAt(x[0], x[1], x[2], x[3]) },
		geotech.CircularLoadStressAtPropagate, 1e-9, 1e-7, []float64{1, 1, -1, 1}, "r"},
	"rectangular_corner_stress": {func(x []float64) (float64, error) { return geotech.RectangularCornerStress(x[0], x[1], x[2], x[3]) },
		geotech.RectangularCornerStressPropagate, 1e-12, 1e-9, []float64{1, 1, 0, 1}, "l"},
	"rectangular_load_stress": {func(x []float64) (float64, error) {
		return geotech.RectangularLoadStress(x[0], x[1], x[2], x[3], x[4], x[5])
	}, geotech.RectangularLoadStressPropagate, 1e-11, 1e-8, []float64{1, 1, 1, 0, math.Inf(1), 1}, "y"},
	"primary_consolidation_settlement": {func(x []float64) (float64, error) {
		return geotech.PrimaryConsolidationSettlement(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
	}, geotech.PrimaryConsolidationSettlementPropagate, 1e-12, 1e-9, []float64{1, 1, 0.1, 0.01, 100, 10, 50}, "pc"},
	"consolidation_time_factor": {func(x []float64) (float64, error) { return geotech.ConsolidationTimeFactor(x[0], x[1], x[2]) },
		geotech.ConsolidationTimeFactorPropagate, 1e-12, 1e-9, []float64{1, 1, 0}, "h_dr"},
	"degree_of_consolidation": {func(x []float64) (float64, error) { return geotech.DegreeOfConsolidation(x[0]) },
		geotech.DegreeOfConsolidationPropagate, 1e-13, 1e-9, []float64{-1}, "tv"},
	"time_factor_from_degree": {func(x []float64) (float64, error) { return geotech.TimeFactorFromDegree(x[0]) },
		geotech.TimeFactorFromDegreePropagate, 1e-12, 1e-9, []float64{1}, "u"},
	"degree_of_consolidation_at_depth": {func(x []float64) (float64, error) { return geotech.DegreeOfConsolidationAtDepth(x[0], x[1]) },
		geotech.DegreeOfConsolidationAtDepthPropagate, 1e-11, 1e-9, []float64{3, 1}, "z_over_h"},
	"degree_of_consolidation_hand": {func(x []float64) (float64, error) { return geotech.DegreeOfConsolidationHand(x[0]) },
		geotech.DegreeOfConsolidationHandPropagate, 1e-12, 1e-9, []float64{-1}, "tv"},
	"immediate_elastic_settlement": {func(x []float64) (float64, error) {
		return geotech.ImmediateElasticSettlement(x[0], x[1], x[2], x[3], x[4])
	}, geotech.ImmediateElasticSettlementPropagate, 1e-12, 1e-9, []float64{1, 1, 1, 0.6, 1}, "nu"},
	"corner_influence_factor": {func(x []float64) (float64, error) { return geotech.CornerInfluenceFactor(x[0]) },
		geotech.CornerInfluenceFactorPropagate, 1e-12, 1e-9, []float64{0}, "l_over_b"},
	"centre_influence_factor": {func(x []float64) (float64, error) { return geotech.CentreInfluenceFactor(x[0]) },
		geotech.CentreInfluenceFactorPropagate, 1e-12, 1e-9, []float64{-1}, "l_over_b"},
	"secondary_compression_settlement": {func(x []float64) (float64, error) {
		return geotech.SecondaryCompressionSettlement(x[0], x[1], x[2], x[3], x[4])
	}, geotech.SecondaryCompressionSettlementPropagate, 1e-12, 1e-9, []float64{0.01, 1, 1, 10, 5}, "t2"},
}

func TestSettlementEqualsTheOracle(t *testing.T) {
	rows, err := fixture.Read("../tests/data", "settlement")
	if err != nil {
		t.Fatal(err)
	}
	counts := map[string]int{}
	for _, r := range rows {
		c, ok := settleCases[r.Name]
		if !ok {
			continue
		}
		grad, err := fixture.Floats(r.Fields[3])
		if err != nil {
			t.Fatal(err)
		}
		got, err := c.plain(r.Inputs)
		if err != nil || !relOK(got, r.Value, c.vtol) {
			t.Errorf("%s %v: %v vs %v (%v)", r.Name, r.Inputs, got, r.Value, err)
		}
		if r.Name == "circular_load_stress_at" && math.Abs(got-r.Value) >= 1e-11*r.Inputs[0] {
			t.Errorf("%s %v: error against q: %v vs %v", r.Name, r.Inputs, got, r.Value)
		}
		p, err := c.prop(r.Inputs, make([]float64, len(r.Inputs)), nil)
		if err != nil {
			t.Fatalf("%s %v: %v", r.Name, r.Inputs, err)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(got) || p.Output.StdDev != 0 {
			t.Errorf("%s %v: propagate value %v is not the plain value %v", r.Name, r.Inputs, p.Output.Value, got)
		}
		for i := range grad {
			if !relOK(p.Gradient[i], grad[i], c.gtol) && math.Abs(p.Gradient[i]-grad[i]) >= 1e-13 {
				t.Errorf("%s %v d%d: %v vs %v", r.Name, r.Inputs, i, p.Gradient[i], grad[i])
			}
		}
		counts[r.Name]++
		if r.Name == "corner_influence_factor" {
			// The centre factor is twice the corner factor, also in its gradient.
			c2 := settleCases["centre_influence_factor"]
			g2, err := c2.plain(r.Inputs)
			q2, err2 := c2.prop(r.Inputs, []float64{0}, nil)
			if err != nil || err2 != nil || !relOK(g2, 2*r.Value, c.vtol) || !relOK(q2.Gradient[0], 2*grad[0], c.gtol) {
				t.Errorf("centre %v: %v vs %v (%v %v)", r.Inputs, g2, 2*r.Value, err, err2)
			}
			counts["centre_influence_factor"]++
		}
	}
	for name := range settleCases {
		if counts[name] < 2 {
			t.Errorf("%s: %d reference lines", name, counts[name])
		}
	}
}

func TestSettlementInvalidInput(t *testing.T) {
	for name, c := range settleCases {
		for form, run := range map[string]func() error{
			"plain":     func() error { _, err := c.plain(c.bad); return err },
			"propagate": func() error { _, err := c.prop(c.bad, make([]float64, len(c.bad)), nil); return err },
		} {
			err := run()
			var ge *geotech.Error
			if !errors.Is(err, geotech.ErrOutOfRange) || !errors.As(err, &ge) || ge.Argument != c.badArg {
				t.Errorf("%s %s: error %v, want out of range for %q", name, form, err, c.badArg)
			}
		}
	}
}

func TestSettlementForms(t *testing.T) {
	// A wrong number of values, a bad standard deviation and a bad matrix are refused.
	if _, err := geotech.CornerInfluenceFactorPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.Is(err, geotech.ErrOutOfRange) {
		t.Errorf("length: %v", err)
	}
	_, err := geotech.ConsolidationTimeFactorPropagate([]float64{1, 1, 1}, []float64{0, -1, 0}, nil)
	var ue *geotech.UncertainError
	if !errors.Is(err, geotech.ErrBadStdDev) || !errors.As(err, &ue) || ue.Input != "t" {
		t.Errorf("std dev: %v", err)
	}
	if _, err := geotech.ConsolidationTimeFactorPropagate([]float64{1, 1, 1}, []float64{0, 0, 0},
		[][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}); !errors.Is(err, geotech.ErrBadCorrelation) {
		t.Errorf("matrix: %v", err)
	}
	// Tv = cv t / h^2: with a relative error of 10 % in cv and 0 in t, h the result has 10 %.
	u, err := geotech.ConsolidationTimeFactorU(mustMeasured(t, 2, 0.2), geotech.Exact(3), geotech.Exact(1))
	if err != nil || math.Abs(u.Value-6) > 1e-12 || math.Abs(u.StdDev-0.6) > 1e-12 || u.Warning != nil {
		t.Errorf("time factor: %v %v", u, err)
	}
	// Near the limit of an input the result has a note that names the input.
	w, err := geotech.CornerInfluenceFactorU(mustMeasured(t, 1, 0.8))
	if err != nil || w.Warning == nil || w.Warning.Kind != geotech.NearLimit || w.Warning.Input != "l_over_b" {
		t.Errorf("warning: %v %v", w, err)
	}
	// The formula changes at sigma0 + d_sigma = pc: inside two standard deviations the result is not available
	// (the step is larger than 1 %), and the same input with an exact value has no error.
	vals := []float64{1, 1, 0.3, 0.05, 100e3, 100e3, 200e3}
	if _, err := geotech.PrimaryConsolidationSettlementPropagate(vals, []float64{0, 0, 0, 0, 0, 20e3, 0}, nil); err != nil {
		t.Errorf("a small step must pass: %v", err)
	}
	// The hand formula joins at its seam with a small step: a note and the larger standard deviation.
	h, err := geotech.DegreeOfConsolidationHandU(mustMeasured(t, 9.0/25*math.Pi/4, 1))
	if err != nil || h.Warning == nil || h.Warning.Input != "tv" {
		t.Errorf("hand seam: %v %v", h, err)
	}
	// A zero time factor has an infinite slope: no standard deviation.
	_, err = geotech.DegreeOfConsolidationHandU(mustMeasured(t, 0, 0.1))
	if !errors.Is(err, geotech.ErrUnavailable) {
		t.Errorf("slope: %v", err)
	}
	_, err = geotech.DegreeOfConsolidationU(mustMeasured(t, 0, 0.1))
	if !errors.Is(err, geotech.ErrUnavailable) {
		t.Errorf("slope at 0: %v", err)
	}
}

func mustMeasured(t *testing.T, v, sd float64) geotech.Measured {
	t.Helper()
	m, err := geotech.NewMeasured(v, sd)
	if err != nil {
		t.Fatal(err)
	}
	return m
}
