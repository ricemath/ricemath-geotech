// Package fixture reads the reference files of tests/data in place.
package fixture

import (
	"bufio"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Row is one line of a reference file.
type Row struct {
	Name   string
	Inputs []float64
	Value  float64
	Fields []string
}

// Dir is the folder of the reference files, relative to go/internal/fixture.
const Dir = "../../../tests/data"

// Floats parses numbers separated by ";".
func Floats(text string) ([]float64, error) {
	var out []float64
	for _, p := range strings.Split(text, ";") {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}

// Read reads tests/data/<module>.tsv. The first line is a header only when it holds no numbers.
func Read(dir, module string) ([]Row, error) {
	f, err := os.Open(filepath.Join(dir, module+".tsv"))
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	var rows []Row
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	first := true
	for sc.Scan() {
		fields := strings.Split(sc.Text(), "\t")
		if len(fields) < 3 {
			first = false
			continue
		}
		in, err := Floats(fields[1])
		if err != nil {
			if first {
				// A header line has no numbers; a file without a header starts with a data line.
				first = false
				continue
			}
			return nil, err
		}
		first = false
		val, err := strconv.ParseFloat(fields[2], 64)
		if err != nil {
			continue
		}
		rows = append(rows, Row{Name: fields[0], Inputs: in, Value: val, Fields: fields})
	}
	return rows, sc.Err()
}
