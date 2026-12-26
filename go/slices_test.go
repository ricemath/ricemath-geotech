package geotech_test

import (
	"errors"
	"math"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
	"github.com/ricemath/ricemath-geotech/go/internal/fixture"
)

func toSlices(v []float64) []geotech.Slice {
	var out []geotech.Slice
	for i := 0; i+5 < len(v); i += 6 {
		out = append(out, geotech.Slice{Weight: v[i], Width: v[i+1], Alpha: v[i+2], U: v[i+3], C: v[i+4], Phi: v[i+5]})
	}
	return out
}

func flatSlices(s []geotech.Slice) []float64 {
	var out []float64
	for _, x := range s {
		out = append(out, x.Weight, x.Width, x.Alpha, x.U, x.C, x.Phi)
	}
	return out
}

func TestSlicesReplay(t *testing.T) {
	rows, err := fixture.Read("../tests/data", "slices")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, r := range rows {
		var value float64
		var grad []float64
		switch r.Name {
		case "fellenius_slices", "bishop_simplified_slices":
			s := toSlices(r.Inputs)
			zero := make([]geotech.Slice, len(s))
			g := make([]geotech.Slice, len(s))
			var u geotech.Uncertain
			if r.Name == "fellenius_slices" {
				value, err = geotech.FelleniusSlices(s)
				if err != nil {
					t.Fatal(err)
				}
				u, err = geotech.FelleniusSlicesPropagate(s, zero, g)
			} else {
				o, err2 := geotech.BishopSimplifiedSlices(s, 100, 1e-13)
				if err2 != nil || !o.Converged {
					t.Fatalf("bishop: %v %v", o, err2)
				}
				value = o.Factor
				u, err = geotech.BishopSimplifiedSlicesPropagate(s, zero, 100, 1e-13, g)
			}
			if err != nil {
				t.Fatal(err)
			}
			if !closeTo(u.Value, value) {
				t.Errorf("%s: propagate value %v vs %v", r.Name, u.Value, value)
			}
			grad = flatSlices(g)
		case "circle_fellenius", "circle_bishop":
			x := r.Inputs
			s := make([]geotech.Slice, int(x[11]))
			if err := geotech.CircleSlices(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], s); err != nil {
				t.Fatal(err)
			}
			if r.Name == "circle_fellenius" {
				value, err = geotech.FelleniusSlices(s)
			} else {
				var o geotech.BishopOutcome
				o, err = geotech.BishopSimplifiedSlices(s, 100, 1e-13)
				value = o.Factor
			}
			if err != nil {
				t.Fatal(err)
			}
		default:
			t.Fatalf("unknown row %s", r.Name)
		}
		if !closeTo(value, r.Value) {
			t.Errorf("%s: got %v want %v", r.Name, value, r.Value)
		}
		if grad != nil {
			want, err := fixture.Floats(r.Fields[3])
			if err != nil {
				t.Fatal(err)
			}
			scale := 0.0
			for _, g := range want {
				scale = math.Max(scale, math.Abs(g))
			}
			for i := range want {
				if math.Abs(grad[i]-want[i]) > 1e-8*scale {
					t.Errorf("%s d%d: got %v want %v", r.Name, i, grad[i], want[i])
				}
			}
		}
		n++
	}
	if n != 8 {
		t.Errorf("replayed %d rows, want 8", n)
	}
}

func TestSlicesInvalidInput(t *testing.T) {
	ok := geotech.Slice{Weight: 100, Width: 1, Alpha: 0.4, Phi: 0.5}
	bad := ok
	bad.Width = 0
	_, err := geotech.FelleniusSlices([]geotech.Slice{bad})
	wantOutOfRange(t, "fellenius_slices", "width", err)
	_, err = geotech.FelleniusSlices(nil)
	wantOutOfRange(t, "fellenius_slices", "slices", err)
	_, err = geotech.BishopSimplifiedSlices([]geotech.Slice{ok}, 0, 1e-9)
	wantOutOfRange(t, "bishop_simplified_slices", "max_iterations", err)
	_, err = geotech.BishopSimplifiedSlices([]geotech.Slice{ok}, 10, 0)
	wantOutOfRange(t, "bishop_simplified_slices", "tolerance", err)
	out := make([]geotech.Slice, 4)
	err = geotech.CircleSlices(5, 0.6, 3, 9, 9.5, 7, -1, 18e3, 5e3, 0.5, 0, out)
	wantOutOfRange(t, "circle_slices", "x_left", err)
	err = geotech.CircleSlices(5, 0.6, 3, 9, 9.5, -1, 7, 18e3, 5e3, 0.5, 2, out)
	wantOutOfRange(t, "circle_slices", "ru", err)
	err = geotech.CircleSlices(5, 0.6, 3, 9, 9.5, -1, 7, 18e3, 5e3, 0.5, 0, nil)
	wantOutOfRange(t, "circle_slices", "out", err)
}

func TestSlicesOneSliceAndUncertain(t *testing.T) {
	s := []geotech.Slice{{Weight: 100, Width: 1, Alpha: 0.4, Phi: 0.5}}
	want := math.Tan(0.5) / math.Tan(0.4)
	f, err := geotech.FelleniusSlices(s)
	if err != nil || math.Abs(f-want) > 1e-14*want {
		t.Errorf("fellenius: %v %v", f, err)
	}
	o, err := geotech.BishopSimplifiedSlices(s, 100, 1e-14)
	if err != nil || !o.Converged || o.LowMa || math.Abs(o.Factor-want) > 1e-12*want {
		t.Errorf("bishop: %v %v", o, err)
	}
	sd := []geotech.Slice{{Weight: 5, Width: 0.01, Alpha: 0.02, Phi: 0.03}}
	u, err := geotech.FelleniusSlicesU(s, sd)
	if err != nil || !(u.StdDev > 0) {
		t.Errorf("fellenius U: %v %v", u, err)
	}
	u, err = geotech.BishopSimplifiedSlicesU(s, sd, 100, 1e-14)
	if err != nil || !(u.StdDev > 0) {
		t.Errorf("bishop U: %v %v", u, err)
	}
	_, err = geotech.FelleniusSlicesU(s, nil)
	wantOutOfRange(t, "fellenius_slices_u", "std_devs", err)
	_, err = geotech.FelleniusSlicesU(s, []geotech.Slice{{Weight: -1}})
	if !errors.Is(err, geotech.ErrBadStdDev) {
		t.Errorf("bad std dev: %v", err)
	}
	_, err = geotech.BishopSimplifiedSlicesU(s, sd, 1, 1e-300)
	if !errors.Is(err, geotech.ErrUnavailable) {
		t.Errorf("no convergence: %v", err)
	}
}
