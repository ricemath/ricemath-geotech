"""The class `Settings` and the module-level object `settings`.

Python opens files and reads the environment. The text goes to the parser of the C library.
"""
from __future__ import annotations

import ctypes
import os
from fractions import Fraction
from typing import NamedTuple, Union

from . import _native as _n
from .errors import ConfigError, from_status

ENV_PREFIX = "RICEMATH_GEOTECH_"
CONFIG_VARIABLE = "RICEMATH_CONFIG"


class Value(NamedTuple):
    """A number with its standard deviation."""

    value: float
    std_dev: float


Number = Union[int, float, Fraction, "tuple[Union[int, float, Fraction], float]"]


def _detail() -> _n.Detail:
    return _n.Detail()


def _b(text: str) -> bytes:
    return text.encode("utf-8")


class _SetView:
    """The coefficients of a set field: `settings.constants.speed_of_light`."""

    def __init__(self, owner: "Settings", field: str) -> None:
        object.__setattr__(self, "_owner", owner)
        object.__setattr__(self, "_field", field)

    def __getattr__(self, name: str):
        if name.startswith("_"):
            raise AttributeError(name)
        v = self._owner.get(f"{self._field}.{name}")
        return v.value if v.std_dev == 0 else v

    def __setattr__(self, name: str, value) -> None:
        self._owner.set(f"{self._field}.{name}", value)


