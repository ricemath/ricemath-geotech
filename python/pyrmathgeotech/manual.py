"""Functions with an array, enum or text input. Written by hand: the generator (tools/gen_python.py)
wraps only the functions of plain numbers. The Rust function is the reference for each."""
from __future__ import annotations

import ctypes
from collections.abc import Sequence
from itertools import chain
from typing import Any, NamedTuple

from . import _native as _n
from ._call import UncertainC, _fn, to_uncertain
from .enums import Shape
from .errors import from_status
from .settings import Settings
from .settings import settings as _default
from .uncertain import Uncertain

_D, _DP, _P, _SZ = ctypes.c_double, ctypes.POINTER(ctypes.c_double), ctypes.c_void_p, ctypes.c_size_t
_DET = ctypes.POINTER(_n.Detail)


def _struct(fields: str, ints: str = "") -> Any:
    kinds = [(f, _D) for f in fields.split()] + [(f, ctypes.c_int32) for f in ints.split()]
    return type("S", (ctypes.Structure,), {"_fields_": kinds})


def _arr(name: str, xs: Sequence[float]):
    try:
        return (_D * len(xs))(*[x for x in xs])
    except (TypeError, ValueError):
        raise TypeError(f"argument {name}: a sequence of numbers is needed") from None


def _go(symbol: str, types: list, *args):
    d = _n.Detail()
    st = _fn(symbol, [*types, _DET])(*args, d)
    if st != 0:
        raise from_status(st, d)


class StressProfile(NamedTuple):
    total: float
    pore: float
    effective: float


class EquivalentPermeabilityResult(NamedTuple):
    along: float
    across: float


class LateralForce(NamedTuple):
    top_pressure: float
    bottom_pressure: float
    force_kept: float
    arm_kept: float | None
    force_cut: float
    arm_cut: float | None


class WallForce(NamedTuple):
    """A force on a wall (N/m) with its arms (m)."""

    vertical: float
    horizontal: float
    arm_x: float  # noqa: V107
    arm_y: float  # noqa: V107


class WallStability(NamedTuple):
    vertical: float
    horizontal: float
    resisting_moment: float
    overturning_moment: float
    overturning: float  # noqa: V107
    sliding: float  # noqa: V107
    eccentricity: float
    q_max: float  # noqa: V107
    q_min: float  # noqa: V107


class Bearing(NamedTuple):
    q_ult: float
    term_c: float  # noqa: V107
    term_q: float  # noqa: V107
    term_g: float  # noqa: V107
    nc: float
    nq: float
    ng: float
    pc: float
    pq: float
    pg: float


class Slice(NamedTuple):
    """One slice: weight N/m, width m, alpha and phi rad, u and c Pa."""

    weight: float  # noqa: V107
    width: float  # noqa: V107
    alpha: float
    u: float
    c: float
    phi: float


class BishopOutcome(NamedTuple):
    factor: float
    iterations: int
    converged: bool
    low_m_a: bool


_StressC = _struct("total pore effective")
_PermC = _struct("along across")
_WallForceC = _struct("vertical horizontal arm_x arm_y")
_WallStabC = _struct("vertical horizontal resisting_moment overturning_moment overturning sliding "
                     "eccentricity q_max q_min")
_BearingC = _struct("q_ult term_c term_q term_g nc nq ng pc pq pg")
_SliceC = _struct("weight width alpha u c phi")


class _LateralLayout(ctypes.Structure):
    _fields_ = [("top_pressure", _D), ("bottom_pressure", _D), ("force_kept", _D),
                ("has_arm_kept", ctypes.c_int32), ("arm_kept", _D), ("force_cut", _D),
                ("has_arm_cut", ctypes.c_int32), ("arm_cut", _D)]


class _BishopC(ctypes.Structure):
    _fields_ = [("factor", _D), ("iterations", ctypes.c_uint32), ("converged", ctypes.c_int32),
                ("low_m_a", ctypes.c_int32)]


def _slices(slices: Sequence[Slice]):
    arr = (_SliceC * len(slices))()
    for i, s in enumerate(slices):
        for field, v in zip(Slice._fields, s):
            setattr(arr[i], field, v)
    return arr


def layered_vertical_stress(thickness: Sequence[float], unit_weight: Sequence[float],
                            water_depth: float, z: float, *,
                            settings: Settings | None = None) -> StressProfile:
    """Total, pore and effective vertical stress (Pa) at depth `z` (m) in layers (`thickness` m,
    `unit_weight` N/m3) with the water table at `water_depth` m.
    Source: derived from the definition of stress; setting: unit_weight_water.
    Example: layered_vertical_stress([2.0], [18000.0], 1.0, 1.0)"""
    s = settings if settings is not None else _default
    t, g = _arr("thickness", thickness), _arr("unit_weight", unit_weight)
    out = _StressC()
    _go("layered_vertical_stress_with", [_P, _DP, _DP, _SZ, _D, _D, ctypes.POINTER(_StressC)],
        s._ptr, t, g, len(thickness), water_depth, z, ctypes.byref(out))
    return StressProfile(out.total, out.pore, out.effective)


