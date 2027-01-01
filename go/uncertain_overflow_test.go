package geotech

import (
	"math"
	"testing"
)

func TestVarianceStdDevOverflow(t *testing.T) {
	if got := varianceStdDev([]float64{1e200, 1}, []float64{0, 1}, nil); got != 1 {
		t.Fatalf("zero deviation case: got %v, want 1", got)
	}
	corr := [][]float64{{1, -0.5}, {-0.5, 1}}
	if got := varianceStdDev([]float64{1e200, 1e200}, []float64{1, 1}, corr); got != 1e200 {
		t.Fatalf("negative correlation case: got %v, want 1e200", got)
	}
	if got, want := varianceStdDev([]float64{3, 4}, []float64{0.1, 0.2}, nil), math.Sqrt(0.73); math.Abs(got-want) > 1e-15 {
		t.Fatalf("ordinary case: got %v, want %v", got, want)
	}
}
