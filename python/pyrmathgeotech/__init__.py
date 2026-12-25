"""Python interface of ricemath-geotech."""
from __future__ import annotations

from .enums import Shape
from .errors import CalculationError, ConfigError, RicemathError, from_status
from .functions import *  # noqa: F401,F403  (generated wrappers; see functions.__all__)
from .functions import __all__ as _generated
from .functions import calibrations
from .manual import (Bearing, BishopOutcome, EquivalentPermeabilityResult, LateralForce, Slice,
                     StressProfile, WallForce, WallStability, bishop_simplified_slices,
                     circle_slices, equivalent_permeability, fellenius_slices,
                     layered_vertical_stress, magnitude_scaling_factor_set, pile_total_capacity,
                     rankine_lateral_force, retaining_wall_stability, terzaghi_bearing_capacity)
from .settings import Settings, Value, load_env_file, settings
from .uncertain import Uncertain, Warning_, WarningKind

__all__ = [*_generated, "Bearing", "BishopOutcome", "CalculationError", "ConfigError",
           "EquivalentPermeabilityResult", "LateralForce", "RicemathError", "Settings", "Shape",
           "Slice", "StressProfile", "Uncertain", "Value", "WallForce", "WallStability",
           "Warning_", "WarningKind", "bishop_simplified_slices", "circle_slices", "from_status",
           "equivalent_permeability", "fellenius_slices", "layered_vertical_stress",
           "load_env_file", "magnitude_scaling_factor_set", "pile_total_capacity",
           "rankine_lateral_force", "retaining_wall_stability", "settings",
           "terzaghi_bearing_capacity"]
__version__ = "0.1.0"
