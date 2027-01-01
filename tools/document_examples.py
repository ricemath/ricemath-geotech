"""Run guide blocks and compare their output, as for the Python user page.

Build the Rust crate and C library first. Each Rust or Python block must be
followed by an output block. Rust blocks are complete programs. Python blocks
run in fresh interpreters with default settings, without user configuration.
"""

from __future__ import annotations

import argparse
import asyncio
import os
import re
import runpy
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FENCES = re.compile(r"^```([^\n]*)\n(.*?)^```\s*$", re.MULTILINE | re.DOTALL)
LINKS = re.compile(r"\[[^\]]+\]\(([^)#]+)(?:#[^)]*)?\)")


def guide_pages(folder: Path) -> list[Path]:
    """Require an index, complete guide sections and working local links."""
    index = folder / "index.md"
    text = index.read_text(encoding="utf-8")
    pages = sorted(p for p in folder.glob("*.md") if p != index)
    if not 4 <= len(pages) <= 8 or "## Which function do I need?" not in text:
        sys.exit("guides: index needs four to eight guides and the function finder")
    for page in pages:
        if page.name not in LINKS.findall(text):
            sys.exit(f"guides: index does not link to {page.name}")
        body = page.read_text(encoding="utf-8")
        for section in ("# ", "## Inputs", "## Errors", "## Pitfalls", "## Related"):
            if section not in body:
                sys.exit(f"{page.name}: missing {section}")
    for page in (index, *pages):
        for link in LINKS.findall(page.read_text(encoding="utf-8")):
            if "://" not in link and not (page.parent / link).is_file():
                sys.exit(f"{page.name}: broken link {link}")
    return pages


def examples(page: Path) -> list[tuple[str, str, str]]:
    """Require a displayed result after every supported code block."""
    blocks = FENCES.findall(page.read_text(encoding="utf-8"))
    if page.name == "numbers-with-an-uncertainty.md":
        checker = runpy.run_path(str(ROOT / "tools/uncertainty_examples.py"))
        return [item for item in checker["examples"](page.read_text(encoding="utf-8"))
                if item[0] in ("rust", "python")]
    result = []
    for pos, (kind, body) in enumerate(blocks):
        if kind == "output":
            if pos == 0 or blocks[pos - 1][0] not in ("rust", "python"):
                sys.exit(f"{page.name}: output has no example")
            continue
        if kind not in ("rust", "python"):
            sys.exit(f"{page.name}: unsupported code block {kind}")
        if pos + 1 == len(blocks) or blocks[pos + 1][0] != "output":
            sys.exit(f"{page.name}: {kind} block needs output")
        result.append((kind, body, blocks[pos + 1][1]))
    if {kind for kind, _, _ in result} != {"rust", "python"}:
        sys.exit(f"{page.name}: needs Rust and Python examples")
    return result


async def run(command: list[str], env: dict[str, str], cwd: Path) -> str:
    """Run a bounded example or compiler and report failures."""
    process = await asyncio.create_subprocess_exec(
        *command, cwd=cwd, env=env,
        stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=30)
    except TimeoutError:
        process.kill()
        await process.wait()
        sys.exit("guides: example or compiler exceeded 30 seconds")
    if process.returncode:
        sys.exit(stdout.decode() + stderr.decode())
    return stdout.decode().strip()


def rust_library() -> Path:
    """Find the crate built by cargo, including a configured target directory."""
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    libraries = list(target.glob("debug/**/libricemath_geotech*.rlib"))
    libraries = [p for p in libraries if p.name.startswith("libricemath_geotech-")
                 or p.name == "libricemath_geotech.rlib"]
    if not libraries:
        sys.exit("guides: build ricemath-geotech before running Rust examples")
    return max(libraries, key=lambda p: p.stat().st_mtime)


def check_pages(pages: list[Path], *, rust_only: bool) -> int:
    """Run each complete example and reject a changed displayed result."""
    library = rust_library()
    compiler = shutil.which("rustc")
    if compiler is None:
        sys.exit("guides: rustc is required")
    env = {k: v for k, v in os.environ.items() if not k.startswith("RICEMATH_")}
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    dependencies = sorted({p.parent for p in target.glob("debug/**/*.rlib")})
    search = [arg for folder in dependencies for arg in ("-L", f"dependency={folder}")]
    count = 0
    with tempfile.TemporaryDirectory(prefix="geotech-examples-") as work:
        cwd = Path(work)
        for page in pages:
            for kind, body, expected in examples(page):
                if kind == "rust":
                    source = cwd / "example.rs"
                    source.write_text(body, encoding="utf-8")
                    binary = cwd / "example"
                    asyncio.run(run([compiler, "--edition=2024", str(source), "--extern",
                                     f"ricemath_geotech={library}", *search,
                                     "-o", str(binary)], env, ROOT))
                    actual = asyncio.run(run([str(binary)], env, cwd))
                elif rust_only:
                    continue
                else:
                    prefix = f"import sys\nsys.path.insert(0, {str(ROOT / 'python')!r})\n"
                    actual = asyncio.run(run([sys.executable, "-I", "-c", prefix + body],
                                             env, cwd))
                if actual != expected.strip():
                    sys.exit(f"{page.name}: {kind} output mismatch\n"
                             f"actual: {actual}\nexpected: {expected.strip()}")
                count += 1
    return count


def main() -> None:
    """Check guide navigation and all displayed examples."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust-only", action="store_true")
    parser.add_argument("--guide-dir", type=Path, default=ROOT / "docs/guide")
    args = parser.parse_args()
    pages = guide_pages(args.guide_dir)
    count = check_pages(pages, rust_only=args.rust_only)
    print(f"guides: {len(pages)}, {count} examples run and match")


if __name__ == "__main__":
    main()
