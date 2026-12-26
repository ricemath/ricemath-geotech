package geotech_test

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	geotech "github.com/ricemath/ricemath-geotech/go"
)

var kindNames = map[string]geotech.ConfigErrorKind{
	"UnknownKey": geotech.ConfigUnknownKey, "UnknownSet": geotech.ConfigUnknownSet,
	"BadNumber": geotech.ConfigBadNumber, "OutOfRange": geotech.ConfigOutOfRange,
	"NegativeStdDev": geotech.ConfigNegativeStdDev, "BadSyntax": geotech.ConfigBadSyntax,
	"TooDeep": geotech.ConfigTooDeep, "DuplicateKey": geotech.ConfigDuplicateKey,
	"DuplicateSection": geotech.ConfigDuplicateSection, "NotSupported": geotech.ConfigNotSupported,
}

func tsvRows(t *testing.T, path string) [][]string {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for i, l := range strings.Split(string(data), "\n") {
		if i == 0 && !strings.HasPrefix(l, "#") {
			continue // header
		}
		if l == "" || strings.HasPrefix(l, "#") {
			continue
		}
		rows = append(rows, strings.Split(l, "\t"))
	}
	return rows
}

func TestConfigCases(t *testing.T) {
	unescape := strings.NewReplacer(`\n`, "\n", `\r`, "\r", `\t`, "\t")
	n := 0
	for _, r := range tsvRows(t, "../spec/config_cases.tsv") {
		id, form, text, expect := r[0], r[1], unescape.Replace(r[2]), r[3]
		checks := ""
		if len(r) > 4 {
			checks = r[4]
		}
		s := geotech.DefaultSettings()
		var count int
		var err error
		if form == "yaml" {
			count, err = s.ApplyYAML(text)
		} else {
			count, err = s.ApplyEnvText(text)
		}
		f := strings.Fields(expect)
		if f[0] == "ok" {
			want, _ := strconv.Atoi(f[1])
			if err != nil || count != want {
				t.Errorf("%s: got %d, %v; want ok %d", id, count, err, want)
			}
		} else {
			line, _ := strconv.Atoi(f[2])
			var ce *geotech.ConfigError
			if !errors.As(err, &ce) || ce.Kind != kindNames[f[1]] || int(ce.Line) != line {
				t.Errorf("%s: got %v; want %s at line %d", id, err, f[1], line)
			}
		}
		for _, c := range strings.Split(checks, ";") {
			if c == "" {
				continue
			}
			key, vals, _ := strings.Cut(c, "=")
			v, sd, _ := strings.Cut(vals, " ")
			wantV, _ := strconv.ParseFloat(v, 64)
			wantSD, _ := strconv.ParseFloat(sd, 64)
			got, ok := s.Get(key)
			if !ok || got.Value() != wantV || got.StdDev() != wantSD {
				t.Errorf("%s: %s = %v %v, want %v %v", id, key, got.Value(), got.StdDev(), wantV, wantSD)
			}
		}
		n++
	}
	if n < 40 {
		t.Fatalf("only %d cases replayed", n)
	}
}

func TestErrorSpans(t *testing.T) {
	s := geotech.DefaultSettings()
	text := "geotech:\n  constants.gravity: 1\n"
	_, err := s.ApplyYAML(text)
	var ce *geotech.ConfigError
	if !errors.As(err, &ce) || text[ce.Start:ce.End] != "constants.gravity" || err.Error() != "line 2: unknown key" {
		t.Fatalf("span: %v %+v", err, ce)
	}
	text = "geotech:\n  constants.speed_of_light: fast\n"
	_, err = s.ApplyYAML(text)
	if !errors.As(err, &ce) || text[ce.Start:ce.End] != "fast" {
		t.Fatalf("value span: %+v", ce)
	}
	_, err = s.ApplyEnvText("A=1\nRICEMATH_GEOTECH_NOPE=1\n")
	if !errors.As(err, &ce) || ce.Line != 2 || ce.Start != 4 || int(ce.End) != 4+len("RICEMATH_GEOTECH_NOPE") {
		t.Fatalf("env span: %+v", ce)
	}
}

func TestEnvVar(t *testing.T) {
	s := geotech.DefaultSettings()
	if ok, err := s.ApplyEnvVar("HOME", "/root"); ok || err != nil {
		t.Fatalf("other name: %v %v", ok, err)
	}
	if ok, err := s.ApplyEnvVar("RICEMATH_GEOTECH_UNIT_WEIGHT_WATER", "9800"); !ok || err != nil {
		t.Fatalf("own name: %v %v", ok, err)
	}
	if v, _ := s.Get("unit_weight_water"); v.Value() != 9800 {
		t.Fatalf("value %v", v.Value())
	}
	before := s
	if _, err := s.ApplyEnvVar("RICEMATH_GEOTECH_UNIT_WEIGHT_WATER", "-1"); !isKind(err, geotech.ConfigOutOfRange) || s != before {
		t.Fatalf("range: %v", err)
	}
	if _, err := s.ApplyEnvVar("RICEMATH_GEOTECH_NOPE", "1"); !isKind(err, geotech.ConfigUnknownKey) {
		t.Fatalf("key: %v", err)
	}
}

func isKind(err error, k geotech.ConfigErrorKind) bool {
	var ce *geotech.ConfigError
	return errors.As(err, &ce) && ce.Kind == k
}

