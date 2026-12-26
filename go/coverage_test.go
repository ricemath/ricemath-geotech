package geotech_test

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"sync"
	"testing"
)

// openModules is the one list of the modules that the Go port does not have yet. The test fails when a function
// of a module that is not on this list is missing, and when a module on this list is complete: then remove it.
var openModules = []string{"liquefaction", "pile", "settlement", "slope"}

// srcModules are the modules of src/ that hold the functions of the C header.
var srcModules = []string{"soil", "bearing", "wall", "settlement", "slope", "pile", "liquefaction"}

// goAlias maps a C name to the Go name when the PascalCase of the C name is not the Go name.
var goAlias = map[string]string{
	"unit_weights":            "UnitWeightsOf",
	"effective_footing":       "EffectiveFootingOf",
	"settings_default":        "DefaultSettings",
	"settings_apply_yaml":     "ApplyYAML",
	"settings_apply_env_text": "ApplyEnvText",
	"settings_apply_env_var":  "ApplyEnvVar",
	"settings_fingerprint":    "Fingerprint",
	"settings_get":            "Get",
	"settings_info":           "Info",
	"settings_set":            "Set",
	"settings_set_fraction":   "SetFraction",
	"settings_set_named":      "SetNamed",
	"settings_validate":       "Validate",
	"settings_yaml":           "YAML",
	"settings_info_count":     "-", // a C-only helper of the table
	"settings_size":           "-", // C layout of the record
	"settings_align":          "-", // C layout of the record
}

// notInGo are the suffixes of calls that the Go library does not have: use a loop.
var notInGo = regexp.MustCompile(`_batch$`)

func pascal(name string) string {
	var b strings.Builder
	for _, p := range strings.Split(name, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

// headerNames reads the names of the C header.
func headerNames(t *testing.T) []string {
	t.Helper()
	text, err := os.ReadFile("../capi/include/ricemath_geotech.h")
	if err != nil {
		t.Fatal(err)
	}
	seen := map[string]bool{}
	var names []string
	for _, m := range regexp.MustCompile(`rm_geotech_([a-z0-9_]+)\(`).FindAllStringSubmatch(string(text), -1) {
		if !seen[m[1]] {
			seen[m[1]] = true
			names = append(names, m[1])
		}
	}
	if len(names) == 0 {
		t.Fatal("no function name found in the C header")
	}
	sort.Strings(names)
	return names
}

var (
	srcOnce  sync.Once
	srcCache = map[string]string{}
	modCache = map[string]string{}
	modMu    sync.Mutex
)

// moduleOf finds the module of a C name from `pub fn` lines of src/: the full name first, then without a suffix.
func moduleOf(t *testing.T, name string) string {
	t.Helper()
	if strings.HasPrefix(name, "settings_") {
		return "settings"
	}
	modMu.Lock()
	defer modMu.Unlock()
	if m, ok := modCache[name]; ok {
		return m
	}
	srcOnce.Do(func() {
		for _, m := range srcModules {
			text, err := os.ReadFile("../src/" + m + ".rs")
			if err != nil {
				t.Fatal(err)
			}
			srcCache[m] = string(text)
		}
	})
	candidates := []string{name}
	for _, suffix := range []string{"_propagate", "_u", "_with", "_batch"} {
		if base, ok := strings.CutSuffix(name, suffix); ok {
			candidates = append(candidates, base)
		}
	}
	for _, c := range candidates {
		re := regexp.MustCompile(`(?m)^\s*pub fn ` + c + `\b`)
		for _, m := range srcModules {
			if re.MatchString(srcCache[m]) {
				modCache[name] = m
				return m
			}
		}
	}
	return ""
}

// goFunctions gives the exported functions and methods of the Go library (not the tests).
func goFunctions(t *testing.T) map[string]bool {
	t.Helper()
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	out := map[string]bool{}
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		tree, err := parser.ParseFile(token.NewFileSet(), f, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, d := range tree.Decls {
			if fn, ok := d.(*ast.FuncDecl); ok && fn.Name.IsExported() {
				out[fn.Name.Name] = true
			}
		}
	}
	return out
}

// coverageProblems gives the problems of a port: a missing function of a module that is not open, an unknown
// module, and a complete module on the open list.
func coverageProblems(names []string, module func(string) string, have map[string]bool, open []string) []string {
	missing := map[string][]string{}
	var problems []string
	for _, name := range names {
		if notInGo.MatchString(name) {
			continue
		}
		goName, aliased := goAlias[name]
		if !aliased {
			goName = pascal(name)
		}
		if goName == "-" {
			continue
		}
		m := module(name)
		if m == "" {
			problems = append(problems, "no module in src/ for "+name)
			continue
		}
		if !have[goName] {
			missing[m] = append(missing[m], name)
		}
	}
	isOpen := map[string]bool{}
	for _, m := range open {
		isOpen[m] = true
		if len(missing[m]) == 0 {
			problems = append(problems, "module "+m+" is complete: remove it from the list of open modules")
		}
	}
	for m, list := range missing {
		if !isOpen[m] {
			problems = append(problems, "module "+m+" misses: "+strings.Join(list, ", "))
		}
	}
	sort.Strings(problems)
	return problems
}

// TestCoverage reads the C header and the module of each function from src/. A function of a module that is
// not on the list of open modules must be in Go.
func TestCoverage(t *testing.T) {
	names := headerNames(t)
	have := goFunctions(t)
	problems := coverageProblems(names, func(n string) string { return moduleOf(t, n) }, have, openModules)
	for _, p := range problems {
		t.Error(p)
	}
	t.Logf("header names: %d, Go functions: %d, open modules: %v", len(names), len(have), openModules)
}

// TestCoverageFailsForAMissingFunction removes one function of the soil module and one of the settings from the
// set of Go functions: the check must fail for each, and for a complete module on the open list.
func TestCoverageFailsForAMissingFunction(t *testing.T) {
	names := headerNames(t)
	module := func(n string) string { return moduleOf(t, n) }
	for _, gone := range []string{"DarcyFlowPropagate", "UnitWeightDryWith", "EquivalentPermeability", "ApplyYAML", "LayeredVerticalStress", "RankineLateralForce", "SlidingSafetyFactorU", "RetainingWallStability", "CoulombCoefficients"} {
		have := goFunctions(t)
		if !have[gone] {
			t.Fatalf("%s is not in Go", gone)
		}
		delete(have, gone)
		if p := coverageProblems(names, module, have, openModules); len(p) != 1 || !strings.Contains(p[0], "misses") {
			t.Errorf("removing %s: problems %v", gone, p)
		}
	}
	if p := coverageProblems(names, module, goFunctions(t), append([]string{"soil"}, openModules...)); len(p) != 1 ||
		!strings.Contains(p[0], "module soil is complete") {
		t.Errorf("complete module on the list: %v", p)
	}
}
