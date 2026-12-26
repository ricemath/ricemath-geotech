package geotech

import (
	"fmt"
	"math"
	"strconv"
	"strings"
	"unicode"
)

// This file ports src/config.rs: the `.yml` form and the `.env` form of spec/settings.md sections 3 and 4.
// One scanner for each form gives lines of `key = value`; one function applies them with the table of keys.

const (
	section   = "geotech"
	envPrefix = "RICEMATH_GEOTECH_"
	keyBuffer = 96
	exactMax  = 1 << 53
)

// ConfigErrorKind is the kind of a config error.
type ConfigErrorKind int

const (
	// ConfigUnknownKey means the key is not a setting of this library.
	ConfigUnknownKey ConfigErrorKind = iota + 1
	// ConfigUnknownSet means the name is not a named set of that field.
	ConfigUnknownSet
	// ConfigBadNumber means the text is not a finite number.
	ConfigBadNumber
	// ConfigOutOfRange means the number is outside the range of the setting.
	ConfigOutOfRange
	// ConfigNegativeStdDev means a standard deviation is negative.
	ConfigNegativeStdDev
	// ConfigBadSyntax means the line is not in the accepted form.
	ConfigBadSyntax
	// ConfigTooDeep means a block is deeper than two levels below the section.
	ConfigTooDeep
	// ConfigDuplicateKey means a key occurs two times.
	ConfigDuplicateKey
	// ConfigDuplicateSection means the section occurs two times.
	ConfigDuplicateSection
	// ConfigNotSupported means correct YAML that is outside the accepted subset.
	ConfigNotSupported
)

var kindText = map[ConfigErrorKind]string{
	ConfigUnknownKey:       "unknown key",
	ConfigUnknownSet:       "unknown set name",
	ConfigBadNumber:        "not a finite number",
	ConfigOutOfRange:       "value outside its range",
	ConfigNegativeStdDev:   "negative standard deviation",
	ConfigBadSyntax:        "bad syntax",
	ConfigTooDeep:          "block is too deep",
	ConfigDuplicateKey:     "duplicate key",
	ConfigDuplicateSection: "duplicate section",
	ConfigNotSupported:     "not supported by this parser",
}

// ConfigError is an error of config text: the line (the first line is 1; 0 for a call of Set) and the byte
// range of the text that is wrong.
type ConfigError struct {
	Kind       ConfigErrorKind
	Line       uint32
	Start, End uint32
}

// Error gives `line N: text of the kind`.
func (e *ConfigError) Error() string {
	return fmt.Sprintf("line %d: %s", e.Line, kindText[e.Kind])
}

func configErr(kind ConfigErrorKind) error { return &ConfigError{Kind: kind} }

// frag is a part of the text with its byte offset in the whole text.
type frag struct {
	s   string
	off int
}

func (f frag) sub(a, b int) frag { return frag{f.s[a:b], f.off + a} }

func (f frag) span() [2]uint32 { return [2]uint32{uint32(f.off), uint32(f.off + len(f.s))} } //nolint:gosec // text is far below 4 GiB

func (f frag) trimEnd(cut string) frag { return f.sub(0, len(strings.TrimRight(f.s, cut))) }

func (f frag) trimStart(cut string) frag {
	return f.sub(len(f.s)-len(strings.TrimLeft(f.s, cut)), len(f.s))
}

func (f frag) trimSpace() frag {
	a := strings.TrimLeftFunc(f.s, unicode.IsSpace)
	g := f.sub(len(f.s)-len(a), len(f.s))
	return g.sub(0, len(strings.TrimRightFunc(g.s, unicode.IsSpace)))
}

type item struct {
	key, value     string
	line           uint32
	keySpan, vSpan [2]uint32
}

func fail(kind ConfigErrorKind, line uint32, span [2]uint32) error {
	return &ConfigError{Kind: kind, Line: line, Start: span[0], End: span[1]}
}

// envKey gives the key of an environment name: lower case, and two underscores make a dot.
func envKey(rest string) (string, bool) {
	var b []byte
	for i := 0; i < len(rest); i++ {
		if len(b) >= keyBuffer {
			return "", false
		}
		if rest[i] == '_' && i+1 < len(rest) && rest[i+1] == '_' {
			b = append(b, '.')
			i++
		} else {
			c := rest[i]
			if c >= 'A' && c <= 'Z' {
				c += 'a' - 'A'
			}
			b = append(b, c)
		}
	}
	return string(b), true
}