func TestDefaultsEqualTheDataFiles(t *testing.T) {
	s := geotech.DefaultSettings()
	for _, r := range tsvRows(t, "../spec/settings.tsv") {
		if r[1] != "number" {
			continue
		}
		want, sd := evalNumber(t, r[2]), evalNumber(t, r[3])
		got, ok := s.Get(r[0])
		if !ok || got.Value() != want || got.StdDev() != sd {
			t.Errorf("%s: %v %v, want %v %v", r[0], got.Value(), got.StdDev(), want, sd)
		}
	}
	for _, r := range tsvRows(t, "../spec/constants.tsv") {
		want, sd := evalNumber(t, r[2]), evalNumber(t, r[3])
		got, ok := geotech.NamedSetValue(r[0], r[1])
		if !ok || got.Value() != want || got.StdDev() != sd {
			t.Errorf("%s.%s: %v %v, want %v %v", r[0], r[1], got.Value(), got.StdDev(), want, sd)
		}
	}
	infos := geotech.Info()
	if len(infos) == 0 || infos[0].Key != "constants" || infos[0].Citation != "spec/constants.tsv" {
		t.Fatalf("info %+v", infos)
	}
	if _, ok := geotech.NamedSetValue("nope", "speed_of_light"); ok {
		t.Fatal("unknown set")
	}
}

func evalNumber(t *testing.T, text string) float64 {
	t.Helper()
	if a, b, ok := strings.Cut(text, "/"); ok {
		x, _ := strconv.ParseFloat(a, 64)
		y, _ := strconv.ParseFloat(b, 64)
		return x / y
	}
	v, err := strconv.ParseFloat(text, 64)
	if err != nil {
		t.Fatalf("number %q: %v", text, err)
	}
	return v
}

func TestYAMLRoundTrip(t *testing.T) {
	d := geotech.DefaultSettings()
	back, err := geotech.SettingsFromYAML(d.YAML())
	if err != nil || back != d {
		t.Fatalf("defaults: %v\n%s", err, d.YAML())
	}
	if !strings.HasPrefix(d.YAML(), "geotech:\n  constants:\n    set: codata2022  # codata2022\n") {
		t.Fatalf("text:\n%s", d.YAML())
	}
	c := d
	if err := c.Set("unit_weight_water", geotech.Exact(9800.1)); err != nil {
		t.Fatal(err)
	}
	if err := c.Set("unit_weight_water_sd", geotech.Exact(2.5)); err != nil {
		t.Fatal(err)
	}
	if err := c.SetFraction("local_shear_fraction", 1, 3); err != nil {
		t.Fatal(err)
	}
	if err := c.Set("constants.speed_of_light", geotech.Exact(3e8)); err != nil {
		t.Fatal(err)
	}
	back, err = geotech.SettingsFromYAML(c.YAML())
	if err != nil || back != c {
		t.Fatalf("changed: %v\n%s", err, c.YAML())
	}
	if c.Fingerprint() == d.Fingerprint() || d.Fingerprint() != geotech.DefaultSettings().Fingerprint() {
		t.Fatal("fingerprint")
	}
	if !strings.Contains(c.YAML(), "local_shear_fraction: 1/3  # ") {
		t.Fatalf("fraction not written:\n%s", c.YAML())
	}
}

func TestSetGetValidate(t *testing.T) {
	s := geotech.DefaultSettings()
	if err := s.Set("local_shear_fraction", geotech.Exact(1.5)); !isKind(err, geotech.ConfigOutOfRange) {
		t.Fatalf("range: %v", err)
	}
	if err := s.Set("nope", geotech.Exact(1)); !isKind(err, geotech.ConfigUnknownKey) {
		t.Fatalf("key: %v", err)
	}
	if err := s.Set("constants", geotech.Exact(1)); !isKind(err, geotech.ConfigBadNumber) {
		t.Fatalf("set key: %v", err)
	}
	if err := s.Set("unit_weight_water_sd", geotech.Exact(-1)); !isKind(err, geotech.ConfigNegativeStdDev) {
		t.Fatalf("sd: %v", err)
	}
	if err := s.Set("unit_weight_water_sd", geotech.Exact(math.Inf(1))); !isKind(err, geotech.ConfigOutOfRange) {
		t.Fatalf("sd inf: %v", err)
	}
	if err := s.SetFraction("local_shear_fraction", 1, 0); !isKind(err, geotech.ConfigBadNumber) {
		t.Fatalf("fraction: %v", err)
	}
	if err := s.SetNamed("constants", "codata2022"); err != nil {
		t.Fatal(err)
	}
	if err := s.SetNamed("constants", "nope"); !isKind(err, geotech.ConfigUnknownSet) {
		t.Fatalf("named: %v", err)
	}
	if err := s.SetNamed("unit_weight_water", "x"); !isKind(err, geotech.ConfigUnknownKey) {
		t.Fatalf("named key: %v", err)
	}
	if _, ok := s.Get("constants"); ok {
		t.Fatal("a set key has no number")
	}
	if sd, ok := s.Get("constants.gravitational_constant_sd"); !ok || sd.Value() != 1.5e-15 {
		t.Fatalf("sd read: %v", sd)
	}
	if err := s.Validate(); err != nil {
		t.Fatal(err)
	}
	// A user can write any number into a public field of a copy; the functions refuse it.
	bad := geotech.DefaultSettings()
	bad.UnitWeightWater, _ = geotech.NewMeasured(-5, 0)
	if err := bad.Validate(); !isKind(err, geotech.ConfigOutOfRange) {
		t.Fatalf("validate: %v", err)
	}
	if _, err := geotech.UnitWeightDryWith(bad, 2.7, 0.6); !errors.Is(err, geotech.ErrOutOfRange) {
		t.Fatalf("function with a bad setting: %v", err)
	}
}
