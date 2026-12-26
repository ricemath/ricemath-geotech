package geotech

import (
	"math"
	"strings"
)

// This file ports the generic part of src/settings.rs: access by key, validation and named sets. The table of
// keys and the record are in settings_gen.go (written by tools/gen_go_settings.py).

// numKey is one numeric setting: how to read and write it, and its range.
type numKey struct {
	key      string
	get      func(*Settings) Measured
	put      func(*Settings, Measured)
	citation func(*Settings) string
	lo       float64
	loOpen   bool
	hi       float64
}

func (n *numKey) inRange(v float64) bool {
	if !isFinite(v) {
		return false
	}
	if n.loOpen {
		return v > n.lo && v <= n.hi
	}
	return v >= n.lo && v <= n.hi
}

// setKey is a key that selects a named set.
type setKey struct {
	key       string
	sets      []string
	select_   func(*Settings, string) bool
	current   func(*Settings) string
	selectSet func(*Settings, string)
}

// resolve finds what a key names: the index, whether it is a set, and whether it is the `_sd` of a number.
func resolve(key string) (index int, isSet, isSD, found bool) {
	for i := range setKeys {
		if setKeys[i].key == key {
			return i, true, false, true
		}
	}
	for i := range numKeys {
		if numKeys[i].key == key {
			return i, false, false, true
		}
	}
	base, ok := strings.CutSuffix(key, "_sd")
	if !ok {
		return 0, false, false, false
	}
	for i := range numKeys {
		if numKeys[i].key == base {
			return i, false, true, true
		}
	}
	return 0, false, false, false
}

// Get reads a number by key. The key `name_sd` gives the standard deviation of `name` as the value.
func (s Settings) Get(key string) (Measured, bool) {
	i, isSet, isSD, found := resolve(key)
	if !found || isSet {
		return Measured{}, false
	}
	m := numKeys[i].get(&s)
	if isSD {
		return Exact(m.stdDev), true
	}
	return m, true
}

// Set sets a number by key. With the key `name_sd` the value of `value` is the new standard deviation.
// Nothing changes on an error.
func (s *Settings) Set(key string, value Measured) error {
	i, isSet, isSD, found := resolve(key)
	switch {
	case !found:
		return configErr(ConfigUnknownKey)
	case isSet:
		return configErr(ConfigBadNumber)
	case isSD:
		sd := value.value
		if math.IsNaN(sd) || sd < 0 {
			return configErr(ConfigNegativeStdDev)
		}
		if math.IsInf(sd, 0) {
			return configErr(ConfigOutOfRange)
		}
		cur := numKeys[i].get(s)
		numKeys[i].put(s, Measured{value: cur.value, stdDev: sd})
	default:
		if !numKeys[i].inRange(value.value) {
			return configErr(ConfigOutOfRange)
		}
		numKeys[i].put(s, value)
	}
	return nil
}

// SetFraction sets a number to the fraction num/den with a standard deviation of 0.
func (s *Settings) SetFraction(key string, num, den int64) error {
	v, ok := fraction(num, den)
	if !ok {
		return configErr(ConfigBadNumber)
	}
	return s.Set(key, Exact(v))
}

// SetNamed selects a named set for a set field (for example `constants`).
func (s *Settings) SetNamed(key, setKey string) error {
	i, isSet, _, found := resolve(key)
	if !found || !isSet {
		return configErr(ConfigUnknownKey)
	}
	if !setKeys[i].select_(s, setKey) {
		return configErr(ConfigUnknownSet)
	}
	return nil
}

// Validate checks that each value is finite and in its range and each standard deviation is not negative.
func (s Settings) Validate() error {
	for i := range numKeys {
		m := numKeys[i].get(&s)
		if !numKeys[i].inRange(m.value) {
			return configErr(ConfigOutOfRange)
		}
		if math.IsNaN(m.stdDev) || m.stdDev < 0 {
			return configErr(ConfigNegativeStdDev)
		}
		if math.IsInf(m.stdDev, 0) {
			return configErr(ConfigOutOfRange)
		}
	}
	return nil
}

// NamedSetValue gives one coefficient of a named set (a set of constants).
func NamedSetValue(setKey, coefficient string) (Measured, bool) {
	c, ok := ConstantsByKey(setKey)
	if !ok {
		return Measured{}, false
	}
	return Settings{Constants: c}.Get("constants." + coefficient)
}
