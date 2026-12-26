# ruff: noqa
# Public result fields and enum members read by callers; vulture sees no use here.
from types import SimpleNamespace

_w = SimpleNamespace()
_w.CIRCULAR
_w.dry
_w.moist
_w.saturated
_w.buoyant
_w.outside_limits
_w.velocity
_w.flow
_w.kp
_w.term_c
_w.term_q
_w.term_g
_w.weight
_w.width
_w.arm_x
_w.arm_y
_w.overturning
_w.sliding
_w.q_max
_w.q_min
_w.NEAR_LIMIT
_w.OUTSIDE_CALIBRATION
_w.input
_w.warning
_w.index
_w.args
_w.__doc__