def equivalent_permeability(thickness: Sequence[float], k: Sequence[float], *,
                            settings: Settings | None = None) -> EquivalentPermeabilityResult:
    """Permeability (m/s) along and across layers (`thickness` m, `k` m/s). `settings` is not used.
    Source: derived from Darcy's law for layers in parallel and in series.
    Example: equivalent_permeability([1.0, 1.0], [1e-5, 1e-7])"""
    out = _PermC()
    _go("equivalent_permeability", [_DP, _DP, _SZ, ctypes.POINTER(_PermC)],
        _arr("thickness", thickness), _arr("k", k), len(thickness), ctypes.byref(out))
    return EquivalentPermeabilityResult(out.along, out.across)


def rankine_lateral_force(k: float, gamma: float, h: float, c: float, surcharge: float,
                          active: bool, *, settings: Settings | None = None) -> LateralForce:
    """Rankine pressures (Pa) and forces (N/m) on a wall of height `h` (m); `active` False is passive.
    Source: derived from the Rankine pressure at depth.
    Example: rankine_lateral_force(0.33, 18000.0, 5.0, 0.0, 0.0, True)"""
    out = _LateralLayout()
    _go("rankine_lateral_force", [_D] * 5 + [ctypes.c_int32, ctypes.POINTER(_LateralLayout)],
        k, gamma, h, c, surcharge, 1 if active else 0, ctypes.byref(out))
    return LateralForce(out.top_pressure, out.bottom_pressure, out.force_kept,
                        out.arm_kept if out.has_arm_kept else None, out.force_cut,
                        out.arm_cut if out.has_arm_cut else None)


def retaining_wall_stability(forces: Sequence[WallForce], b: float, base_friction: float,
                             adhesion: float, passive: float, *,
                             settings: Settings | None = None) -> WallStability:
    """Overturning and sliding safety, eccentricity and base pressures of a wall of base width `b` (m)
    from forces (N/m) with arms (m). Source: derived from moment and force equilibrium.
    Example: retaining_wall_stability([WallForce(100.0, 0.0, 1.0, 0.0)], 2.0, 0.5, 0.0, 0.0)"""
    arr = (_WallForceC * len(forces))()
    for i, f in enumerate(forces):
        for field, v in zip(WallForce._fields, f):
            setattr(arr[i], field, v)
    out = _WallStabC()
    _go("retaining_wall_stability", [ctypes.POINTER(_WallForceC), _SZ, _D, _D, _D, _D,
                                     ctypes.POINTER(_WallStabC)],
        arr, len(forces), b, base_friction, adhesion, passive, ctypes.byref(out))
    return WallStability(*[getattr(out, n) for n in WallStability._fields])


def terzaghi_bearing_capacity(c: float | Uncertain, q: float | Uncertain,
                              gamma: float | Uncertain, b: float | Uncertain,
                              phi: float | Uncertain, shape: Shape = Shape.CONTINUOUS,
                              local_shear: bool = False, *, settings: Settings | None = None,
                              calibration: str | None = None,
                              correlation: Sequence[Sequence[float]] | None = None
                              ) -> Bearing | Uncertain:
    """Terzaghi bearing capacity (Pa) with the three terms and the factors. `shape` is a `Shape`;
    `calibration` is the key of a set of Table 5-2 (see `calibrations()`). An uncertain argument gives
    an `Uncertain` for q_ult; `correlation=` is the 5x5 matrix of (c, q, gamma, b, phi).
    Source: Terzaghi's bearing capacity equation; factors from the chosen set.
    Example: terzaghi_bearing_capacity(0.0, 18000.0, 18000.0, 2.0, 0.5235987755982988)"""
    s = settings if settings is not None else _default
    args = (c, q, gamma, b, phi)
    sh, ls = int(Shape(shape)), 1 if local_shear else 0
    if any(isinstance(a, Uncertain) for a in args):
        return _terzaghi_u(args, sh, ls, s, calibration, correlation)
    if correlation is not None:
        raise TypeError("correlation= needs at least one Uncertain argument")
    out = _BearingC()
    vals = [float(a) for a in args]
    if calibration is None:
        _go("terzaghi_bearing_capacity_with", [_P] + [_D] * 5 + [ctypes.c_int32] * 2
            + [ctypes.POINTER(_BearingC)], s._ptr, *vals, sh, ls, ctypes.byref(out))
    else:
        key = calibration.encode("utf-8")
        _go("terzaghi_bearing_capacity_table", [_P, ctypes.c_char_p, _SZ] + [_D] * 5
            + [ctypes.c_int32] * 2 + [ctypes.POINTER(_BearingC)],
            s._ptr, key, len(key), *vals, sh, ls, ctypes.byref(out))
    return Bearing(*[getattr(out, n) for n in Bearing._fields])


