package geotech_test

import (
	"errors"
	"math"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
	"github.com/ricemath/ricemath-geotech/go/internal/fixture"
)

const deg30 = 30 * math.Pi / 180

// checkGradient compares a gradient with the reference line; a NaN in the reference is not checked.
func checkGradient(t *testing.T, name string, x, got, want []float64) {
	t.Helper()
	scale := 0.0
	for _, w := range want {
		if isFin(w) {
			scale = math.Max(scale, math.Abs(w))
		}
	}
	for i, w := range want {
		if math.IsNaN(w) {
			continue
		}
		if !relOK(got[i], w, 1e-9) && math.Abs(got[i]-w) >= 1e-12*scale {
			t.Errorf("%s %v d%d: %v vs %v", name, x, i, got[i], w)
		}
	}
}

func isFin(x float64) bool { return !math.IsNaN(x) && !math.IsInf(x, 0) }

func zeros(n int) []float64 { return make([]float64, n) }

// bearingCase runs the plain call and the Propagate call of one reference line.
func bearingCase(t *testing.T, name string, x []float64, shape geotech.TerzaghiShape, local bool) (float64, geotech.Propagated) {
	t.Helper()
	s := geotech.DefaultSettings()
	var plain float64
	var p geotech.Propagated
	var perr, err error
	var b geotech.Bearing
	switch name {
	case "terzaghi":
		b, perr = geotech.TerzaghiBearingCapacity(x[0], x[1], x[2], x[3], x[4], shape, local)
		p, err = geotech.TerzaghiBearingCapacityPropagate(s, x[:5], zeros(5), nil, shape, local)
	case "meyerhof":
		b, perr = geotech.MeyerhofBearingCapacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
		p, err = geotech.MeyerhofBearingCapacityPropagate(x[:8], zeros(8), nil)
	case "hansen":
		b, perr = geotech.HansenBearingCapacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], x[11])
		p, err = geotech.HansenBearingCapacityPropagate(x[:12], zeros(12), nil)
	default:
		b, perr = geotech.GeneralBearingCapacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9])
		p, err = geotech.GeneralBearingCapacityPropagate(x[:10], zeros(10), nil)
	}
	if perr != nil || err != nil {
		t.Fatalf("%s %v: %v %v", name, x, perr, err)
	}
	plain = b.QUlt
	if b.QUlt != b.TermC+b.TermQ+b.TermG {
		t.Errorf("%s %v: q_ult is not the sum of the terms", name, x)
	}
	return plain, p
}

