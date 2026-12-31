"""Fail when the version of java/pom.xml differs from the version of Cargo.toml."""
import sys
import tempfile
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path


def versions(pom: Path, cargo: Path) -> tuple[str | None, str]:
    """Return the version of the POM file and the version of the Cargo file."""
    pom_version = ET.parse(pom).getroot().findtext("{*}version")
    cargo_version = tomllib.loads(cargo.read_text())["package"]["version"]
    return pom_version, cargo_version


def check(pom: Path, cargo: Path) -> str | None:
    """Return a message when the versions differ, else None."""
    pom_version, cargo_version = versions(pom, cargo)
    if pom_version != cargo_version:
        return f"java version: pom.xml has {pom_version}, Cargo.toml has {cargo_version}"
    return None


def self_test() -> None:
    """A pom file with another version must fail."""
    with tempfile.TemporaryDirectory() as tmp:
        pom = Path(tmp) / "pom.xml"
        cargo = Path(tmp) / "Cargo.toml"
        cargo.write_text('[package]\nname = "x"\nversion = "1.2.3"\n')
        text = '<project xmlns="http://maven.apache.org/POM/4.0.0"><version>{}</version></project>'
        pom.write_text(text.format("1.2.3"))
        if check(pom, cargo) is not None:
            sys.exit("java version self-test: equal versions were rejected")
        pom.write_text(text.format("1.2.4"))
        if check(pom, cargo) is None:
            sys.exit("java version self-test: different versions were accepted")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        message = check(Path("java/pom.xml"), Path("Cargo.toml"))
        if message:
            sys.exit(message)
        print("java version: pom.xml equals Cargo.toml")
