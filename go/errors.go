package geotech

import (
	"errors"
	"fmt"
)

// Kind tells which rule an argument broke.
type Kind int

const (
	// KindOutOfRange means an argument is outside the range of the formula.
	KindOutOfRange Kind = iota + 1
	// KindNotFinite means a result is infinite or NaN.
	KindNotFinite
)

// Sentinel errors for errors.Is.
var (
	ErrOutOfRange = errors.New("argument is outside its range")
	ErrNotFinite  = errors.New("result is not finite")
)

// Error is the error of a function. It names the kind and the argument.
type Error struct {
	Kind     Kind
	Argument string
}

// Error gives the text of the error.
func (e *Error) Error() string {
	if e.Kind == KindNotFinite {
		return fmt.Sprintf("result for `%s` is not finite", e.Argument)
	}
	return fmt.Sprintf("argument `%s` is outside its range", e.Argument)
}

// Is makes errors.Is work with ErrOutOfRange and ErrNotFinite.
func (e *Error) Is(target error) bool {
	return (target == ErrOutOfRange && e.Kind == KindOutOfRange) ||
		(target == ErrNotFinite && e.Kind == KindNotFinite)
}

func outOfRange(arg string) error { return &Error{Kind: KindOutOfRange, Argument: arg} }

func isFinite(x float64) bool { return x-x == 0 }

// atLeast checks that x is finite and at least lo.
func atLeast(x, lo float64, arg string) error {
	if isFinite(x) && x >= lo {
		return nil
	}
	return outOfRange(arg)
}

// above checks that x is finite and above lo.
func above(x, lo float64, arg string) error {
	if isFinite(x) && x > lo {
		return nil
	}
	return outOfRange(arg)
}

func finite(x float64, arg string) error {
	if isFinite(x) {
		return nil
	}
	return outOfRange(arg)
}

func result(v float64) (float64, error) {
	if !isFinite(v) {
		return 0, &Error{Kind: KindNotFinite, Argument: "result"}
	}
	return v, nil
}