// stripComment cuts a comment: a `#` at the start or after a space or tab, outside quotes.
func stripComment(f frag) frag {
	var quote byte
	prevSpace := true
	for i := 0; i < len(f.s); i++ {
		b := f.s[i]
		switch {
		case quote != 0:
			if b == quote {
				quote = 0
			}
		case (b == '"' || b == '\'') && (i == 0 || strings.IndexByte(" \t:", f.s[i-1]) >= 0):
			quote = b
		case b == '#' && prevSpace:
			return f.sub(0, i).trimEnd(" \t\r\n")
		}
		prevSpace = b == ' ' || b == '\t'
	}
	return f.trimEnd(" \t\r\n")
}

// splitPair gives the key and the rest of a `key: value` line.
func splitPair(f frag) (key, rest frag, ok bool) {
	for i := 0; i < len(f.s); i++ {
		if f.s[i] == ':' && (i+1 == len(f.s) || f.s[i+1] == ' ' || f.s[i+1] == '\t') {
			k := f.sub(0, i).trimEnd(" \t\r\n")
			if k.s == "" {
				return frag{}, frag{}, false
			}
			return k, f.sub(i+1, len(f.s)).trimStart(" \t\r\n"), true
		}
	}
	return frag{}, frag{}, false
}

// unquote gives the text of a value: unquoted, or the inside of quotes.
func unquote(f frag) (frag, bool) {
	if f.s != "" && (f.s[0] == '"' || f.s[0] == '\'') {
		inner := f.sub(1, len(f.s))
		end := strings.IndexByte(inner.s, f.s[0])
		if end < 0 || strings.TrimSpace(inner.s[end+1:]) != "" {
			return frag{}, false
		}
		return inner.sub(0, end), true
	}
	return f.trimEnd(" \t\r\n"), true
}

func isFlowOrMarker(f frag) bool {
	return f.s != "" && (strings.IndexByte("[{&*!|>", f.s[0]) >= 0 || strings.HasPrefix(f.s, "- "))
}

type pending struct {
	key      frag
	line     uint32
	hasChild bool
}

type yamlState struct {
	ours, other, seenSection, seenContent bool
	i1, i2                                int // indent of level 1 and 2; -1 when not known
	parent                                *pending
	empty2                                *pending
}

// flush: a block header without lines below it, or a `set:` line without a value, is bad syntax.
func (st *yamlState) flush() error {
	if p := st.parent; p != nil {
		st.parent = nil
		if !p.hasChild {
			return fail(ConfigBadSyntax, p.line, p.key.span())
		}
	}
	if p := st.empty2; p != nil {
		st.empty2 = nil
		return fail(ConfigBadSyntax, p.line, p.key.span())
	}
	return nil
}

// topLevel handles a line without indentation. It reports whether the line was handled.
func (st *yamlState) topLevel(content frag, line uint32) error {
	if content.s == "---" && !st.seenContent {
		st.seenContent = true
		return nil
	}
	st.seenContent = true
	if st.ours {
		if err := st.flush(); err != nil {
			return err
		}
	}
	name, rest, ok := splitPair(content)
	if !ok {
		if strings.HasPrefix(content.s, "- ") || content.s == "-" {
			st.ours, st.other = false, true
			return nil
		}
		if st.other {
			return nil
		}
		return fail(ConfigBadSyntax, line, content.span())
	}
	if name.s != section {
		st.ours, st.other = false, true
		return nil
	}
	if st.seenSection {
		return fail(ConfigDuplicateSection, line, name.span())
	}
	st.seenSection, st.ours, st.other = true, true, false
	st.i1, st.i2 = -1, -1
	if rest.s != "" {
		kind := ConfigBadSyntax
		if isFlowOrMarker(rest) {
			kind = ConfigNotSupported
		}
		return fail(kind, line, rest.span())
	}
	return nil
}

