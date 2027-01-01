"""The `_batch` functions: columns in, `array.array('d')` out.

A column is a list, an `array.array` or any object with the buffer protocol (a NumPy array works;
NumPy is no dependency of this package).
"""
from __future__ import annotations

import ctypes
from array import array
from collections.abc import Callable
from typing import Any, cast

from . import _native as _n
from .errors import from_status
from .settings import Settings
from .settings import settings as _default

_D = ctypes.c_double
_DP = ctypes.POINTER(_D)

# name -> (argument names, takes settings). The same list as the `_batch` functions of the C header.
_BATCH: dict[str, tuple[tuple[str, ...], bool]] = {
    "void_ratio_from_porosity": (("porosity",), False),
    "effective_vertical_stress": (("total_stress", "pore_pressure"), False),
    "darcy_velocity": (("permeability", "gradient"), False),
    "critical_hydraulic_gradient": (("specific_gravity", "void_ratio"), False),
    "unit_weight_dry": (("specific_gravity", "void_ratio"), True),
    "unit_weight_saturated": (("specific_gravity", "void_ratio"), True),
    "mohr_coulomb_shear_strength": (("cohesion", "effective_stress", "friction_angle"), False),
}


def to_array(name: str, column: object) -> array[float]:
    """A column as `array.array('d')`. An array of doubles is used as it is, other input is copied."""
    if isinstance(column, array) and column.typecode == "d":
        return column
    if isinstance(column, (list, tuple)):
        try:
            return array("d", column)
        except TypeError as e:
            raise TypeError(f"column {name}: numbers are needed ({e})") from e
    try:
        view = memoryview(cast(Any, column))  # Any: the buffer protocol has no static type before Python 3.12
    except TypeError as e:
        raise TypeError(f"column {name}: a list or an object with the buffer protocol is needed, "
                        f"not {type(column).__name__}") from e
    if view.ndim != 1:
        raise ValueError(f"column {name}: one dimension is needed, not {view.ndim}")
    return array("d", view.tolist())


def _make(base: str, names: tuple[str, ...], with_settings: bool) -> Callable[..., array[float]]:
    def fn(*columns: object, settings: Settings | None = None) -> array[float]:
        if len(columns) != len(names):
            raise TypeError(f"{base}_batch takes {len(names)} columns ({', '.join(names)}), "
                            f"not {len(columns)}")
        arrays = list(map(to_array, names, columns))
        size = len(arrays[0])
        if any(len(a) != size for a in arrays):
            raise ValueError(f"{base}_batch: the columns have different lengths: "
                             + ", ".join(f"{n}={len(a)}" for n, a in zip(names, arrays)))
        out = array("d", bytes(8 * size))
        if size == 0:
            return out
        sym = getattr(_n.lib, f"rm_geotech_{base}_batch")
        types = ([ctypes.c_void_p] if with_settings else []) + [_DP] * len(arrays) + [
            ctypes.c_size_t, _DP, ctypes.POINTER(ctypes.c_size_t), ctypes.POINTER(_n.Detail)]
        sym.argtypes, sym.restype = types, ctypes.c_int32
        ptrs = [(_D * size).from_buffer(a) for a in arrays]
        bad, d = ctypes.c_size_t(), _n.Detail()
        lead = [(settings if settings is not None else _default)._ptr] if with_settings else []
        status = sym(*lead, *ptrs, size, (_D * size).from_buffer(out), ctypes.byref(bad), d)
        if status != 0:
            err = from_status(status, d)
            err.index = bad.value  # noqa: V101
            err.args = (f"{err} (element {bad.value})",)
            raise err
        return out

    fn.__name__ = f"{base}_batch"
    fn.__doc__ = (f"`{base}` for whole columns ({', '.join(names)}); gives `array.array('d')`.\n\n" "    A column is a list, an `array.array` or any buffer object. On an invalid element the\n" "    error has the attribute `index`.")  # noqa: V101
    return fn


__all__ = [
    "critical_hydraulic_gradient_batch",
    "darcy_velocity_batch",
    "effective_vertical_stress_batch",
    "mohr_coulomb_shear_strength_batch",
    "unit_weight_dry_batch",
    "unit_weight_saturated_batch",
    "void_ratio_from_porosity_batch",
]
assert __all__ == [f"{_b}_batch" for _b in sorted(_BATCH)]
critical_hydraulic_gradient_batch: Callable[..., array[float]] = _make("critical_hydraulic_gradient", *_BATCH["critical_hydraulic_gradient"])
darcy_velocity_batch: Callable[..., array[float]] = _make("darcy_velocity", *_BATCH["darcy_velocity"])
effective_vertical_stress_batch: Callable[..., array[float]] = _make("effective_vertical_stress", *_BATCH["effective_vertical_stress"])
mohr_coulomb_shear_strength_batch: Callable[..., array[float]] = _make("mohr_coulomb_shear_strength", *_BATCH["mohr_coulomb_shear_strength"])
unit_weight_dry_batch: Callable[..., array[float]] = _make("unit_weight_dry", *_BATCH["unit_weight_dry"])
unit_weight_saturated_batch: Callable[..., array[float]] = _make("unit_weight_saturated", *_BATCH["unit_weight_saturated"])
void_ratio_from_porosity_batch: Callable[..., array[float]] = _make("void_ratio_from_porosity", *_BATCH["void_ratio_from_porosity"])
