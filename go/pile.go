package geotech

// PileTotalCapacity gives the nominal capacity of a pile in N: the sum of the side resistances of the segments
// and the tip resistance. Each value must be finite and at least 0. It has no `U` form: for independent segments,
// add the variances yourself.
func PileTotalCapacity(side []float64, tip float64) (float64, error) {
	if err := atLeast(tip, 0, "tip"); err != nil {
		return 0, err
	}
	sum := tip
	for _, s := range side {
		if err := atLeast(s, 0, "side"); err != nil {
			return 0, err
		}
		sum += s
	}
	return result(sum)
}