// nested handles a line with indentation inside our section.
func (st *yamlState) nested(line frag, lead int, content frag, lineNo uint32, sink func(item) error) error {
	if strings.Contains(line.s[:lead], "\t") {
		return fail(ConfigBadSyntax, lineNo, line.sub(0, lead).span())
	}
	if content.s == "-" || strings.HasPrefix(content.s, "- ") {
		return fail(ConfigNotSupported, lineNo, content.span())
	}
	key, rest, ok := splitPair(content)
	if !ok {
		return fail(ConfigBadSyntax, lineNo, content.span())
	}
	keySpan := key.span()
	if st.i1 < 0 {
		st.i1 = lead
	}
	level2 := false
	switch {
	case lead == st.i1:
	case lead < st.i1 || st.parent == nil:
		return fail(ConfigBadSyntax, lineNo, keySpan)
	default:
		if st.i2 < 0 {
			st.i2 = lead
		}
		if lead > st.i2 {
			return fail(ConfigTooDeep, lineNo, keySpan)
		}
		if lead < st.i2 {
			return fail(ConfigBadSyntax, lineNo, keySpan)
		}
		if p := st.empty2; p != nil {
			st.empty2 = nil
			return fail(ConfigBadSyntax, p.line, p.key.span())
		}
		level2 = true
	}
	if rest.s == "" {
		if level2 {
			st.empty2 = &pending{key: key, line: lineNo}
			st.parent.hasChild = true
			return nil
		}
		if err := st.flush(); err != nil {
			return err
		}
		st.parent = &pending{key: key, line: lineNo}
		return nil
	}
	if isFlowOrMarker(rest) {
		return fail(ConfigNotSupported, lineNo, rest.span())
	}
	value, ok := unquote(rest)
	if !ok {
		return fail(ConfigBadSyntax, lineNo, rest.span())
	}
	it := item{key: key.s, value: value.s, line: lineNo, keySpan: keySpan, vSpan: value.span()}
	if level2 {
		st.parent.hasChild = true
		parent := st.parent.key.s
		switch {
		case key.s == "set":
			it.key = parent
		case len(parent)+1+len(key.s) > keyBuffer:
			return fail(ConfigUnknownKey, lineNo, keySpan)
		default:
			it.key = parent + "." + key.s
		}
		return sink(it)
	}
	if err := st.flush(); err != nil {
		return err
	}
	return sink(it)
}

func scanYAML(text string, sink func(item) error) error {
	st := yamlState{i1: -1, i2: -1}
	pos := 0
	for n := 0; pos <= len(text); n++ {
		end := strings.IndexByte(text[pos:], '\n')
		if end < 0 {
			end = len(text) - pos
		}
		raw := text[pos : pos+end]
		lineOff := pos
		pos += end + 1
		lineNo := uint32(n + 1) //nolint:gosec // a text has far fewer lines than 2^32
		line := frag{strings.TrimSuffix(raw, "\r"), lineOff}
		body := line.trimStart(" \t")
		lead := len(line.s) - len(body.s)
		content := stripComment(body)
		if content.s == "" {
			continue
		}
		var err error
		switch {
		case lead == 0:
			err = st.topLevel(content, lineNo)
		case st.other && !st.ours:
			continue
		case !st.ours:
			err = fail(ConfigBadSyntax, lineNo, content.span())
		default:
			err = st.nested(line, lead, content, lineNo, sink)
		}
		if err != nil {
			return err
		}
	}
	if st.ours {
		return st.flush()
	}
	return nil
}

func scanEnv(text string, sink func(item) error) error {
	pos := 0
	for n := 0; pos <= len(text); n++ {
		end := strings.IndexByte(text[pos:], '\n')
		if end < 0 {
			end = len(text) - pos
		}
		line := frag{text[pos : pos+end], pos}.trimSpace()
		pos += end + 1
		lineNo := uint32(n + 1) //nolint:gosec // a text has far fewer lines than 2^32
		if line.s == "" || line.s[0] == '#' {
			continue
		}
		if strings.HasPrefix(line.s, "export ") {
			line = line.sub(len("export "), len(line.s)).trimStart(" \t\r\n")
		}
		name, value := line, line.sub(len(line.s), len(line.s))
		if eq := strings.IndexByte(line.s, '='); eq >= 0 {
			name = line.sub(0, eq).trimEnd(" \t\r\n")
			value = line.sub(eq+1, len(line.s)).trimSpace()
		}
		if !strings.HasPrefix(name.s, envPrefix) {
			continue
		}
		if !strings.Contains(line.s, "=") {
			return fail(ConfigBadSyntax, lineNo, name.span())
		}
		if v := value.s; len(v) >= 2 && (v[0] == '"' || v[0] == '\'') && v[len(v)-1] == v[0] {
			value = value.sub(1, len(v)-1)
		}
		key, ok := envKey(name.s[len(envPrefix):])
		if !ok {
			return fail(ConfigUnknownKey, lineNo, name.span())
		}
		if err := sink(item{key: key, value: value.s, line: lineNo, keySpan: name.span(), vSpan: value.span()}); err != nil {
			return err
		}
	}
	return nil
}

