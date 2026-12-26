"""Public result fields and enum members that vulture cannot see used."""
# ruff: noqa
from typing import Any

_: Any = type("_", (), {})()
_.CIRCULAR
_.dry
_.moist
_.saturated
_.buoyant
_.outside_limits
_.velocity
_.flow
_.kp
_.term_c
_.term_q
_.term_g
_.weight
_.width
_.arm_x
_.arm_y
_.overturning
_.sliding
_.q_max
_.q_min
_.NEAR_LIMIT
_.OUTSIDE_CALIBRATION
_.input
_.warning
_.index
_.args
_.__doc__
