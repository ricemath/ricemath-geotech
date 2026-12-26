"""The user page python/README.md: write its function list, or check it and run its examples.

Usage: python_readme.py [--write | --check]
The page has the mark `<!-- user-page -->`. The text between `<!-- functions -->` and
`<!-- /functions -->` is generated from the package and spec/functions/*.yaml (name, arguments, units).
A fenced block ```python is run; the block ```output that follows it must equal what it prints.
The C library must be built (cargo build -p ricemath-geotech-capi).
"""
import contextlib
import inspect
import io
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "python" / "README.md"
SKIP = {"from_status", "load_env_file", "calibrations", "magnitude_scaling_factor_set"}
START, END = "<!-- functions -->", "<!-- /functions -->"


def units_of(name):
    path = ROOT / "spec" / "functions" / f"{name}.yaml"
    if path.is_file():
        m = re.search(r'^units: "?(.*?)"?$', path.read_text(encoding="utf-8"), re.MULTILINE)
        if m:
            return m.group(1)
    return "see the docstring"


def function_list():
    sys.path.insert(0, str(ROOT / "python"))
    import pyrmathgeotech as g  # pyright: ignore[reportMissingImports]

    rows = ["| Function | Arguments (SI) | Result unit |", "| --- | --- | --- |"]
    for name in sorted(g.__all__):
        obj = getattr(g, name)
        if not inspect.isfunction(obj) or name in SKIP or name.endswith("_batch"):
            continue
        args = [p for p in inspect.signature(obj).parameters if p not in ("settings", "correlation")]
        rows.append(f"| `{name}` | {', '.join(args)} | {units_of(name)} |")
    batch = sorted(n for n in g.__all__ if n.endswith("_batch"))
    rows += ["", "Batch forms (columns in, `array.array` out): " + ", ".join(f"`{n}`" for n in batch) + "."]
    return "\n".join(rows)


def render(text):
    a, b = text.index(START) + len(START), text.index(END)
    return text[:a] + "\n" + function_list() + "\n" + text[b:]


def run_examples(text):
    sys.path.insert(0, str(ROOT / "python"))
    os.environ.pop("RICEMATH_CONFIG", None)
    blocks = re.findall(r"```(python|output)\n(.*?)```", text, re.DOTALL)
    names, count = {}, 0
    cwd = Path.cwd()
    with tempfile.TemporaryDirectory() as tmp:
        os.chdir(tmp)  # the examples write ricemath.yml here
        try:
            for i, (kind, body) in enumerate(blocks):
                if kind != "python":
                    continue
                buf = io.StringIO()
                with contextlib.redirect_stdout(buf):
                    exec(compile(body, f"README block {i}", "exec"), names)  # noqa: S102  the examples of the page
                want = blocks[i + 1][1] if i + 1 < len(blocks) and blocks[i + 1][0] == "output" else None
                if want is not None and buf.getvalue().strip() != want.strip():
                    sys.exit(f"python_readme: example {i} prints\n{buf.getvalue()}but the page has\n{want}")
                count += 1
        finally:
            os.chdir(cwd)
    return count


def main():
    text = PAGE.read_text(encoding="utf-8")
    if "<!-- user-page -->" not in text:
        sys.exit("python_readme: the mark <!-- user-page --> is missing")
    if "--write" in sys.argv:
        PAGE.write_text(render(text), encoding="utf-8")
        print("written", PAGE)
        return
    if render(text) != text:
        sys.exit("python_readme: the function list is not current; run tools/python_readme.py --write")
    print(f"python_readme: function list current, {run_examples(text)} examples run and match")


if __name__ == "__main__":
    main()
