"""Python interface of ricemath-geotech."""
from __future__ import annotations

import ctypes

from . import _native as _n
from .errors import CalculationError, ConfigError, RicemathError, from_status
from .settings import Settings, Value, load_env_file, settings

__all__ = ["Settings", "Value", "settings", "load_env_file", "unit_weight_dry",
           "RicemathError", "ConfigError", "CalculationError"]
__version__ = "0.1.0"


def unit_weight_dry(specific_gravity: float, void_ratio: float,
                    settings: Settings | None = None) -> float:
    """Dry unit weight, N/m3. `settings=` is used for this call only; the default is the
    module-level object."""
    from . import settings as _mod  # the module-level Settings object
    s = settings if settings is not None else _mod
    out, d = ctypes.c_double(), _n.Detail()
    st = _n.lib.rm_geotech_unit_weight_dry_with(s._ptr, specific_gravity, void_ratio,
                                                ctypes.byref(out), d)
    if st != 0:
        raise from_status(st, d)
    return out.value
