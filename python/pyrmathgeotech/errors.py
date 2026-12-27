"""Errors. Each class is also a `ValueError`; the fields are kind, line, key and reason."""
from __future__ import annotations

from typing import Protocol


class _DetailLike(Protocol):
    """The fields of the C `Detail` structure that `from_status` reads."""

    argument: bytes
    reason: bytes
    line: int

KINDS = {
    1: "NullPointer", 3: "OutOfRange", 4: "NotFinite", 5: "BadStdDev", 6: "BadCorrelation",
    7: "Unavailable", 8: "BadUtf8", 10: "BufferTooSmall", 11: "BadIndex", 12: "Length",
    32: "UnknownKey", 33: "UnknownSet", 34: "BadNumber", 35: "OutOfRange",
    36: "NegativeStdDev", 37: "BadSyntax", 38: "TooDeep", 39: "DuplicateKey",
    40: "DuplicateSection", 41: "NotSupported",
}


class RicemathError(ValueError):
    """Base class of the errors of this package."""

    index: int = -1  # noqa: V107
    kind: str
    line: int
    key: str
    reason: str
    source: str

    def __init__(self, kind: str, line: int = 0, key: str = "", reason: str = "",
                 source: str = "") -> None:
        self.kind, self.line, self.key, self.reason, self.source = kind, line, key, reason, source
        where = f"{source}: " if source else ""
        at = f"line {line}: " if line else ""
        super().__init__(f"{where}{at}{kind}" + (f" ({key})" if key else "")
                         + (f": {reason}" if reason else ""))


class ConfigError(RicemathError):
    """A wrong settings text, key or value."""


class CalculationError(RicemathError):
    """An invalid input of a function."""


def from_status(status: int, detail: _DetailLike, source: str = "", key: str = "") -> RicemathError:
    kind = KINDS.get(status, f"Status{status}")
    cls = ConfigError if status >= 32 else CalculationError
    arg = detail.argument.decode("utf-8", "replace")
    return cls(kind, detail.line, key or arg, detail.reason.decode("utf-8", "replace"), source)
