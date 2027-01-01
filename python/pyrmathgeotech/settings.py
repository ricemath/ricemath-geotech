"""The class `Settings` and the module-level object `settings`.

Python opens files and reads the environment. The text goes to the parser of the C library.
"""
from __future__ import annotations

import ctypes
import os
import re
from collections.abc import Mapping
from fractions import Fraction
from typing import ClassVar, NamedTuple

from . import _native as _n
from .errors import ConfigError, from_status

ENV_PREFIX = "RICEMATH_GEOTECH_"
CONFIG_VARIABLE = "RICEMATH_CONFIG"


# Units (SI) of the coefficients of a constants set; spec/constants.tsv has the same units.
_SET_UNITS = {
    "gravitational_constant": "m^3 kg^-1 s^-2", "speed_of_light": "m s^-1", "planck_constant": "J s",
    "boltzmann_constant": "J K^-1", "elementary_charge": "C",
    "stefan_boltzmann_constant": "W m^-2 K^-4",
}
_KEY_LINE = re.compile(r"^(\s*)([A-Za-z_][\w.]*):\s*([^#]*?)\s*(?:#\s*(.*))?$")


class Value(NamedTuple):
    """A number with its standard deviation."""

    value: float
    std_dev: float


def _detail() -> _n.Detail:
    return _n.Detail()


def _b(text: str) -> bytes:
    return text.encode("utf-8")


# A value of a setting: a number, an exact fraction, a (value, std_dev) pair or a set name.
_Number = float | Fraction | tuple[float, float] | str
_Path = str | os.PathLike[str]


class _SetView:
    """The coefficients of a set field: `settings.constants.speed_of_light`."""

    _owner: Settings
    _field: str

    def __init__(self, owner: Settings, field: str) -> None:
        object.__setattr__(self, "_owner", owner)
        object.__setattr__(self, "_field", field)

    def __getattr__(self, name: str) -> float | Value:
        if name.startswith("_"):
            raise AttributeError(name)
        v = self._owner.get(f"{self._field}.{name}")
        return v.value if v.std_dev == 0 else v

    def __setattr__(self, name: str, value: _Number) -> None:
        self._owner.set(f"{self._field}.{name}", value)