def _terzaghi_u(args, sh, ls, s, calibration, correlation):
    if calibration is not None:
        raise TypeError("a calibration set has no uncertain form; give plain numbers")
    ms = [a if isinstance(a, Uncertain) else Uncertain(float(a)) for a in args]
    out = UncertainC()
    if correlation is None:
        _go("terzaghi_bearing_capacity_u",
            [_P] + [_n.Measured] * 5 + [ctypes.c_int32] * 2 + [ctypes.POINTER(UncertainC)],
            s._ptr, *[_n.Measured(m.value, m.std_dev) for m in ms], sh, ls, ctypes.byref(out))
        return to_uncertain(out)
    rows = [list(r) for r in correlation]
    if len(rows) != 5 or any(len(r) != 5 for r in rows):
        raise ValueError("correlation must be a 5x5 matrix")
    grad = (_D * 5)()
    _go("terzaghi_bearing_capacity_propagate",
        [_P, _DP, _DP, _DP] + [ctypes.c_int32] * 2 + [ctypes.POINTER(UncertainC), _DP],
        s._ptr, _arr("values", [m.value for m in ms]), _arr("std_devs", [m.std_dev for m in ms]),
        _arr("correlation", list(chain.from_iterable(rows))), sh, ls, ctypes.byref(out), grad)
    return to_uncertain(out, tuple(grad))


def magnitude_scaling_factor_set(m: float, calibration: str, *,
                                 settings: Settings | None = None) -> float:
    """Magnitude scaling factor with the exponent set `calibration`, chosen by key (`calibrations()`).
    Source: the set that the key names. Example: magnitude_scaling_factor_set(7.5, "<key>")"""
    key = calibration.encode("utf-8")
    out = _D()
    _go("magnitude_scaling_factor_set", [_D, ctypes.c_char_p, _SZ, _DP],
        m, key, len(key), ctypes.byref(out))
    return out.value


def pile_total_capacity(side: Sequence[float], tip: float, *,
                        settings: Settings | None = None) -> float:
    """Total pile capacity (N): the sum of the side resistances (N) and the tip resistance (N).
    Source: sum of the parts. Example: pile_total_capacity([100.0, 200.0], 50.0)"""
    out = _D()
    _go("pile_total_capacity", [_DP, _SZ, _D, _DP], _arr("side", side), len(side), tip,
        ctypes.byref(out))
    return out.value


def fellenius_slices(slices: Sequence[Slice], *, settings: Settings | None = None) -> float:
    """Safety factor of the ordinary method of slices (Fellenius).
    Source: the ordinary method of slices. Example: fellenius_slices([Slice(1e4, 1.0, 0.3, 0.0, 5e3, 0.5)])"""
    out = _D()
    _go("fellenius_slices", [ctypes.POINTER(_SliceC), _SZ, _DP], _slices(slices), len(slices),
        ctypes.byref(out))
    return out.value


def bishop_simplified_slices(slices: Sequence[Slice], max_iterations: int = 50,
                             tolerance: float = 1e-9, *,
                             settings: Settings | None = None) -> BishopOutcome:
    """Safety factor of the simplified Bishop method with an iteration limit and a tolerance.
    Source: simplified Bishop method. Example: bishop_simplified_slices([Slice(1e4, 1.0, 0.3, 0.0, 5e3, 0.5)])"""
    out = _BishopC()
    _go("bishop_simplified_slices", [ctypes.POINTER(_SliceC), _SZ, ctypes.c_uint32, _D,
                                     ctypes.POINTER(_BishopC)],
        _slices(slices), len(slices), max_iterations, tolerance, ctypes.byref(out))
    return BishopOutcome(out.factor, out.iterations, bool(out.converged), bool(out.low_m_a))


def circle_slices(height: float, beta: float, xc: float, yc: float, radius: float, x_left: float,
                  x_right: float, gamma: float, c: float, phi: float, ru: float, n: int, *,
                  settings: Settings | None = None) -> list[Slice]:
    """Cut a circle under a straight slope into `n` slices (angles in rad).
    Source: geometry of a circle and a slope. Example: circle_slices(5.0, 0.5, 2.0, 8.0, 8.0, -2.0, 6.0, 18000.0, 5000.0, 0.5, 0.0, 6)"""
    arr = (_SliceC * n)()
    _go("circle_slices", [_D] * 11 + [ctypes.POINTER(_SliceC), _SZ], height, beta, xc, yc, radius,
        x_left, x_right, gamma, c, phi, ru, arr, n)
    return [Slice(*[getattr(arr[i], f) for f in Slice._fields]) for i in range(n)]
