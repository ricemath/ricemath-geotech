package geotech_test

import (
	"errors"
	"math"
	"os"
	"regexp"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
	"github.com/ricemath/ricemath-geotech/go/internal/fixture"
)

func TestSoilReplay(t *testing.T) {
	rows, err := fixture.Read("../tests/data", "soil")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, r := range rows {
		got, err, ok := geotech.Call(r.Name, r.Inputs...)
		if !ok {
			continue
		}
		if err != nil {
			t.Fatalf("%s %v: %v", r.Name, r.Inputs, err)
		}
		if math.Abs(got-r.Value) > 1e-12*math.Max(math.Abs(r.Value), 1e-300) && got != r.Value {
			t.Errorf("%s %v: got %v want %v", r.Name, r.Inputs, got, r.Value)
		}
		n++
	}
	if n == 0 {
		t.Fatal("no row replayed")
	}
}

// badInputs has one invalid input for each plain function.
var badInputs = map[string][]float64{
	"void_ratio_from_porosity":      {1},
	"porosity_from_void_ratio":      {-1},
	"void_ratio_from_volumes":       {1, 0},
	"porosity_from_volumes":         {2, 1},
	"degree_of_saturation":          {2, 1},
	"water_content":                 {1, 0},
	"saturation_from_water_content": {1, 3, 1},
	"darcy_velocity":                {0, 1},
	"effective_vertical_stress":     {-1, 0},
	"darcy_flow":                    {1, 1, 0},
	"seepage_velocity":              {1, 1, 2},
	"critical_hydraulic_gradient":   {0.5, 1},
	"exit_gradient_safety":          {1, 0},
	"relative_density_value":        {1, 0.5, 0.6},
	"mohr_coulomb_shear_strength":   {-1, 1, 0.3},
	"mohr_coulomb_safety":           {1, 2, 0, 0.3},
	"unit_weight_dry":               {0, 0.5},
	"unit_weight_moist":             {2.7, 0.6, 2},
	"unit_weight_saturated":         {2.7, -1},
	"unit_weight_buoyant":           {-1, 0.6},
}

func TestInvalidInput(t *testing.T) {
	bad := badInputs
	for name, args := range bad {
		_, err, ok := geotech.Call(name, args...)
		if !ok {
			t.Fatalf("%s not registered", name)
		}
		var ge *geotech.Error
		if !errors.Is(err, geotech.ErrOutOfRange) || !errors.As(err, &ge) || ge.Argument == "" {
			t.Errorf("%s: bad error %v", name, err)
		}
	}
	for _, name := range geotech.Names() {
		if _, ok := bad[name]; !ok {
			t.Errorf("%s has no invalid-input case", name)
		}
	}
}

// TestCoverage reads the C header: every ported name must be in it. It reports the names still open.
func TestCoverage(t *testing.T) {
	text, err := os.ReadFile("../capi/include/ricemath_geotech.h")
	if err != nil {
		t.Fatal(err)
	}
	re := regexp.MustCompile(`rm_geotech_([a-z0-9_]+)\(`)
	header := map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(string(text), -1) {
		header[m[1]] = true
	}
	if len(header) == 0 {
		t.Fatal("no function name found in the C header")
	}
	for _, name := range geotech.Names() {
		if !header[name] {
			t.Errorf("%s is not in the C header", name)
		}
	}
	t.Logf("header names: %d, ported plain functions: %d", len(header), len(geotech.Names()))
}

// TestCoverageAgainstHeader reads the C header and checks that every ported name is in it.
// The header is the list of functions; the names still open are reported, not hidden.
func TestCoverageAgainstHeader(t *testing.T) {
	data, err := os.ReadFile("../capi/include/ricemath_geotech.h")
	if err != nil {
		t.Fatal(err)
	}
	re := regexp.MustCompile(`rm_geotech_([a-z0-9_]+)\(`)
	header := map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(string(data), -1) {
		header[m[1]] = true
	}
	if len(header) == 0 {
		t.Fatal("no function name found in the C header")
	}
	for _, name := range geotech.Names() {
		if !header[name] {
			t.Errorf("%s is ported but not in the header", name)
		}
	}
	open := 0
	for name := range header {
		if _, _, ok := geotech.Call(name, make([]float64, 8)...); !ok {
			open++
		}
	}
	t.Logf("header names: %d, not yet ported as plain functions: %d", len(header), open)
}