class Settings:
    """All settings of the library. `Settings()` gives the defaults."""

    _ptr: ctypes.c_void_p
    _fields: dict
    _origin: dict[str, str]

    def __init__(self) -> None:
        size, align = _n.lib.rm_geotech_settings_size(), _n.lib.rm_geotech_settings_align()
        raw = ctypes.create_string_buffer(size + align)
        offset = (-ctypes.addressof(raw)) % align
        object.__setattr__(self, "_raw", raw)
        object.__setattr__(self, "_ptr", ctypes.c_void_p(ctypes.addressof(raw) + offset))
        d = _detail()
        self._check(_n.lib.rm_geotech_settings_default(self._ptr, d), d)
        object.__setattr__(self, "_fields", self._read_fields())
        object.__setattr__(self, "_origin", {})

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

    def set(self, key: str, value: _Number) -> None:
        """Set a number, a `Fraction` (stays exact), a `(value, std_dev)` pair, or a set key."""
        before = self._state()
        self._set(key, value)
        self._note(before, "program")

    def _set(self, key: str, value: _Number) -> None:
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
                    return self._set(key + "_sd", sd)
            else:
                st = _n.lib.rm_geotech_settings_set(self._ptr, k, len(k), float(value),
                                                    sd, d)
        self._check(st, d, key=key)

    def __getattr__(self, name: str) -> float | Value | _SetView:
        if name.startswith("_"):
            raise AttributeError(name)
        if name not in self._top_keys():
            raise AttributeError(f"no setting {name!r}")
        if any(k.startswith(name + ".") for k in self._fields) or self._set_name(name):
            return _SetView(self, name)
        v = self.get(name)
        return v.value if v.std_dev == 0 else v

    def __setattr__(self, name: str, value: _Number) -> None:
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
        before = self._state()
        n = self._apply(_n.lib.rm_geotech_settings_apply_yaml, text, source)
        self._note(before, f"file {source}" if source else "program (yaml text)", text)
        return n

    def apply_env_text(self, text: str, source: str = "") -> int:
        """Apply `.env` text."""
        before = self._state()
        n = self._apply(_n.lib.rm_geotech_settings_apply_env_text, text, source)
        self._note(before, f"file {source}" if source else "program (env text)", text)
        return n

    def apply_environ(self, environ: Mapping[str, str] | None = None) -> int:
        """Apply the variables `RICEMATH_GEOTECH_*` (default: `os.environ`)."""
        used_total = 0
        for name in sorted(os.environ if environ is None else environ):
            if not name.startswith(ENV_PREFIX):
                continue
            value = (os.environ if environ is None else environ)[name]
            n, v, d, used = _b(name), _b(value), _detail(), ctypes.c_int32()
            before = self._state()
            st = _n.lib.rm_geotech_settings_apply_env_var(
                self._ptr, n, len(n), v, len(v), ctypes.byref(used), d)
            if st != 0:
                raise from_status(st, d, f"environment variable {name}", name)
            self._note(before, f"environment variable {name}")
            used_total += used.value
        return used_total

    @classmethod
    def from_file(cls, path: _Path) -> Settings:
        """Read a `.yml` file on top of the defaults."""
        s = cls()
        s.apply_file(path)
        return s

    def apply_file(self, path: _Path) -> int:
        with open(path, encoding="utf-8", newline="") as f:
            text = f.read()
        return self.apply_yaml(text, source=str(path))

    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = None) -> Settings:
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

    def validate(self) -> None:
        """Check the whole set of settings; raise `ConfigError` (or the error of the status) when it is not valid."""
        d = _detail()
        self._check(_n.lib.rm_geotech_settings_validate(self._ptr, d), d)

    def fingerprint(self) -> int:
        out, d = ctypes.c_uint64(), _detail()
        self._check(_n.lib.rm_geotech_settings_fingerprint(self._ptr, ctypes.byref(out), d), d)
        return out.value

    def copy(self) -> Settings:
        s = Settings()
        s.apply_yaml(self.yaml())
        object.__setattr__(s, "_origin", self._origin.copy())
        return s

    # -- description
    def _state(self) -> dict:
        """Key -> (value text, citation) of every setting, read from the text of the C library."""
        out: dict = {}
        block = ""
        for line in self.yaml().splitlines()[1:]:
            m = _KEY_LINE.match(line)
            if not m:
                continue
            indent, key, val, cite = len(m.group(1)), m.group(2), m.group(3), m.group(4) or ""
            if indent <= 2:
                block = key if not val else ""
                if val:
                    out[key] = (val, cite)
            elif block:
                out[f"{block}.{key}"] = (val, cite)
        return out

    def _note(self, before: dict, origin: str, text: str = "") -> None:
        """Record `origin` for each key whose value or standard deviation changed."""
        after = self._state()
        lines = text.splitlines()
        for key, (val, _) in after.items():
            base = key[:-3] if key.endswith("_sd") and key[:-3] in after else key
            if before.get(key, (None,))[0] == val:
                continue
            where = origin
            leaf = key.rsplit(".", 1)[-1]
            for number, line in enumerate(lines, 1):
                m = _KEY_LINE.match(line)
                if m and m.group(2) in (key, leaf) and not line.lstrip().startswith("#"):
                    where = f"{origin}, line {number}"
                    break
            self._origin[base] = where

    def describe(self, as_dict: bool = False) -> str | dict[str, dict[str, object]]:
        """Say which numbers are in use: value, standard deviation, unit, citation and origin.

        The origin is `default`, `file <path>, line <n>`, `environment variable <NAME>` or `program`.
        The text has one block for each key; `as_dict=True` gives `{key: {...}}` with the keys
        `value`, `std_dev`, `unit`, `citation` and `origin`.
        """
        units = self._units()
        state, rows = self._state(), {}
        for key, (val, cite) in state.items():
            if key.endswith("_sd") and key[:-3] in state:
                continue
            if key == "constants.set":
                key, value, sd, unit = "constants", val, 0.0, "-"
                cite = "spec/constants.tsv (set " + val + ")"
            else:
                got = self.get(key)
                value, sd = got.value, got.std_dev
                unit = units.get(key) or _SET_UNITS.get(key.rsplit(".", 1)[-1], "-")
            rows[key] = {"value": value, "std_dev": sd, "unit": unit, "citation": cite,
                         "origin": self._origin.get(key, "default")}
        if as_dict:
            return rows
        out = []
        for key, r in rows.items():
            out.extend((f"{key} = {r['value']!r}" + (f" +- {r['std_dev']!r}" if r["std_dev"] else "")
                        + f" [{r['unit']}]",
                        f"    source: {r['citation']}",
                        f"    from: {r['origin']}"))
        return "\n".join(out) + "\n"

    @staticmethod
    def _units() -> dict:
        out = {}
        for i in range(_n.lib.rm_geotech_settings_info_count()):
            texts = []
            for field in (0, 1):
                buf = ctypes.create_string_buffer(256)
                need = ctypes.c_size_t()
                if _n.lib.rm_geotech_settings_info(i, field, buf, 256, ctypes.byref(need), None,
                                                   _detail()) != 0:
                    break
                texts.append(buf.value.decode())
            if len(texts) == 2:
                out[texts[0]] = texts[1]
        return out

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Settings) and self.yaml() == other.yaml()

    __hash__: ClassVar[None]  # type: ignore[assignment]  # unhashable: it has a mutable state


def load_env_file(path: _Path) -> Settings:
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


settings: Settings = _initial()
