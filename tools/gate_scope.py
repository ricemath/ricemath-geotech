"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import sys
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (
        r"XLL|Excel XLL",
        ("excel-xll/", "xll/"),
        ("excel-xll", "excel_xll", "xll"),
    ),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|no_std|ARM64|Microcontroller|(crate|crates\.io) package)\b"
)
# Steps that need the packages of all languages together.
TOGETHER = re.compile(
    r"\b(every|each|all) (language )?bindings?\b|uncertainty guide: every example"
)
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/")
TEXT_FILES = {"AGENTS.md", "README.md", "CHANGELOG.md"}
RUST = "rust"
STEP = re.compile(r'^step "([^"]*)"')
PATH = re.compile(r"^(export )?PATH=", re.MULTILINE)
SETUP = re.compile(r"\s*(#.*|(export\s+)?[A-Za-z_]\w*=.*|export( \w+)+)?$")
END = re.compile(
    r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)"
)


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name in TEXT_FILES or name.startswith(NEUTRAL):
        return ""
    if name.startswith("tests/"):
        return RUST
    if name.startswith("tools/gate.d/"):
        gate_part = ROOT / name
        return part_owner(gate_part.read_text()) if gate_part.is_file() else None
    matches = []
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = (
                rf"(docs/{stem}(?:[-/].+|\.md)|tools/{stem}(?:[-_/].+)|"
                rf"tools/(?:gen|check|test|build)_{stem}(?:[_.-].+)|"
                rf"tools/(?:language_gaps|lint)/(?:baseline\.d/)?{stem}(?:[./_-].+))"
            )
            if re.fullmatch(own, name):
                matches.append((len(stem), lang))
    if matches:
        return max(matches)[1]
    return "" if name.startswith("docs/") else None


