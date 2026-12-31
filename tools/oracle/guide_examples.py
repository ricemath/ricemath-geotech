"""Generate guide examples from the existing oracle tables, without typed fixtures.

Run with --write to replace marked blocks, or with --check to verify them.
The tables are produced by soil.py, wall.py and settlement.py in this folder.
"""

from __future__ import annotations

import argparse
import csv
import re
import sys
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REGION = re.compile(r"(<!-- example: (\w+)\.(\w+) ([^\n]+) -->\n).*?(<!-- /example -->)",
                    re.DOTALL)


def example(module: str, name: str, unit: str) -> str:
    """Render matching complete programs and oracle output for one function."""
    with (ROOT / "tests/data" / f"{module}.tsv").open(encoding="utf-8") as handle:
        row = next(r for r in csv.DictReader(handle, delimiter="\t") if r["name"] == name)
    args = ", ".join(repr(float(v)) for v in row["inputs"].split(";"))
    output = f"{Decimal(row['value']):.6f} {unit}"
    return (
        "```rust\n"
        f"use ricemath_geotech::{module}::{name};\n\n"
        "fn main() -> Result<(), ricemath_geotech::Error> {\n"
        "    // Inputs use the SI units in the table below.\n"
        f"    let result = {name}({args})?;\n"
        f'    println!("{{result:.6}} {unit}");\n'
        "    Ok(())\n}\n```\n"
        f"```output\n{output}\n```\n\n"
        "```python\nimport pyrmathgeotech as g\n\n"
        "# Inputs use the SI units in the table below.\n"
        f"result = g.{name}({args})\n"
        f'print(f"{{result:.6f}} {unit}")\n```\n'
        f"```output\n{output}\n```\n"
    )


def main() -> None:
    """Update or verify generated guide regions."""
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--check", action="store_true")
    args = parser.parse_args()
    count = 0
    for path in sorted((ROOT / "docs/guide").glob("*.md")):
        text = path.read_text(encoding="utf-8")
        rendered = REGION.sub(lambda m: m[1] + example(m[2], m[3], m[4]) + m[5], text)
        if args.write:
            path.write_text(rendered, encoding="utf-8")
        elif text != rendered:
            sys.exit(f"{path.name}: regenerate with tools/oracle/guide_examples.py --write")
        count += len(REGION.findall(text))
    print(f"guide oracle examples: {count} current")


if __name__ == "__main__":
    main()
