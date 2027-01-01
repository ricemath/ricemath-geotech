"""Loader of the C library and the ctypes signatures. No YAML is parsed here."""
from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path

_NAMES = {
    "linux": "libricemath_geotech_capi.so",
    "darwin": "libricemath_geotech_capi.dylib",
    "win32": "ricemath_geotech_capi.dll",
}


class Detail(ctypes.Structure):
    _fields_ = [
        ("kind", ctypes.c_int32),
        ("argument", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 48),
        ("line", ctypes.c_uint32),
        ("start", ctypes.c_uint32),
        ("end", ctypes.c_uint32),
    ]


class Measured(ctypes.Structure):
    _fields_ = [("value", ctypes.c_double), ("std_dev", ctypes.c_double)]


def _candidates() -> list[Path]:
    name = _NAMES.get(sys.platform, _NAMES["linux"])
    here = Path(__file__).resolve().parent
    found = [here / "_lib" / name]
    # Places of a build from source: target/<profile>/ of the repository.
    root = here.parent.parent
    target = Path(os.environ.get("CARGO_TARGET_DIR", root / "target"))
    found += [target / "release" / name, target / "debug" / name]
    return found


def _load() -> ctypes.CDLL:
    tried = _candidates()
    for path in tried:
        if path.is_file():
            return ctypes.CDLL(str(path))
    raise ImportError(
        "the C library of ricemath-geotech was not found; looked in: "
        + ", ".join(str(p) for p in tried)
    )


lib = _load()
_p, _sz, _i32 = ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int32
_cp, _dp = ctypes.c_char_p, ctypes.POINTER(Detail)


def _sig(name: str, args: list, res: type = _i32) -> None:
    fn = getattr(lib, name)
    fn.argtypes = args
    fn.restype = res


_sig("rm_geotech_settings_size", [], _sz)
_sig("rm_geotech_settings_align", [], _sz)
_sig("rm_geotech_settings_default", [_p, _dp])
_sig("rm_geotech_settings_get", [_p, _cp, _sz, ctypes.POINTER(Measured), _dp])
_sig("rm_geotech_settings_set", [_p, _cp, _sz, ctypes.c_double, ctypes.c_double, _dp])
_sig("rm_geotech_settings_set_fraction", [_p, _cp, _sz, ctypes.c_int64, ctypes.c_int64, _dp])
_sig("rm_geotech_settings_set_named", [_p, _cp, _sz, _cp, _sz, _dp])
_sig("rm_geotech_settings_apply_yaml", [_p, _cp, _sz, ctypes.POINTER(_sz), _dp])
_sig("rm_geotech_settings_apply_env_text", [_p, _cp, _sz, ctypes.POINTER(_sz), _dp])
_sig("rm_geotech_settings_apply_env_var",
     [_p, _cp, _sz, _cp, _sz, ctypes.POINTER(_i32), _dp])
_sig("rm_geotech_settings_yaml", [_p, ctypes.c_char_p, _sz, ctypes.POINTER(_sz), _dp])
_sig("rm_geotech_settings_validate", [_p, _dp])
_sig("rm_geotech_settings_fingerprint", [_p, ctypes.POINTER(ctypes.c_uint64), _dp])
_sig("rm_geotech_settings_info_count", [], _sz)
_sig("rm_geotech_settings_info", [_sz, _i32, ctypes.c_char_p, _sz, ctypes.POINTER(_sz),
                                  ctypes.POINTER(_i32), _dp])
_sig("rm_geotech_unit_weight_dry", [ctypes.c_double, ctypes.c_double,
                                    ctypes.POINTER(ctypes.c_double), _dp])
_sig("rm_geotech_unit_weight_dry_with", [_p, ctypes.c_double, ctypes.c_double,
                                         ctypes.POINTER(ctypes.c_double), _dp])
