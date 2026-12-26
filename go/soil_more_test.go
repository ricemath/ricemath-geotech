package geotech_test

import (
	"errors"
	"math"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
)

func TestSoilStructs(t *testing.T) {
	w, err := geotech.UnitWeightsOf(2.7, 0.6, 0.5)
	if err != nil || math.Abs(w.Buoyant-10419.565625) > 1e-6 {
		t.Fatalf("unit weights %v %v", w, err)
	}
	d, err := geotech.RelativeDensity(0.6, 0.9, 0.4)
	if err != nil || math.Abs(d.Value-0.6) > 1e-12 || d.OutsideLimits {
		t.Fatalf("dr %v %v", d, err)
	}
	if d, _ := geotech.RelativeDensity(1.0, 0.9, 0.4); !d.OutsideLimits {
		t.Fatal("flag")
	}
	p, err := geotech.LayeredVerticalStress([]float64{2, 3}, []float64{18000, 20000}, 2, 4)
	if err != nil || p.Total != 76000 || math.Abs(p.Pore-19613.3) > 1e-9 {
		t.Fatalf("stress %v %v", p, err)
	}
	s, err := geotech.DarcySeepage(1e-5, 0.5, 2, 0.5)
	if err != nil || s.Velocity != 5e-6 || s.SeepageVelocity != 1e-5 {
		t.Fatalf("seepage %v %v", s, err)
	}
	q, err := geotech.EquivalentPermeability([]float64{1, 1}, []float64{1e-4, 1e-6})
	if err != nil || math.Abs(q.Along-5.05e-5) > 1e-12 || math.Abs(q.Across-2.0/1010000) > 1e-15 {
		t.Fatalf("perm %v %v", q, err)
	}
}

func TestSoilStructsInvalid(t *testing.T) {
	check := func(name string, err error) {
		var ge *geotech.Error
		if !errors.Is(err, geotech.ErrOutOfRange) || !errors.As(err, &ge) || ge.Argument == "" {
			t.Errorf("%s: bad error %v", name, err)
		}
	}
	_, err := geotech.UnitWeightsOf(0, 0.6, 0.5)
	check("unit_weights", err)
	_, err = geotech.RelativeDensity(0.6, 0.4, 0.9)
	check("relative_density", err)
	_, err = geotech.LayeredVerticalStress(nil, nil, 1, 1)
	check("layered", err)
	_, err = geotech.LayeredVerticalStress([]float64{1}, []float64{1}, 1, 5)
	check("layered z", err)
	_, err = geotech.DarcySeepage(0, 1, 1, 0.5)
	check("seepage", err)
	_, err = geotech.EquivalentPermeability([]float64{1}, []float64{0})
	check("perm", err)
}
