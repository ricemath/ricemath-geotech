"""Compile and run each complete C program of docs/c-api.md; compare its output with the next block.

Usage: check_c_page.py LIBRARY.a
A complete program is a ```c block with `int main`; the block after it is its output.
"""

import asyncio
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"```(\w*)\n(.*?)```", re.DOTALL)
FLAGS = ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"]


def programs(text: str) -> list[tuple[str, str]]:
    """Return each complete program with the text of the block that follows it."""
    blocks = BLOCK.findall(text)
    return [
        (code, blocks[i + 1][1] if i + 1 < len(blocks) else "")
        for i, (kind, code) in enumerate(blocks)
        if kind == "c" and "int main" in code
    ]


def execute(command: list[str]) -> str:
    """Run a program, return its output and fail when its status is not 0."""

    async def go() -> str:
        pipe = asyncio.subprocess.PIPE
        child = await asyncio.create_subprocess_exec(*command, stdout=pipe)
        out, _ = await child.communicate()
        if child.returncode:
            sys.exit(f"{command[0]} exit status {child.returncode}")
        return out.decode()

    return asyncio.run(go())


def run(code: str, library: str, folder: Path) -> str:
    """Compile a program, link it with the C library and return its output."""
    source, binary = folder / "page.c", folder / "page"
    source.write_text(code, encoding="utf-8")
    command = ["cc", *FLAGS, f"-I{ROOT / 'capi/include'}", str(source), library]
    command += ["-lpthread", "-ldl", "-lm", "-o", str(binary)]
    execute(command)
    return execute([str(binary)])


def main() -> None:
    """Check each program of the page."""
    found = programs((ROOT / "docs/c-api.md").read_text(encoding="utf-8"))
    if not found:
        sys.exit("docs/c-api.md has no complete C program")
    with tempfile.TemporaryDirectory() as tmp:
        for number, (code, expected) in enumerate(found, 1):
            if run(code, sys.argv[1], Path(tmp)) != expected:
                sys.exit(f"docs/c-api.md: the output of program {number} differs from its block")
    print(f"docs/c-api.md: {len(found)} programs good")


if __name__ == "__main__":
    main()