// ---------------------------------------------------------------- exact numbers

// fraction gives the float64 nearest to num/den, or false for a den below 1 or a size above 2^53.
func fraction(num, den int64) (float64, bool) {
	if den < 1 || den > exactMax || num > exactMax || num < -exactMax {
		return 0, false
	}
	return float64(num) / float64(den), true
}

func digitsOf(s string) (int64, bool) {
	if s == "" {
		return 0, false
	}
	var v int64
	for i := 0; i < len(s); i++ {
		if s[i] < '0' || s[i] > '9' {
			return 0, false
		}
		v = v*10 + int64(s[i]-'0')
		if v > exactMax {
			return 0, false
		}
	}
	return v, true
}

// parseFraction reads `p/q` with integers p (optional sign) and q.
func parseFraction(s string) (float64, bool) {
	p, q, _ := strings.Cut(s, "/")
	neg := false
	switch {
	case strings.HasPrefix(p, "-"):
		neg, p = true, p[1:]
	case strings.HasPrefix(p, "+"):
		p = p[1:]
	}
	num, ok1 := digitsOf(p)
	den, ok2 := digitsOf(q)
	if !ok1 || !ok2 {
		return 0, false
	}
	if neg {
		num = -num
	}
	return fraction(num, den)
}

func sigDigits(v float64) int {
	m, _, _ := strings.Cut(strconv.FormatFloat(v, 'e', -1, 64), "e")
	n := 0
	for i := 0; i < len(m); i++ {
		if m[i] >= '0' && m[i] <= '9' {
			n++
		}
	}
	return n
}

// textFraction gives the smallest q of at most 100000 for which p/q gives exactly v, for a number that the
// written text should show as a fraction (spec/exact.md section 4 rule 5).
func textFraction(v float64) (p, q int64, ok bool) {
	if !isFinite(v) || v == math.Trunc(v) || sigDigits(v) <= 15 || math.Abs(v) > 1e9 {
		return 0, 0, false
	}
	for q = 2; q <= 100000; q++ {
		p = int64(math.Round(v * float64(q)))
		if f, ok := fraction(p, q); ok && f == v {
			return p, q, true
		}
	}
	return 0, 0, false
}

