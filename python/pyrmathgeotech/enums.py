"""Enums of the arguments (the integer codes of the C header)."""
from __future__ import annotations

import enum


class Shape(enum.IntEnum):
    """Footing shape of `terzaghi_bearing_capacity` (`RM_GEOTECH_SHAPE_*`)."""

    CONTINUOUS = 0
    SQUARE = 1  # noqa: V107
    CIRCULAR = 2  # noqa: V107
