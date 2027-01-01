package geotech

import (
	"errors"
	"fmt"
	"math"
)

// This file ports spec/uncertainty.md: measured numbers, warnings, the propagation of standard deviations and
// the check of a correlation matrix. All modules use it.

// Measured is a number with a standard deviation. A standard deviation of 0 means an exact number.
type Measured struct {
	value, stdDev float64
}

// NewMeasured makes a measured number. The value is not checked: the function that receives it checks its range.
// A standard deviation that is negative, infinite or NaN gives an error of kind UncertainBadStdDev.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if math.IsNaN(stdDev) || math.IsInf(stdDev, 0) || stdDev < 0 {
		return Measured{}, &UncertainError{Kind: UncertainBadStdDev}
	}
	return Measured{value: value, stdDev: stdDev}, nil
}

// Exact makes an exact number (standard deviation 0).
func Exact(value float64) Measured { return Measured{value: value} }

// Value gives the value.
func (m Measured) Value() float64 { return m.value }

// StdDev gives the standard deviation.
func (m Measured) StdDev() float64 { return m.stdDev }

// WarningKind tells why a result has a note.
type WarningKind int

const (
	// NearLimit means the value plus or minus 2 standard deviations leaves the range of an input.
	NearLimit WarningKind = iota + 1
	// OutsideCalibration means an input is outside the range where the calibration set was fitted.
	OutsideCalibration
)

// Warning is the note of a result. It names the input.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String gives `near_limit: input` or `outside_calibration: input`.
func (w Warning) String() string {
	if w.Kind == OutsideCalibration {
		return "outside_calibration: " + w.Input
	}
	return "near_limit: " + w.Input
}

// Uncertain is a result with its standard deviation and an optional note.
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
}

// String gives `value +/- std_dev` and the note when there is one.
func (u Uncertain) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += fmt.Sprintf(" (warning: %s)", u.Warning)
	}
	return s
}

// Propagated is a result with the full gradient: the partial derivative of every input, also of an exact input.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// UncertainKind tells which rule of the uncertain forms an argument broke.
type UncertainKind int

const (
	// UncertainBadStdDev means a standard deviation is negative, infinite or NaN.
	UncertainBadStdDev UncertainKind = iota + 1
	// UncertainBadCorrelation means a correlation matrix is refused.
	UncertainBadCorrelation
	// UncertainUnavailable means the standard deviation cannot be given: a derivative is not finite, or the
	// formula changes within two standard deviations by a step that is too large. Reason tells why.
	UncertainUnavailable
)

// ErrBadStdDev and ErrBadCorrelation are the sentinel errors of the uncertain forms for errors.Is.
var (
	ErrBadStdDev      = errors.New("standard deviation is negative, infinite or NaN")
	ErrBadCorrelation = errors.New("correlation matrix is refused")
	ErrUnavailable    = errors.New("standard deviation is not available")
)

// UncertainError is the error of an uncertain form. Input names the input of a bad standard deviation;
// Reason tells why a correlation matrix is refused.
type UncertainError struct {
	Kind          UncertainKind
	Input, Reason string
}

// Error gives the text of the error.
func (e *UncertainError) Error() string {
	if e.Kind == UncertainBadCorrelation {
		return "correlation matrix " + e.Reason
	}
	if e.Kind == UncertainUnavailable {
		return "unavailable: " + e.Reason
	}
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return fmt.Sprintf("std_dev of input `%s` is negative, infinite or NaN", e.Input)
}

// Is makes errors.Is work with ErrBadStdDev and ErrBadCorrelation.
func (e *UncertainError) Is(target error) bool {
	return (target == ErrBadStdDev && e.Kind == UncertainBadStdDev) ||
		(target == ErrBadCorrelation && e.Kind == UncertainBadCorrelation) ||
		(target == ErrUnavailable && e.Kind == UncertainUnavailable)
}

func badCorrelation(reason string) error {
	return &UncertainError{Kind: UncertainBadCorrelation, Reason: reason}
}

// CheckCorrelation refuses a correlation matrix that is not square, not symmetric, has a diagonal other than 1,
// or is not positive semidefinite.
func CheckCorrelation(r [][]float64) error {
	n := len(r)
	const tol = 1.0 / 1e9
	for i := range r {
		if len(r[i]) != n {
			return badCorrelation("is not square")
		}
	}
	for i := 0; i < n; i++ {
		if !(math.Abs(r[i][i]-1) <= tol) {
			return badCorrelation("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if !(math.Abs(r[i][j]-r[j][i]) <= tol) {
				return badCorrelation("is not symmetric")
			}
		}
	}
	// Cholesky factor with a tolerance: a zero pivot needs a zero column below it.
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return badCorrelation("is not positive semidefinite")
		}
		if d <= tol {
			for i := j + 1; i < n; i++ {
				v := r[i][j]
				for k := 0; k < j; k++ {
					v -= l[i][k] * l[j][k]
				}
				if !(math.Abs(v) <= tol) {
					return badCorrelation("is not positive semidefinite")
				}
			}
			continue
		}
		p := math.Sqrt(d)
		l[j][j] = p
		for i := j + 1; i < n; i++ {
			v := r[i][j]
			for k := 0; k < j; k++ {
				v -= l[i][k] * l[j][k]
			}
			l[i][j] = v / p
		}
	}
	return nil
}