// parseNumber is the one reader of a number in config text: a decimal text or a fraction `p/q`.
func parseNumber(s string) (float64, bool) {
	if strings.Contains(s, "/") {
		return parseFraction(s)
	}
	if s == "" || strings.Trim(s, "0123456789+-.eE") != "" {
		return 0, false
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil || !isFinite(v) {
		return 0, false
	}
	return v, true
}

// ---------------------------------------------------------------- applying the items

const (
	parsedSelect = iota + 1
	parsedValue
	parsedStdDev
)

type parsed struct {
	kind, index int
	name        string
	value       float64
}

func parseItem(it item) (parsed, error) {
	index, isSet, isSD, found := resolve(it.key)
	if !found {
		return parsed{}, fail(ConfigUnknownKey, it.line, it.keySpan)
	}
	if isSet {
		for _, name := range setKeys[index].sets {
			if name == it.value {
				return parsed{kind: parsedSelect, index: index, name: name}, nil
			}
		}
		return parsed{}, fail(ConfigUnknownSet, it.line, it.vSpan)
	}
	v, ok := parseNumber(it.value)
	if !ok {
		return parsed{}, fail(ConfigBadNumber, it.line, it.vSpan)
	}
	if isSD {
		if v < 0 {
			return parsed{}, fail(ConfigNegativeStdDev, it.line, it.vSpan)
		}
		return parsed{kind: parsedStdDev, index: index, value: v}, nil
	}
	if !numKeys[index].inRange(v) {
		return parsed{}, fail(ConfigOutOfRange, it.line, it.vSpan)
	}
	return parsed{kind: parsedValue, index: index, value: v}, nil
}

func (s *Settings) applyParsed(p parsed) {
	switch p.kind {
	case parsedSelect:
		setKeys[p.index].selectSet(s, p.name)
	case parsedValue:
		numKeys[p.index].put(s, Exact(p.value))
	case parsedStdDev:
		cur := numKeys[p.index].get(s)
		numKeys[p.index].put(s, Measured{value: cur.value, stdDev: p.value})
	}
}

func (s *Settings) run(yaml bool, text string) (int, error) {
	scan := scanEnv
	if yaml {
		scan = scanYAML
	}
	// Phase 0 checks every line in the order of the text. Phases 1 to 3 apply: sets, values, standard deviations.
	count := 0
	seen := map[[2]int]bool{}
	err := scan(text, func(it item) error {
		p, err := parseItem(it)
		if err != nil {
			return err
		}
		if yaml {
			slot := [2]int{p.kind, p.index}
			if seen[slot] {
				return fail(ConfigDuplicateKey, it.line, it.keySpan)
			}
			seen[slot] = true
		}
		count++
		return nil
	})
	if err != nil {
		return 0, err
	}
	work := *s
	for phase := parsedSelect; phase <= parsedStdDev; phase++ {
		err := scan(text, func(it item) error {
			p, err := parseItem(it)
			if err != nil {
				return err
			}
			if p.kind == phase {
				work.applyParsed(p)
			}
			return nil
		})
		if err != nil {
			return 0, err
		}
	}
	*s = work
	return count, nil
}

// ApplyYAML applies the section `geotech` of the text of a `.yml` file and gives the number of `key: value`
// lines applied. Nothing changes when it gives an error. See spec/settings.md section 3.1.
func (s *Settings) ApplyYAML(text string) (int, error) { return s.run(true, text) }

// ApplyEnvText applies the lines RICEMATH_GEOTECH_* of the text of a `.env` file and gives the number applied.
func (s *Settings) ApplyEnvText(text string) (int, error) { return s.run(false, text) }

// ApplyEnvVar applies one environment variable. It gives false when the name is not for this library.
func (s *Settings) ApplyEnvVar(name, value string) (bool, error) {
	if !strings.HasPrefix(name, envPrefix) {
		return false, nil
	}
	span := [2]uint32{0, uint32(len(name))} //nolint:gosec // a name is far shorter than 4 GiB
	key, ok := envKey(name[len(envPrefix):])
	if !ok {
		return false, fail(ConfigUnknownKey, 0, span)
	}
	p, err := parseItem(item{key: key, value: value, keySpan: span, vSpan: [2]uint32{0, uint32(len(value))}}) //nolint:gosec // as above
	if err != nil {
		return false, err
	}
	work := *s
	work.applyParsed(p)
	*s = work
	return true, nil
}

// SettingsFromYAML gives the defaults with the section `geotech` of the text applied.
func SettingsFromYAML(text string) (Settings, error) {
	s := DefaultSettings()
	if _, err := s.ApplyYAML(text); err != nil {
		return Settings{}, err
	}
	return s, nil
}

func writeNumber(b *strings.Builder, indent, name string, m Measured, cite string) {
	if p, q, ok := textFraction(m.value); ok && m.stdDev == 0 {
		fmt.Fprintf(b, "%s%s: %d/%d  # %s\n", indent, name, p, q, cite)
	} else {
		fmt.Fprintf(b, "%s%s: %s  # %s\n", indent, name, strconv.FormatFloat(m.value, 'f', -1, 64), cite)
	}
	if m.stdDev != 0 {
		fmt.Fprintf(b, "%s%s_sd: %s  # %s\n", indent, name, strconv.FormatFloat(m.stdDev, 'f', -1, 64), cite)
	}
}

// YAML gives the full settings as config text (spec/settings.md section 3.3). SettingsFromYAML of this text
// gives equal settings.
func (s Settings) YAML() string {
	var b strings.Builder
	b.WriteString("geotech:\n")
	for _, set := range setKeys {
		fmt.Fprintf(&b, "  %s:\n    set: %s  # %s\n", set.key, set.current(&s), set.current(&s))
		for i := range numKeys {
			if name, ok := strings.CutPrefix(numKeys[i].key, set.key+"."); ok {
				writeNumber(&b, "    ", name, numKeys[i].get(&s), numKeys[i].citation(&s))
			}
		}
	}
	for i := range numKeys {
		if !strings.Contains(numKeys[i].key, ".") {
			writeNumber(&b, "  ", numKeys[i].key, numKeys[i].get(&s), numKeys[i].citation(&s))
		}
	}
	return b.String()
}

// Fingerprint gives FNV-1a (64 bit) of the bytes of the text of YAML. It is not a security hash.
func (s Settings) Fingerprint() uint64 {
	h := uint64(0xcbf29ce484222325)
	for _, c := range []byte(s.YAML()) {
		h ^= uint64(c)
		h *= 0x100000001b3
	}
	return h
}
