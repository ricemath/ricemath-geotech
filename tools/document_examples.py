"""Run the paired Rust and Python examples on the worked examples page."""

import contextlib
import io
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/pages/examples.md"
BLOCKS = re.compile(r"```(rust|python|output)\n(.*?)```", re.DOTALL)


def run_command(args: list[str]) -> tuple[int, str, str]:
    """Run a fixed tool command and capture its output without a shell."""
    with tempfile.TemporaryFile() as stdout_file, tempfile.TemporaryFile() as stderr_file:
        actions = [
            (os.POSIX_SPAWN_DUP2, stdout_file.fileno(), 1),
            (os.POSIX_SPAWN_DUP2, stderr_file.fileno(), 2),
        ]
        pid = os.posix_spawnp(args[0], args, os.environ.copy(), file_actions=actions)
        _, status = os.waitpid(pid, 0)
        stdout_file.seek(0)
        stderr_file.seek(0)
        stdout = stdout_file.read().decode("utf-8")
        stderr = stderr_file.read().decode("utf-8")
    return os.waitstatus_to_exitcode(status), stdout, stderr


def examples(text: str) -> list[tuple[str, str, str, str]]:
    """Return Rust, Python and expected output for each example group."""
    blocks = BLOCKS.findall(text)
    out = []
    cursor = 0
    while cursor < len(blocks):
        if cursor + 2 >= len(blocks):
            message = "each example needs Rust, Python and output blocks"
            raise ValueError(message)
        kinds = tuple(block[0] for block in blocks[cursor : cursor + 3])
        if kinds != ("rust", "python", "output"):
            message = f"unexpected example block sequence: {kinds}"
            raise ValueError(message)
        out.append(
            (
                blocks[cursor][1],
                blocks[cursor + 1][1],
                blocks[cursor + 2][1].strip(),
                str(cursor),
            )
        )
        cursor += 3
    return out


def check(text: str) -> int:
    """Run every paired example and compare both outputs."""
    sys.path.insert(0, str(ROOT / "python"))
    os.environ.pop("RICEMATH_CONFIG", None)
    count = 0
    with tempfile.TemporaryDirectory() as raw:
        temp = Path(raw)
        (temp / "src").mkdir()
        (temp / "Cargo.toml").write_text(
            '[package]\nname = "worked_examples_check"\nversion = "0.1.0"\nedition = "2024"\n'
            f'\n[dependencies]\nricemath-geotech = {{ path = "{ROOT}" }}\n',
            encoding="utf-8",
        )
        (temp / "src/main.rs").write_text("fn main() {}\n", encoding="utf-8")
        lock_args = [
            "nice", "-n", "10", "cargo", "generate-lockfile", "--offline",
            "--manifest-path", str(temp / "Cargo.toml"),
        ]
        lock_code, _, lock_stderr = run_command(lock_args)
        if lock_code != 0:
            message = f"cannot lock the worked examples project:\n{lock_stderr}"
            raise RuntimeError(message)
        for rust, python, expected, label in examples(text):
            (temp / "src/main.rs").write_text(f"fn main() {{\n{rust}\n}}\n", encoding="utf-8")
            run_args = [
                "nice", "-n", "10", "cargo", "run", "--offline", "--locked",
                "-j", "2", "--quiet", "--manifest-path", str(temp / "Cargo.toml"),
            ]
            rust_code, rust_stdout, rust_stderr = run_command(run_args)
            if rust_code != 0:
                message = f"Rust example {label} failed:\n{rust_stderr}"
                raise RuntimeError(message)
            namespace: dict[str, object] = {}
            buffer = io.StringIO()
            with contextlib.redirect_stdout(buffer):
                exec(compile(python, f"worked example {label}", "exec"), namespace)  # noqa: S102
            actuals = (
                ("Rust", rust_stdout.strip()),
                ("Python", buffer.getvalue().strip()),
            )
            for kind, actual in actuals:
                if actual != expected:
                    message = f"{kind} example {label} prints {actual!r}; expected {expected!r}"
                    raise ValueError(message)
            count += 1
    return count


def main() -> None:
    """Check the page examples or prove a changed printed result fails."""
    text = PAGE.read_text(encoding="utf-8")
    if "--self-test" in sys.argv:
        try:
            check(text.replace("20226.2 N/m^3", "20226.3 N/m^3", 1))
        except ValueError as error:
            if "expected" in str(error):
                print("document_examples self-test: wrong output rejected")
                return
            raise
        message = "document_examples self-test: wrong output was accepted"
        raise SystemExit(message)
    count = check(text)
    print(f"document examples: {count} groups run and match")


if __name__ == "__main__":
    main()
