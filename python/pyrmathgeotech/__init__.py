"""Python interface of ricemath-geotech."""
from __future__ import annotations

from . import batch, functions
from .batch import *
from .enums import Shape
from .errors import CalculationError, ConfigError, RicemathError, from_status
from .functions import *
from .manual import (
    Bearing,
    BishopOutcome,
    EquivalentPermeabilityResult,
    LateralForce,
    Slice,
    StressProfile,
    WallForce,
    WallStability,
    bishop_simplified_slices,
    circle_slices,
    equivalent_permeability,
    fellenius_slices,
    layered_vertical_stress,
    magnitude_scaling_factor_set,
    pile_total_capacity,
    rankine_lateral_force,
    retaining_wall_stability,
    terzaghi_bearing_capacity,
)
from .settings import Settings, Value, load_env_file, settings
from .uncertain import Uncertain, Warning_, WarningKind

__all__ = [
    "Bearing",
    "BishopOutcome",
    "CalculationError",
    "ConfigError",
    "EquivalentPermeabilityResult",
    "LateralForce",
    "RicemathError",
    "Settings",
    "Shape",
    "Slice",
    "StressProfile",
    "Uncertain",
    "Value",
    "WallForce",
    "WallStability",
    "WarningKind",
    "Warning_",
    "bishop_simplified_slices",
    "circle_slices",
    "equivalent_permeability",
    "fellenius_slices",
    "from_status",
    "layered_vertical_stress",
    "load_env_file",
    "magnitude_scaling_factor_set",
    "pile_total_capacity",
    "rankine_lateral_force",
    "retaining_wall_stability",
    "settings",
    "terzaghi_bearing_capacity",
]
__all__ += functions.__all__
__all__ += batch.__all__
__version__ = "0.1.0"