func TestBearingReplay(t *testing.T) {
	rows, err := fixture.Read("../tests/data", "bearing")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, r := range rows {
		grad, err := fixture.Floats(r.Fields[3])
		if err != nil {
			t.Fatal(err)
		}
		x, n := r.Inputs, r.Name
		var got float64
		var p geotech.Propagated
		switch n {
		case "terzaghi_strip", "terzaghi_square_local", "terzaghi_circle":
			shape, local := geotech.TerzaghiContinuous, false
			switch n {
			case "terzaghi_square_local":
				shape, local = geotech.TerzaghiSquare, true
			case "terzaghi_circle":
				shape = geotech.TerzaghiCircular
			}
			got, p = bearingCase(t, "terzaghi", x, shape, local)
		case "meyerhof", "hansen", "general":
			got, p = bearingCase(t, n, x, 0, false)
		case "groundwater_surcharge", "groundwater_weight":
			c, err := geotech.GroundwaterBearingCorrection(x[0], x[1], x[2], x[3], x[4])
			if err != nil {
				t.Fatalf("%s %v: %v", n, x, err)
			}
			gp, err := geotech.GroundwaterBearingCorrectionPropagate(geotech.DefaultSettings(), x[:5], zeros(5), nil)
			if err != nil {
				t.Fatal(err)
			}
			got, p = c.Surcharge, gp.Surcharge
			if n == "groundwater_weight" {
				got, p = c.Weight, gp.Weight
			}
		case "gross_factor_of_safety":
			if got, err = geotech.GrossFactorOfSafety(x[0], x[1]); err != nil {
				t.Fatal(err)
			}
			p, err = geotech.GrossFactorOfSafetyPropagate(x[:2], zeros(2), nil)
		case "net_factor_of_safety":
			if got, err = geotech.NetFactorOfSafety(x[0], x[1], x[2]); err != nil {
				t.Fatal(err)
			}
			p, err = geotech.NetFactorOfSafetyPropagate(x[:3], zeros(3), nil)
		case "effective_footing_b", "effective_footing_l":
			f, err := geotech.EffectiveFootingOf(x[0], x[1], x[2], x[3])
			if err != nil {
				t.Fatal(err)
			}
			fp, err := geotech.EffectiveFootingPropagate(x[:4], zeros(4), nil)
			if err != nil {
				t.Fatal(err)
			}
			got, p = f.B, fp.B
			if n == "effective_footing_l" {
				got, p = f.L, fp.L
			}
		default:
			t.Fatalf("unknown case %s", n)
		}
		if err != nil {
			t.Fatalf("%s %v: %v", n, x, err)
		}
		if !relOK(got, r.Value, 1e-12) {
			t.Errorf("%s %v: got %v want %v", n, x, got, r.Value)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(got) || p.Output.StdDev != 0 {
			t.Errorf("%s %v: the Propagate value %v is not the plain value %v", n, x, p.Output.Value, got)
		}
		checkGradient(t, n, x, p.Gradient, grad)
		count++
	}
	if count != 37 {
		t.Fatalf("replayed %d lines, want 37", count)
	}
}

func isRange(err error, arg string) bool {
	var ge *geotech.Error
	return errors.Is(err, geotech.ErrOutOfRange) && errors.As(err, &ge) && ge.Argument == arg
}

func TestBearingInvalidInput(t *testing.T) {
	s := geotech.DefaultSettings()
	_, err := geotech.TerzaghiBearingCapacity(0, 1, 1, 0, 0.5, geotech.TerzaghiContinuous, false)
	if !isRange(err, "b") {
		t.Errorf("terzaghi: %v", err)
	}
	_, err = geotech.TerzaghiBearingCapacityWith(s, 0, 1, 1, 1, 1.6, geotech.TerzaghiContinuous, false)
	if !isRange(err, "phi") {
		t.Errorf("terzaghi_with: %v", err)
	}
	_, err = geotech.TerzaghiBearingCapacityTable(s, geotech.UfcTable52Default(), -1, 1, 1, 1, 0.5, geotech.TerzaghiSquare, true)
	if !isRange(err, "c") {
		t.Errorf("terzaghi_table: %v", err)
	}
	_, err = geotech.MeyerhofBearingCapacity(0, 1, 1, 3, 2, 0, 0.5, 0)
	if !isRange(err, "l") {
		t.Errorf("meyerhof l: %v", err)
	}
	_, err = geotech.MeyerhofBearingCapacity(0, 1, 1, 1, 2, 0, 0.3, 0.4)
	if !isRange(err, "theta") {
		t.Errorf("meyerhof theta: %v", err)
	}
	_, err = geotech.HansenBearingCapacity(0, 1, 1, 1, 2, 0, 0.5, 1, 10, 0, 0, 0)
	if !isRange(err, "h") {
		t.Errorf("hansen: %v", err)
	}
	_, err = geotech.GeneralBearingCapacity(math.NaN(), 1, 1, 1, 1, 1, 1, 1, 1, 1)
	if !isRange(err, "c") {
		t.Errorf("general: %v", err)
	}
	_, err = geotech.GroundwaterBearingCorrection(18e3, 5e3, 2, 1.5, 2)
	if !isRange(err, "gamma_sat") {
		t.Errorf("groundwater: %v", err)
	}
	_, err = geotech.EffectiveFootingOf(2, 3, 1, 0)
	if !isRange(err, "e_b") {
		t.Errorf("effective_footing: %v", err)
	}
	_, err = geotech.GrossFactorOfSafety(1, 0)
	if !isRange(err, "q_applied") {
		t.Errorf("gross: %v", err)
	}
	_, err = geotech.NetFactorOfSafety(600, 40, 50)
	if !isRange(err, "q_applied") {
		t.Errorf("net: %v", err)
	}
	// The Propagate and U forms refuse the same inputs, a bad standard deviation and a bad correlation.
	_, err = geotech.MeyerhofBearingCapacityU(geotech.Exact(0), geotech.Exact(1), geotech.Exact(1), geotech.Exact(-1),
		geotech.Exact(2), geotech.Exact(0), geotech.Exact(0.5), geotech.Exact(0))
	if !isRange(err, "b") {
		t.Errorf("meyerhof_u: %v", err)
	}
	_, err = geotech.MeyerhofBearingCapacityPropagate([]float64{1, 1, 1, 1, 2, 0, 0.3, 0}, []float64{-1, 0, 0, 0, 0, 0, 0, 0}, nil)
	var ue *geotech.UncertainError
	if !errors.Is(err, geotech.ErrBadStdDev) || !errors.As(err, &ue) || ue.Input != "c" {
		t.Errorf("bad std dev: %v", err)
	}
	_, err = geotech.GrossFactorOfSafetyPropagate([]float64{2, 1}, []float64{0.1, 0.1}, [][]float64{{1, 2}, {2, 1}})
	if !errors.Is(err, geotech.ErrBadCorrelation) {
		t.Errorf("bad correlation: %v", err)
	}
}

func TestBearingNumbersAndForms(t *testing.T) {
	r, err := geotech.TerzaghiBearingCapacity(0, 0, 1, 1, deg30, geotech.TerzaghiContinuous, false)
	if err != nil || !relOK(r.Nq, 22.4557416185, 1e-10) || !relOK(r.Nc, 37.1624345974, 1e-10) || !relOK(r.Ng, 20, 1e-12) {
		t.Fatalf("terzaghi 30 degrees: %v %v", r, err)
	}
	h, err := geotech.HansenBearingCapacity(0, 18e3, 18e3, 2, math.Inf(1), 0, deg30, 1, 0, 0, 0, 0)
	if err != nil || !relOK(h.QUlt, 602.47685006e3, 1e-10) {
		t.Fatalf("hansen strip: %v %v", h, err)
	}
	// Local shear uses the setting; a standard deviation of the setting enters the U form.
	local := func(s geotech.Settings) float64 {
		b, err := geotech.TerzaghiBearingCapacityWith(s, 10e3, 20e3, 18e3, 2, deg30, geotech.TerzaghiSquare, true)
		if err != nil {
			t.Fatal(err)
		}
		return b.QUlt
	}
	s := geotech.DefaultSettings()
	if err := s.Set("local_shear_fraction", geotech.Exact(0.5)); err != nil {
		t.Fatal(err)
	}
	if local(s) == local(geotech.DefaultSettings()) {
		t.Error("the setting local_shear_fraction has no effect")
	}
	sd := geotech.DefaultSettings()
	if err := sd.Set("local_shear_fraction_sd", geotech.Exact(0.05)); err != nil {
		t.Fatal(err)
	}
	m := geotech.Exact
	u, err := geotech.TerzaghiBearingCapacityU(sd, m(10e3), m(20e3), m(18e3), m(2), m(deg30), geotech.TerzaghiSquare, true)
	if err != nil || !(u.StdDev > 0) {
		t.Errorf("local shear sd: %v %v", u, err)
	}
	u, err = geotech.TerzaghiBearingCapacityU(sd, m(10e3), m(20e3), m(18e3), m(2), m(deg30), geotech.TerzaghiSquare, false)
	if err != nil || u.StdDev != 0 {
		t.Errorf("no local shear: %v %v", u, err)
	}
	w, err := geotech.TerzaghiBearingCapacityU(geotech.DefaultSettings(), m(0), m(1), m(1), m(1), m(55*math.Pi/180),
		geotech.TerzaghiContinuous, false)
	if err != nil || w.Warning == nil || w.Warning.Kind != geotech.OutsideCalibration {
		t.Errorf("outside calibration: %v %v", w, err)
	}
	// A table of the caller is used; the node at 30 degrees is the 21st.
	alt := geotech.UfcTable52Default()
	alt.NgTerzaghi[20] = geotech.Exact(40)
	a, err := geotech.TerzaghiBearingCapacityTable(geotech.DefaultSettings(), alt, 0, 0, 1, 1, deg30, geotech.TerzaghiContinuous, false)
	if err != nil || !relOK(a.Ng, 40, 1e-12) {
		t.Errorf("table: %v %v", a, err)
	}
	if _, ok := geotech.UfcTable52ByKey("ufc_table_5_2"); !ok {
		t.Error("table by key")
	}
	// Near limit: c minus 2 standard deviations is below 0.
	one, sd8 := geotech.Exact(1), geotech.Measured{}
	sd8, _ = geotech.NewMeasured(1, 0.8)
	g, err := geotech.GeneralBearingCapacityU(sd8, one, one, one, one, one, one, one, one, one)
	if err != nil || g.Warning == nil || g.Warning.Kind != geotech.NearLimit || g.Warning.Input != "c" {
		t.Errorf("near limit: %v %v", g, err)
	}
	// Groundwater: the setting of the water and the U form.
	gs := geotech.DefaultSettings()
	if err := gs.Set("unit_weight_water", geotech.Exact(10e3)); err != nil {
		t.Fatal(err)
	}
	c, err := geotech.GroundwaterBearingCorrectionWith(gs, 18e3, 20e3, 2, 1.5, 1)
	if err != nil || c.Weight != 10e3 {
		t.Errorf("groundwater with: %v %v", c, err)
	}
	gu, err := geotech.GroundwaterBearingCorrectionU(gs, m(18e3), m(20e3), m(2), m(1.5), m(1))
	if err != nil || gu.Weight.Value != 10e3 || gu.Surcharge.Value != c.Surcharge {
		t.Errorf("groundwater u: %v %v", gu, err)
	}
	// Effective footing and factors of safety.
	e, _ := geotech.NewMeasured(0.2, 0.05)
	b, _ := geotech.NewMeasured(2, 0.1)
	fu, err := geotech.EffectiveFootingU(b, m(3), e, m(0))
	if err != nil || !relOK(fu.B.StdDev, math.Sqrt(0.01+4*0.0025), 1e-14) || fu.L.StdDev != 0 {
		t.Errorf("effective footing u: %v %v", fu, err)
	}
	if v, err := geotech.GrossFactorOfSafetyU(m(600), m(200)); err != nil || v.Value != 3 {
		t.Errorf("gross u: %v %v", v, err)
	}
	if v, err := geotech.NetFactorOfSafetyU(m(600), m(200), m(36)); err != nil || !relOK(v.Value, 564.0/164.0, 1e-14) {
		t.Errorf("net u: %v %v", v, err)
	}
}
