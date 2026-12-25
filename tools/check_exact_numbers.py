"""Gate check of spec/exact.md section 2: each decimal literal in src/ is exact, a power of ten, a number of a
source table, or marked. Standard library only. Run with `python3 -I tools/check_exact_numbers.py`.

Options: `--self-test` runs the built-in cases; `--file PATH` (repeatable) reads these files instead of src/.
"""
import re
import sys
from contextlib import suppress
from fractions import Fraction
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
TABLES = ("spec/constants.tsv", "spec/settings.tsv", "spec/calibrations/shipped.tsv")

MASK = re.compile(
    r'r(?P<h>#*)".*?"(?P=h)'  # raw string
    r'|b?"(?:\\.|[^"\\])*"'  # string
    r"|//[^\n]*"  # line comment
    r"|/\*"  # block comment start
    r"|b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'\n])'"  # character literal
    r"|'[A-Za-z_]\w*",  # lifetime
    re.DOTALL,
)

INT_SUFFIX = r"[iu](?:8|16|32|64|128|size)"
NUMBER = re.compile(
    r"0[xob][0-9a-zA-Z_]*"
    r"|\d[\d_]*(?:\.(?![.A-Za-z_])(?:\d[\d_]*)?)?(?:[eE][+-]?[\d_]+)?(?:f32|f64|" + INT_SUFFIX + r")?"
)


def mask(text):
    """Source with strings, comments, character literals and lifetimes replaced by spaces (lines are kept)."""
    out, start = [], 0

    def blank(s):
        return re.sub(r"[^\n]", " ", s)

    while m := MASK.search(text, start):
        out.append(text[start:m.start()])
        end = m.end()
        if m.group() == "/*":
            depth = 1
            while depth and end < len(text):
                two = text[end:end + 2]
                if two == "/*":
                    depth, end = depth + 1, end + 2
                elif two == "*/":
                    depth, end = depth - 1, end + 2
                else:
                    end += 1
        out.append(blank(text[m.start():end]))
        start = end
    out.append(text[start:])
    return "".join(out)


def decimal_literals(code):
    """Yield (offset, token) for each decimal literal of masked code."""
    for m in NUMBER.finditer(code):
        tok, at = m.group(), m.start()
        if at > 0 and (code[at - 1].isalnum() or code[at - 1] == "_"):
            continue
        if at > 0 and code[at - 1] == "." and not (at > 1 and code[at - 2] == "."):
            continue  # tuple index
        if tok[:2] in ("0x", "0o", "0b") or re.search(INT_SUFFIX + "$", tok):
            continue
        if "." in tok or re.search(r"[eE]|f32$|f64$", tok):
            yield at, tok


def value_of(tok):
    text = re.sub(r"(f32|f64)$", "", tok).replace("_", "")
    if text.endswith("."):
        text += "0"
    return Fraction(text)


def exact_in_binary(v):
    d = v.denominator
    return d & (d - 1) == 0


def power_of_ten(v):
    if v.denominator != 1 or v < 1:
        return False
    n = v.numerator
    while n % 10 == 0:
        n //= 10
    return n == 1


def source_numbers():
    values = set()
    for name in TABLES:
        path = ROOT / name
        if not path.exists():
            continue
        for line in path.read_text().splitlines():
            for cell in line.split("\t"):
                cell = cell.strip()
                m = re.fullmatch(r"([+-]?\d+)/(\d+)", cell)
                if m and int(m[2]) > 0:
                    values.add(float(Fraction(int(m[1]), int(m[2]))))
                    continue
                with suppress(ValueError):
                    values.add(float(cell))
    return values


def code_lines(text):
    """The lines before the first `#[cfg(test)]` line."""
    lines = text.split("\n")
    for i, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            return lines[:i]
    return lines


def block_lines(lines):
    """Indexes of lines between exact-ok-begin and exact-ok-end."""
    block, in_block = set(), False
    for i, line in enumerate(lines):
        if re.search(r"//\s*exact-ok-begin:\s*\S", line):
            in_block = True
        elif re.search(r"//\s*exact-ok-end\b", line):
            in_block = False
        elif in_block:
            block.add(i)
    return block


