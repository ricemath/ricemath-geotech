"""The uncertain number and its warning. An uncertain argument gives an uncertain result."""
from __future__ import annotations

import enum
from dataclasses import dataclass


class WarningKind(enum.Enum):
    """The warning of an uncertain result (`RM_GEOTECH_WARN_*`)."""

    NEAR_LIMIT = 1  # noqa: V107
    OUTSIDE_CALIBRATION = 2  # noqa: V107


@dataclass(frozen=True)
class Warning_:
    """A warning of a result: its kind and the name of the argument that caused it."""

    kind: WarningKind
    input: str  # noqa: V107


@dataclass(frozen=True)
class Uncertain:
    """A value with its standard deviation. `warning` is None when there is none; `gradient`
    is set by a call with `correlation=`."""

    value: float
    std_dev: float = 0.0
    warning: Warning_ | None = None  # noqa: V107
    gradient: tuple[float, ...] | None = None

    def __float__(self) -> float:
        return self.value
