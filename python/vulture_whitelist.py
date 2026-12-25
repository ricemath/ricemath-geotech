"""Vulture whitelist: public result fields and enum members read by callers."""

from types import SimpleNamespace

w = SimpleNamespace()
w.CIRCULAR  # noqa
w.dry  # noqa
w.moist  # noqa
w.saturated  # noqa
w.buoyant  # noqa
w.outside_limits  # noqa
w.velocity  # noqa
w.flow  # noqa
w.kp  # noqa
w.term_c  # noqa
w.term_q  # noqa
w.term_g  # noqa
w.weight  # noqa
w.width  # noqa
w.arm_x  # noqa
w.arm_y  # noqa
w.overturning  # noqa
w.sliding  # noqa
w.q_max  # noqa
w.q_min  # noqa
w.NEAR_LIMIT  # noqa
w.OUTSIDE_CALIBRATION  # noqa
w.input  # noqa
w.warning  # noqa
w.index  # noqa
w.args  # noqa