def part_owner(text: str) -> str | None:
    """Return the single language named by every step of a changed gate part."""
    found = set()
    for line in text.splitlines():
        hit = STEP.match(line)
        if hit:
            found.add(step_language(hit[1]))
    if len(found) != 1:
        return None
    (only,) = found
    return only


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    if not changed:
        return None
    langs: set[str] = set()
    for name in changed:
        who = owner(name)
        if who is None:
            return None
        if who:
            langs.add(who)
    # Include consumers of the changed language, then all prerequisites transitively.
    for _ in NEEDS:
        langs.update(lang for lang, needed in NEEDS.items() if langs.intersection(needed))
    for _ in NEEDS:
        for lang in list(langs):
            langs.update(NEEDS.get(lang, ()))
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    found = [
        k
        for k, (words, _, _) in LANGUAGES.items()
        if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


@cache
def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Split a step from the trailing lines that only set names (they become a title-less part)."""
    rows = body.splitlines(keepends=True)

    def cut(at: int) -> tuple[str, str]:
        return "".join(rows[:at]), "".join(rows[at:])

    # Setup can include an if-block (for example an Ada PATH or Go cache probe).
    for at in range(2, len(rows)):
        before = rows[at - 1]
        blank_or_comment = not before.strip() or before.lstrip().startswith("#")
        starts_setup = re.match(r"(?:export )?[A-Za-z_]\w*=", rows[at])
        if not (blank_or_comment and starts_setup):
            continue
        head, tail = cut(at)
        sets_only = PATH.search(tail) or "()" in tail or assignments_only(tail)
        if sets_only and valid(head) and valid(tail):
            return [(title, head), ("", tail)]
    at = len(rows)
    while at > 1 and SETUP.match(rows[at - 1]):
        at -= 1
    head, tail = cut(at)
    if title and tail.strip() and valid(head) and valid(tail):
        return [(title, head), ("", tail)]
    return [(title, body)]


def assignments_only(text: str) -> bool:
    """Recognize setup assignments, including values quoted across several lines."""
    pending: list[str] = []
    for line in text.splitlines(keepends=True):
        if not pending and not SETUP.match(line):
            return False
        pending.append(line)
        if valid("".join(pending)):
            pending.clear()
    return not pending


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(
        r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE
    )
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    first_use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    if not first_use:
        return False
    reset = re.search(
        rf"(?:^|[;)])\s*(?:export\s+)?{name}(?:=|\s*\(\))", later, re.MULTILINE
    )
    return not (reset and reset.end() < first_use.start())


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    plain = {"release", "debug", "gate"}
    found = {m for m in re.findall(r"\btarget/([\w.-]+)", body) if m not in plain}
    found.update(re.findall(r"--target[ =]([\w.-]+)", body))
    return found


def step_language(title: str) -> str | None:
    """Return the language of a step title (the lint steps of this library name none)."""
    return language(title)


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts)
        if title
        and (
            step_language(title) not in {None, *langs}
            or (RUST not in langs and CORE.match(title))
            or TOGETHER.search(title)
        )
    }
    # The setup lines before a step belong to it.
    out |= {i for i, (title, _) in enumerate(parts) if i and not title and i + 1 in out}
    # A program of a later step can need a change of PATH, and no text shows that.
    # A step of one language sets a PATH for its own tools only.
    out -= {
        i
        for i in out
        if PATH.search(parts[i][1]) and not step_language(parts[i][0])
    }
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(
            body for k, (_, body) in enumerate(parts) if k > i and k not in out
        )
        body = parts[i][1]
        built = set(re.findall(r"(?:--target[ =]|mkdir -p target/)([\w.-]+)", body))
        shared = built & folders(later)
        if i in out and (shared or any(uses(later, name) for name in names(body))):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    # This lint runner already accepts a list of languages; avoid its --all mode in reviews.
    lint_langs = " ".join(sorted(langs - {RUST}))
    short = short.replace(
        "sh tools/lint.sh --all",
        f"sh tools/lint.sh {lint_langs}" if lint_langs else ":",
    )
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


def scoped_gate(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Scope the main gate and each sourced part without changing the merge gate."""
    short, left_out = shorten(text, langs)
    loop_re = re.compile(
        r"^for part in tools/gate\.d/\[0-9\]\[0-9\]-\*\.sh; do\n.*?^done$",
        re.MULTILINE | re.DOTALL,
    )
    if not loop_re.search(short):
        msg = "gate part loop is not recognized"
        raise ValueError(msg)
    inline = ""
    for path in sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh")):
        body, skipped = shorten(path.read_text(), langs)
        inline += f"(\n:\n{body}\n)\n"
        left_out += skipped
    return loop_re.sub(lambda _: inline, short), left_out


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program,
        *args,
        cwd=ROOT,
        stdin=pipe,
        stdout=pipe,
        stderr=asyncio.subprocess.DEVNULL,
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


@cache
def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def test_steps(text: str) -> list[str]:
    """Check actual and synthetic scoped steps, including tests-only changes."""
    problems: list[str] = []
    # Given a small gate, when it is scoped, then only selected language steps,
    # their setup dependencies, and repository checks survive, including the final step.
    sample = (
        '#!/bin/bash\nstep "repository check"\ntrue\n'
        'step "cargo test (library)"\ntrue\n'
        'step "Go: tests"\ntrue\n'
        'step "Lint: tables"\ntrue\n'
        'step "Perl: tests"\ntrue\n'
        'step "repository pages"\ntrue\n'
        'step "Swift: final step"\ntrue\n'
    )
    for langs in ({"perl"}, {RUST}, set()):
        short, skipped = shorten(sample, langs)
        expected = {"Go: tests", "Swift: final step"}
        if "perl" not in langs:
            expected.add("Perl: tests")
        if RUST not in langs:
            expected.add("cargo test (library)")
        if set(skipped) != expected or not valid(short):
            problems.append(f"synthetic gate {langs}: wrong steps: {skipped}")
    for langs in ({RUST}, set()):
        short, skipped = scoped_gate(text, langs)
        if not valid(short) or any(step_language(t) for t, _ in sections(short)):
            problems.append(f"{langs}: unrelated language step retained")
        if RUST in langs and "cargo test" in skipped:
            problems.append("tests-only change omitted Rust tests")
    return problems


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    gate_text = GATE.read_text()
    text = gate_text
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
            (["tests/gate_scope.rs"], {RUST}),
            (["tests/fixtures/example.csv"], {RUST}),
            (["tests/gate_scope.rs", "perl/a.pm"], {RUST, "perl"}),
            (["src/si.rs"], None),
            (["capi/src/lib.rs"], None),
            (["unknown.file"], None),
            (["perl/a.pm", "unknown.file"], None),
            (["README.md", "AGENTS.md", "docs/guide.md"], set()),
            (["docs/perl.md"], {"perl"}),
            (["docs/python-release.md"], {"python"}),
            (["tools/gen_perl.py"], {"perl"}),
            (["tools/gen_python_forms.py"], {"python"}),
            (["tools/wasm-replay/smoke.mjs"], {"wasm", "excel", "sheets", "xll"}),
            (["docs/excel-xll.md"], {"xll", "excel", "wasm"}),
            (["tools/gen_excel_xll.py"], {"xll", "excel", "wasm"}),
            (["tools/language_gaps/perl.txt"], {"perl"}),
            (["tools/lint/perl.toml"], {"perl"}),
            (["tools/lint/baseline.d/perl-forms.txt"], {"perl"}),
            (["tools/lint/ruff.toml"], None),
            (["tools/gate.d/96-plain-words.sh"], None),
            (["tools/gate.d/99-missing.sh"], None),
            (["tools/gate.sh"], None),
            (["tools/exact_scope.txt"], None),
            (["tools/gen_capi.py"], None),
            (["excel/src/functions.ts"], {"excel", "wasm", "xll"}),
            (["kotlin/src/test.kt"], {"kotlin", "java"}),
            (["vb/test.vb"], {"vb", "csharp"}),
        )
        if kept(files) != want
    ]
    for body, want in (
        ('step "Go: test"\ntrue\n', "go"),
        ('step "Go: build"\ntrue\nstep "Go: test"\ntrue\n', "go"),
        ('step "unnamed check"\ntrue\n', None),
        ('step "Go: test"\ntrue\nstep "Python: test"\ntrue\n', None),
        ("# no step title\ntrue\n", None),
    ):
        if part_owner(body) != want:
            errors.append(f"gate part {body!r}: wrong owner")
    for lang in LANGUAGES:
        selected = kept([LANGUAGES[lang][1][0] + "file"]) or set()
        short, left_out = scoped_gate(text, selected)
        if any(step_language(t) not in {None, *selected} for t, _ in sections(short)):
            errors.append(f"{lang}: unrelated language step retained")
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) == lang for title in left_out):
            errors.append(f"{lang}: its own step is left out")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    errors.extend(test_steps(text))
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate to the file named on the command line."""
    args = sys.argv[1:]
    if args == ["--self-test"]:
        return self_test()
    base = os.environ.get("SKYBUILD_REVIEW_BASE", "")
    try:
        wanted = kept(changed_files(base))
        if wanted is None or len(args) != 1:
            return WHOLE
        short, left_out = scoped_gate(GATE.read_text(), wanted)
    except (OSError, ValueError):
        return WHOLE
    if not (left_out and valid(short)):
        return WHOLE
    Path(args[0]).write_text(short)
    for title in left_out:
        print(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', title)[:70]} skipped 0")
    return 0


if __name__ == "__main__":
    sys.exit(main())
