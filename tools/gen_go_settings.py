"""Write go/settings_gen.go from spec/settings.tsv and spec/constants.tsv.

The file holds the record of the settings, the sets of constants, the table of keys and the description of each
setting. The generic parser is in go/config.go and knows nothing about the fields.

Usage: gen_go_settings.py [--check]   (--check fails when the committed file differs)
"""
import subprocess
import sys
from operator import itemgetter
from pathlib import Path

from gen_csharp import pascal

ROOT = Path(__file__).resolve().parent.parent
SETTINGS = ROOT / "spec" / "settings.tsv"
CONSTANTS = ROOT / "spec" / "constants.tsv"
OUT = ROOT / "go" / "settings_gen.go"


def literal(text):
    if "/" in text:
        a, b = text.split("/")
        return f"{float(a)!r} / {float(b)!r}"
    return repr(float(text))


def quote(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def bound(text):
    return "math.Inf(1)" if text == "inf" else repr(float(text))


def rows(path):
    lines = path.read_text().splitlines()
    return [ln.split("\t") for ln in lines[1:] if ln.strip()]


def measured(r):
    return f"Measured{{value: {literal(r[2])}, stdDev: {literal(r[3])}}}"


def constants_part(consts, nums, fields, sets_):
    first = consts[0]
    o = [f"const citationConstants = {quote(f'{first[5]}, {first[6]}; read: direct')}", ""]
    o += [f"const citation{pascal(r[0])} = {quote(r[7])}" for r in nums]
    o += ["", "// Constants is a named set of physical constants (SI units).", "type Constants struct {"]
    for f in fields:
        unit = next(r[4] for r in consts if r[1] == f)
        o += [f"\t// {pascal(f)} in {unit}.", f"\t{pascal(f)} Measured"]
    o += ["\t// Key is the key of the set.", "\tKey string", "\t// Citation is the citation of the set.",
          "\tCitation string", "}", ""]
    keys = list(sets_)
    for k in keys:
        o += [f"// Constants{pascal(k)} is the named set `{k}`.", f"var Constants{pascal(k)} = Constants{{"]
        o += [f"\t{pascal(r[1])}: {measured(r)}," for r in sets_[k]]
        o += [f"\tKey: {quote(k)},", "\tCitation: citationConstants,", "}", ""]
    o += ["// ConstantsKeys lists the keys of the named sets of constants.",
          "func ConstantsKeys() []string {", "\treturn []string{" + ", ".join(quote(k) for k in keys) + "}", "}", "",
          "// ConstantsByKey finds a named set of constants.", "func ConstantsByKey(key string) (Constants, bool) {",
          "\tswitch key {"]
    for k in keys:
        o += [f"\tcase {quote(k)}:", f"\t\treturn Constants{pascal(k)}, true"]
    return o + ["\t}", "\treturn Constants{}, false", "}", ""]


def settings_part(settings, nums):
    o = ["// Settings holds the constants, the choices and the sets of this library.", "type Settings struct {",
         "\t// Constants are the physical constants.", "\tConstants Constants"]
    for r in nums:
        o += [f"\t// {pascal(r[0])}: unit {r[4]}.", f"\t{pascal(r[0])} Measured"]
    o += ["}", "", "// DefaultSettings gives the default settings.", "func DefaultSettings() Settings {",
          "\treturn Settings{", f"\t\tConstants: Constants{pascal(settings[0][2])},"]
    o += [f"\t\t{pascal(r[0])}: {measured(r)}," for r in nums]
    o += ["\t}", "}", ""]
    o += ["// SettingInfo describes one setting (a line of spec/settings.tsv).", "type SettingInfo struct {",
          "\tKey, Unit, Citation, Locator string", "\t// Exact is true when the default has no standard deviation.",
          "\tExact bool", "\tText  string", "}", "",
          "// Info gives one entry for each numeric field and each set field, in the order of spec/settings.tsv.",
          "func Info() []SettingInfo {", "\treturn []SettingInfo{"]
    for r in settings:
        exact = "true" if r[1] == "number" and r[3] == "0" else "false"
        c = quote(r[7]) if r[1] == "set" else f"citation{pascal(r[0])}"
        head = f"\t\t{{Key: {quote(r[0])}, Unit: {quote(r[4])}, Citation: {c}, Locator: {quote(r[8])}, "
        o.append(head + f"Exact: {exact}, Text: {quote(r[9])}}},")
    return o + ["\t}", "}", ""]


def num_key(r):
    lo_open = "true" if "above 0" in r[9].lower() else "false"
    p = pascal(r[0])
    return ["\t{", f"\t\tkey: {quote(r[0])},", f"\t\tget: func(s *Settings) Measured {{ return s.{p} }},",
            f"\t\tput: func(s *Settings, v Measured) {{ s.{p} = v }},",
            f"\t\tcitation: func(*Settings) string {{ return citation{p} }},",
            f"\t\tlo: {bound(r[5])}, loOpen: {lo_open}, hi: {bound(r[6])},", "\t},"]


def constants_key(f):
    p = pascal(f)
    return ["\t{", f'\t\tkey: "constants.{f}",',
            f"\t\tget: func(s *Settings) Measured {{ return s.Constants.{p} }},",
            f"\t\tput: func(s *Settings, v Measured) {{ s.Constants.{p} = v }},",
            "\t\tcitation: func(s *Settings) string { return s.Constants.Citation },",
            "\t\tlo: 0, loOpen: true, hi: math.Inf(1),", "\t},"]


def keys_part(nums, fields):
    o = ["var numKeys = []numKey{"]
    for r in sorted(nums, key=itemgetter(0)):
        o += num_key(r)
    for f in fields:
        o += constants_key(f)
    return o + ["}", "", "var setKeys = []setKey{", "\t{", '\t\tkey: "constants",', "\t\tsets: ConstantsKeys(),",
                "\t\tchoose: func(s *Settings, k string) bool {", "\t\t\tc, ok := ConstantsByKey(k)", "\t\t\tif ok {",
                "\t\t\t\ts.Constants = c", "\t\t\t}", "\t\t\treturn ok", "\t\t},",
                "\t\tcurrent: func(s *Settings) string { return s.Constants.Key },", "\t},", "}", "",
                "var _ = math.Inf"]


def render():
    settings = rows(SETTINGS)
    consts = rows(CONSTANTS)
    sets_ = {}
    for r in consts:
        sets_.setdefault(r[0], []).append(r)
    fields = list(dict.fromkeys(r[1] for r in consts))
    nums = [r for r in settings if r[1] == "number"]
    o = ["// Code generated by tools/gen_go_settings.py from spec/settings.tsv and spec/constants.tsv; DO NOT EDIT.",
         "", "package geotech", "", 'import "math"', ""]
    o += constants_part(consts, nums, fields, sets_)
    o += settings_part(settings, nums)
    o += keys_part(nums, fields)
    text = "\n".join(o) + "\n"
    return subprocess.run(["gofmt"], input=text, capture_output=True, text=True, check=True).stdout


if __name__ == "__main__":
    text = render()
    if "--check" in sys.argv:
        sys.exit(0 if OUT.read_text() == text else "go/settings_gen.go is out of date")
    OUT.write_text(text)