// varianceStdDev keeps the ordinary ordered sum when it is finite, and rescales after overflow.
func varianceStdDev(gradient, stdDevs []float64, correlation [][]float64) float64 {
	variance := 0.0
	scale := 0.0
	for i, gi := range gradient {
		for j, gj := range gradient {
			r := 0.0
			switch {
			case correlation != nil:
				r = correlation[i][j]
			case i == j:
				r = 1
			}
			if stdDevs[i] == 0 || stdDevs[j] == 0 || r == 0 {
				continue
			}
			variance += gi * gj * stdDevs[i] * stdDevs[j] * r
			scale = math.Max(scale, math.Abs(gi*stdDevs[i]))
			scale = math.Max(scale, math.Abs(gj*stdDevs[j]))
		}
	}
	if isFinite(variance) {
		return math.Sqrt(math.Max(variance, 0))
	}
	if !isFinite(scale) {
		return math.Inf(1)
	}
	scaled := 0.0
	for i, gi := range gradient {
		for j, gj := range gradient {
			r := 0.0
			switch {
			case correlation != nil:
				r = correlation[i][j]
			case i == j:
				r = 1
			}
			if stdDevs[i] == 0 || stdDevs[j] == 0 || r == 0 {
				continue
			}
			scaled += (gi * stdDevs[i] / scale) * (gj * stdDevs[j] / scale) * r
		}
	}
	return scale * math.Sqrt(math.Max(scaled, 0))
}

// Limit is the range of an input, for the note near_limit.
type Limit struct{ Lo, Hi float64 }

// evalResult is the value of a function, its partial derivatives and the derivative with respect to the
// unit weight of water.
type evalResult struct {
	value float64
	grad  []float64
	dGw   float64
}

// evalFn computes a value and its derivatives for the given settings.
type evalFn func(s Settings, v []float64) (evalResult, error)

func evalOK(value float64, grad []float64, dGw float64) (evalResult, error) {
	ok := isFinite(value) && isFinite(dGw)
	for _, g := range grad {
		ok = ok && isFinite(g)
	}
	if !ok {
		return evalResult{}, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	return evalResult{value: value, grad: grad, dGw: dGw}, nil
}

// propagate gives the value, the standard deviation and the gradient. The variance is the sum over i and j of
// g[i] g[j] u[i] u[j] r[i][j] plus the square of the derivative times the standard deviation of the water setting.
func propagate(s Settings, values, stdDevs []float64, corr [][]float64, names []string, limits []Limit,
	eval evalFn) (Propagated, error) {
	n := len(values)
	if len(stdDevs) != n {
		return Propagated{}, outOfRange("std_devs")
	}
	for i, sd := range stdDevs {
		if !(isFinite(sd) && sd >= 0) {
			return Propagated{}, &UncertainError{Kind: UncertainBadStdDev, Input: names[i]}
		}
	}
	sdWater := s.UnitWeightWater.stdDev
	if !(isFinite(sdWater) && sdWater >= 0) {
		return Propagated{}, &UncertainError{Kind: UncertainBadStdDev, Input: "unit_weight_water"}
	}
	if corr != nil {
		if len(corr) != n {
			return Propagated{}, badCorrelation("is not square")
		}
		if err := CheckCorrelation(corr); err != nil {
			return Propagated{}, err
		}
	}
	e, err := eval(s, values)
	if err != nil {
		return Propagated{}, err
	}
	variance := 0.0
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1
			}
			variance += e.grad[i] * e.grad[j] * stdDevs[i] * stdDevs[j] * r
		}
	}
	fromWater := e.dGw * sdWater
	variance += fromWater * fromWater
	sd := math.Sqrt(math.Max(variance, 0))
	if !isFinite(variance) {
		sd = varianceStdDev(g[:n], stdDevs[:n], corr)
		for i := n; i < k; i++ {
			sd = math.Hypot(sd, g[i]*stdDevs[i])
		}
	}
	if !isFinite(sd) {
		return Propagated{}, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	var warning *Warning
	for i, lim := range limits {
		if values[i]-2*stdDevs[i] < lim.Lo || values[i]+2*stdDevs[i] > lim.Hi {
			warning = &Warning{Kind: NearLimit, Input: names[i]}
			break
		}
	}
	return Propagated{Output: Uncertain{Value: e.value, StdDev: sd, Warning: warning}, Gradient: e.grad}, nil
}

// LinearFromLog10 changes a value in log10 (with its dex) to the value and the bounds at one standard deviation.
func LinearFromLog10(valueDex Measured) (value, lower, upper float64) {
	return math.Pow(10, valueDex.value), math.Pow(10, valueDex.value-valueDex.stdDev),
		math.Pow(10, valueDex.value+valueDex.stdDev)
}

// Log10FromLinear changes a linear value and its standard deviation to log10 and dex (first order).
// The value must be finite and above 0.
func Log10FromLinear(value, stdDev float64) (Measured, error) {
	if err := above(value, 0, "value"); err != nil {
		return Measured{}, err
	}
	return NewMeasured(math.Log10(value), stdDev/(value*math.Ln10))
}