class Settings:
    """All settings of the library. `Settings()` gives the defaults."""

    def __init__(self) -> None:
        size, align = _n.lib.rm_geotech_settings_size(), _n.lib.rm_geotech_settings_align()
        raw = ctypes.create_string_buffer(size + align)
        offset = (-ctypes.addressof(raw)) % align
        object.__setattr__(self, "_raw", raw)
        object.__setattr__(self, "_ptr", ctypes.c_void_p(ctypes.addressof(raw) + offset))
        d = _detail()
        self._check(_n.lib.rm_geotech_settings_default(self._ptr, d), d)
        object.__setattr__(self, "_fields", self._read_fields())

    # -- helpers
    def _check(self, status: int, d, source: str = "", key: str = "") -> None:
        if status != 0:
            raise from_status(status, d, source, key)

    @staticmethod
    def _read_fields() -> dict:
        out = {}
        for i in range(_n.lib.rm_geotech_settings_info_count()):
            buf = ctypes.create_string_buffer(256)
            need = ctypes.c_size_t()
            exact = ctypes.c_int32()
            d = _detail()
            if _n.lib.rm_geotech_settings_info(i, 0, buf, 256, ctypes.byref(need),
                                               ctypes.byref(exact), d) == 0:
                out[buf.value.decode()] = None
        return out

    def _top_keys(self) -> set:
        return {k.split(".")[0] for k in self._fields}

    def _set_name(self, field: str) -> str | None:
        """The key of the chosen set, read from the text that the C library writes."""
        lines = self.yaml().splitlines()
        for i, line in enumerate(lines):
            if line.strip().startswith(f"{field}:"):
                for nxt in lines[i + 1:i + 3]:
                    if nxt.strip().startswith("set:"):
                        return nxt.split(":", 1)[1].split("#")[0].strip()
        return None

    # -- access
    def get(self, key: str) -> Value:
        """Value and standard deviation of one key, for example `constants.speed_of_light`."""
        out, d = _n.Measured(), _detail()
        k = _b(key)
        self._check(_n.lib.rm_geotech_settings_get(self._ptr, k, len(k), ctypes.byref(out), d),
                    d, key=key)
        return Value(out.value, out.std_dev)

    def set(self, key: str, value) -> None:
        """Set a number, a `Fraction` (stays exact), a `(value, std_dev)` pair, or a set key."""
        k, d = _b(key), _detail()
        if isinstance(value, str):
            v = _b(value)
            st = _n.lib.rm_geotech_settings_set_named(self._ptr, k, len(k), v, len(v), d)
        else:
            sd = 0.0
            if isinstance(value, tuple):
                value, sd = value
            if isinstance(value, Fraction):
                st = _n.lib.rm_geotech_settings_set_fraction(
                    self._ptr, k, len(k), value.numerator, value.denominator, d)
                if st == 0 and sd:
                    return self.set(key + "_sd", float(sd))
            else:
                st = _n.lib.rm_geotech_settings_set(self._ptr, k, len(k), float(value),
                                                    float(sd), d)
        self._check(st, d, key=key)

    def __getattr__(self, name: str):
        if name.startswith("_"):
            raise AttributeError(name)
        if name not in self._top_keys():
            raise AttributeError(f"no setting {name!r}")
        if any(k.startswith(name + ".") for k in self._fields) or self._set_name(name):
            return _SetView(self, name)
        v = self.get(name)
        return v.value if v.std_dev == 0 else v

    def __setattr__(self, name: str, value) -> None:
        if name not in self._top_keys():
            raise AttributeError(f"no setting {name!r}")
        self.set(name, value)

    # -- text
    def _apply(self, fn, text: str, source: str) -> int:
        t, d, n = _b(text), _detail(), ctypes.c_size_t()
        status = fn(self._ptr, t, len(t), ctypes.byref(n), d)
        if status != 0:
            raise from_status(status, d, source)
        return n.value

    def apply_yaml(self, text: str, source: str = "") -> int:
        """Apply `.yml` text. No setting changes after an error."""
        return self._apply(_n.lib.rm_geotech_settings_apply_yaml, text, source)

    def apply_env_text(self, text: str, source: str = "") -> int:
        """Apply `.env` text."""
        return self._apply(_n.lib.rm_geotech_settings_apply_env_text, text, source)

    def apply_environ(self, environ=None) -> int:
        """Apply the variables `RICEMATH_GEOTECH_*` (default: `os.environ`)."""
        used_total = 0
        for name in sorted(os.environ if environ is None else environ):
            if not name.startswith(ENV_PREFIX):
                continue
            value = (os.environ if environ is None else environ)[name]
            n, v, d, used = _b(name), _b(value), _detail(), ctypes.c_int32()
            st = _n.lib.rm_geotech_settings_apply_env_var(
                self._ptr, n, len(n), v, len(v), ctypes.byref(used), d)
            if st != 0:
                raise from_status(st, d, f"environment variable {name}", name)
            used_total += used.value
        return used_total

    @classmethod
    def from_file(cls, path) -> "Settings":
        """Read a `.yml` file on top of the defaults."""
        s = cls()
        s.apply_file(path)
        return s

    def apply_file(self, path) -> int:
        with open(path, encoding="utf-8", newline="") as f:
            text = f.read()
        return self.apply_yaml(text, source=str(path))

    @classmethod
    def from_env(cls, environ=None) -> "Settings":
        s = cls()
        s.apply_environ(environ)
        return s

    def yaml(self) -> str:
        need, d = ctypes.c_size_t(), _detail()
        _n.lib.rm_geotech_settings_yaml(self._ptr, None, 0, ctypes.byref(need), d)
        buf = ctypes.create_string_buffer(need.value)
        self._check(_n.lib.rm_geotech_settings_yaml(self._ptr, buf, need.value,
                                                    ctypes.byref(need), d), d)
        return buf.value.decode("utf-8")

    def fingerprint(self) -> int:
        out, d = ctypes.c_uint64(), _detail()
        self._check(_n.lib.rm_geotech_settings_fingerprint(self._ptr, ctypes.byref(out), d), d)
        return out.value

    def copy(self) -> "Settings":
        s = Settings()
        s.apply_yaml(self.yaml())
        return s

    def __eq__(self, other) -> bool:
        return isinstance(other, Settings) and self.yaml() == other.yaml()

    __hash__ = None  # type: ignore[assignment]


def load_env_file(path) -> Settings:
    """Read a `.env` file into a new `Settings`. It does not change `os.environ`."""
    s = Settings()
    with open(path, encoding="utf-8", newline="") as f:
        text = f.read()
    s.apply_env_text(text, source=str(path))
    return s


def _initial() -> Settings:
    s = Settings()
    config = os.environ.get(CONFIG_VARIABLE)
    if config:
        try:
            s.apply_file(config)
        except OSError as e:
            raise ConfigError("Unreadable", 0, "", str(e), config) from e
    s.apply_environ()
    return s


settings = _initial()