def check_text(name, text, sources):
    """The list of messages for one file."""
    lines = code_lines(text)
    code = mask("\n".join(lines))
    starts, pos = [], 0
    for line in code.split("\n"):
        starts.append(pos)
        pos += len(line) + 1
    block = block_lines(lines)
    messages = []
    for at, tok in decimal_literals(code):
        i = max(k for k, s in enumerate(starts) if s <= at)
        v = value_of(tok)
        ok = exact_in_binary(v) or power_of_ten(v) or float(v) in sources
        if ok or i in block or re.search(r"//\s*exact-ok:\s*\S[^\n]*$", lines[i]):
            continue
        messages.append(f"{name}:{i + 1}: decimal literal {tok} is not exact in binary, not a power of ten "
                        "and not a number of a source (spec/exact.md section 2)")
    return messages


def check_files(paths):
    sources = source_numbers()
    messages = []
    for p in paths:
        messages += check_text(str(p), Path(p).read_text(), sources)
    return messages


SELF_PASS = [
    "fn f() -> f64 { 2.0 + 0.5 + 1.5 + 0.125 + 1e3 + 1e44 }",
    "fn f() -> f64 { 1_000.0 }",
    "fn f() -> f64 { 6.67430e-11 }",  # a number of spec/constants.tsv
    "fn f() -> f64 { 299_792_458.0 }",
    "fn f() { let a = 5; let b = 0xFF; let c = 0o7; let d = 0b11; let e = 1_000u64; }",
    "fn f(p: (i32, i32)) -> i32 { p.0 + p.1 }",
    "fn f() { for _ in 1..2 {} let _ = 1.max(2); }",
    "fn f() {}\n#[cfg(test)]\nmod t { fn g() -> f64 { 0.1 } }",
    "// 0.1 in a comment\n/// 0.2 in a doc\n/* 0.3 */ fn f() -> &'static str { \"0.4 in a string\" }",
    "fn f() -> char { '0' } fn g<'a>(x: &'a str) -> &'a str { x }",
    "fn f() -> f64 { 0.1 } // exact-ok: tolerance of the loop",
    "// exact-ok-begin: tools/oracle/exact_numbers.py\nconst T: [f64; 1] = [0.1];\n// exact-ok-end",
    "fn f() -> f64 { 3f64 + 1.0f64 + 2.0e0 }",
]
SELF_FAIL = [
    ("fn f() -> f64 { 0.3333333333333333 }", "0.3333333333333333"),
    ("fn f() -> f64 { 0.1 }", "0.1"),
    ("fn f() -> f64 { 2.5e-3 }", "2.5e-3"),
    ("fn f() -> f64 { 1_000.1 }", "1_000.1"),
    ("fn f() -> f64 { 0.1f64 }", "0.1f64"),
    ("fn f() -> f64 { 1e-7 }", "1e-7"),
    ("fn f() -> f64 { 3.3f32 }", "3.3f32"),
    ("fn f() -> f64 { 0.1 } // exact-ok:", "0.1"),
    ("// exact-ok-begin: x\nfn f() {}\n// exact-ok-end\nfn g() -> f64 { 0.1 }", "0.1"),
    ("fn f<'a>(x: &'a f64) -> f64 { *x * 0.7 }", "0.7"),
    ("fn f() -> f64 { 1.0 / 3.0 * 0.6 }", "0.6"),
]


def self_test():
    sources = source_numbers()
    bad = 0
    for k, text in enumerate(SELF_PASS):
        got = check_text("case", text, sources)
        if got:
            bad += 1
            print(f"self-test pass case {k} fails: {got}")
    for k, (text, lit) in enumerate(SELF_FAIL):
        got = check_text("case", text, sources)
        if not got or lit not in got[0]:
            bad += 1
            print(f"self-test fail case {k} did not fail on {lit}: {got}")
    if bad:
        return 1
    print(f"check_exact_numbers self-test: {len(SELF_PASS)} pass cases and {len(SELF_FAIL)} fail cases ok")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if "--file" in argv:
        files = [Path(a) for a in argv[1:] if not a.startswith("--")]
    else:
        files = sorted((ROOT / "src").rglob("*.rs"))
    messages = check_files(files)
    for m in messages:
        print(m)
    if messages:
        return 1
    print(f"check_exact_numbers: {len(files)} files ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
