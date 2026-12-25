"""The calls of the C functions for the generated wrappers (functions.py). No formula is here."""
from __future__ import annotations

import ctypes
from collections.abc import Callable, Sequence
from itertools import starmap
from typing import Any

from . import _native as _n
from .errors import from_status
from .settings import Settings
from .settings import settings as _default
from .uncertain import Uncertain, Warning_, WarningKind

_D = ctypes.c_double
_DP = ctypes.POINTER(_D)


class UncertainC(ctypes.Structure):
    _fields_ = [("value", _D), ("std_dev", _D), ("warning_kind", ctypes.c_int32),
                ("warning_input", ctypes.c_char * 32)]


_structs: dict[str, Any] = {}
_fns: dict[tuple[str, str], Callable[..., Any]] = {}


def struct_type(c_name: str, fields: list) -> Any:
    if c_name not in _structs:
        kinds = {"double": _D, "int32_t": ctypes.c_int32, "uint32_t": ctypes.c_uint32}
        _structs[c_name] = type(c_name, (ctypes.Structure,),
                                {"_fields_": [(n, kinds[t]) for n, t in fields]})
    return _structs[c_name]


def _fn(symbol: str, argtypes: list) -> Callable[..., Any]:
    key = (symbol, repr(argtypes))
    if key not in _fns:
        fn = getattr(_n.lib, "rm_geotech_" + symbol)
        fn.argtypes, fn.restype = argtypes, ctypes.c_int32
        _fns[key] = fn
    return _fns[key]


def _num(name: str, v) -> float:
    if isinstance(v, bool) or not isinstance(v, (int, float)):
        raise TypeError(f"argument {name}: a number or an Uncertain is needed, not {type(v).__name__}")
    return float(v)


def to_uncertain(c: UncertainC, gradient=None) -> Uncertain:
    kind = c.warning_kind
    warn = Warning_(WarningKind(kind), c.warning_input.decode("utf-8", "replace")) if kind else None
    return Uncertain(c.value, c.std_dev, warn, gradient)


def run(name: str, args: tuple, settings: Settings | None,
        correlation: Sequence[Sequence[float]] | None) -> Any:
    from . import functions as f  # late: functions.py imports this module

    form = f.FORMS[name]
    names = form["args"]
    s = settings if settings is not None else _default
    ptr = [ctypes.c_void_p]
    d = _n.Detail()
    if any(isinstance(a, Uncertain) for a in args):
        return _run_uncertain(name, form, names, args, s, correlation, d)
    if correlation is not None:
        raise TypeError("correlation= needs at least one Uncertain argument")
    vals = list(starmap(_num, zip(names, args)))
    out_t = form["out"]
    out = _D() if out_t == "double" else struct_type(out_t, f.SHAPES[out_t])()
    sym = form["with"] or name
    types = (ptr if form["with"] else []) + [_D] * len(vals) + [ctypes.POINTER(type(out)), ctypes.POINTER(_n.Detail)]
    call = [s._ptr] if form["with"] else []
    st = _fn(sym, types)(*call, *vals, ctypes.byref(out), d)
    if st != 0:
        raise from_status(st, d)
    if out_t == "double":
        return out.value
    cls = getattr(f, "".join(w.capitalize() for w in out_t[len("rm_geotech_"):].split("_")))
    return cls(*[getattr(out, n) for n, _ in f.SHAPES[out_t]])


def _run_uncertain(name, form, names, args, s, correlation, d) -> Uncertain:
    measured = [a if isinstance(a, Uncertain) else Uncertain(_num(n, a)) for n, a in zip(names, args)]
    out = UncertainC()
    if correlation is not None:
        if not form["propagate"]:
            raise TypeError(f"{name}: correlation= is not available for this function")
        n = len(names)
        rows = [list(r) for r in correlation]
        if len(rows) != n or any(len(r) != n for r in rows):
            raise ValueError(f"correlation must be a {n}x{n} matrix")
        arr = (_D * n)
        values, sds = arr(*[m.value for m in measured]), arr(*[m.std_dev for m in measured])
        corr = (_D * (n * n))(*[x for r in rows for x in r])
        grad = arr()
        lead = form["propagate_settings"]
        types = ([ctypes.c_void_p] if lead else []) + [_DP, _DP, _DP, ctypes.POINTER(UncertainC), _DP,
                                                      ctypes.POINTER(_n.Detail)]
        call = ([s._ptr] if lead else []) + [values, sds, corr, ctypes.byref(out), grad, d]
        st = _fn(form["propagate"], types)(*call)
        if st != 0:
            raise from_status(st, d)
        return to_uncertain(out, tuple(grad))
    sym = form["u_with"] or form["u"]
    if sym is None:
        raise TypeError(f"{name}: no uncertain form; give plain numbers")
    lead = form["u_with"] is not None
    ms = [_n.Measured(m.value, m.std_dev) for m in measured]
    types = ([ctypes.c_void_p] if lead else []) + [_n.Measured] * len(ms) + [
        ctypes.POINTER(UncertainC), ctypes.POINTER(_n.Detail)]
    st = _fn(sym, types)(*([s._ptr] if lead else []), *ms, ctypes.byref(out), d)
    if st != 0:
        raise from_status(st, d)
    return to_uncertain(out)
