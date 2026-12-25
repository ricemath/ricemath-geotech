# Stress under loads and settlement (module `settlement`)

## Sources

No document was read. Each formula of the task text was derived again from its definition: the Boussinesq point
load on an elastic half space (integrated for the line, strip, disc and rectangle), the definitions of `Cc`, `Cr`
and `Ca`, and the Terzaghi solution of the consolidation equation. No code of another library was read. All
functions are marked "derived"; `read: none` in each `spec/functions/*.yaml`.

Derivations that are not in the task text:

- Disc away from the centre: with the angle `theta` seen from the field point, the stress is
  `q/(2 pi) integral (1 - z^3 (rho^2 + z^2)^-1.5) d theta`. Changing to the angle `psi` of the boundary point gives
  an integrand `a (a - r cos psi) h(R^2)` with `h(R^2) = (1 - (1 + R^2/z^2)^-1.5)/R^2`, which is analytic and
  periodic, also for `r >= a`. Its derivatives with respect to `a` and `r` are ring integrals of the point load
  kernel; the derivative with respect to `z` follows from homogeneity of degree 0.
- Rectangle: `dI/db = z^3 l (2 l^2 + 3 c^2)/(2 pi c^4 (c^2 + l^2)^1.5)`, `c^2 = b^2 + z^2` (the integral of the kernel
  along the edge). The point load stress of any point is four signed corner rectangles; a side with a negative
  length is subtracted.
- Small time: the Poisson sum of the series gives `U = 2 sqrt(T) (1/sqrt(pi) + 2 sum (-1)^n ierfc(n/sqrt(T)))`,
  `ierfc(x) = exp(-x^2)/sqrt(pi) - x erfc(x)`, used for `T < 0.2`; the series is used from `0.2`. The two forms agree
  to 1e-14 at the change.

## New settings and calibration sets

None. No function uses a setting and no coefficient is fitted, so `spec/settings.tsv` and
`spec/calibrations/shipped.tsv` have no new line, and no function has a `_with` form.

## Signatures

Each function `f` has `f`, `f_u` and `f_propagate`. All plain functions return `Result<f64, Error>`.

- `point_load_stress(load, r, z)`, `line_load_stress(load, x, z)`, `strip_load_stress(q, x, z, b)`
- `circular_load_stress(q, z, a)`, `circular_load_stress_at(q, z, r, a)`
- `rectangular_corner_stress(q, b, l, z)`, `rectangular_load_stress(q, b, l, x, y, z)`
- `primary_consolidation_settlement(h, e0, cc, cr, sigma0, d_sigma, pc)`
- `consolidation_time_factor(cv, t, h_dr)`, `degree_of_consolidation(tv)`, `time_factor_from_degree(u)`,
  `degree_of_consolidation_at_depth(z_over_h, tv)`, `degree_of_consolidation_hand(tv)`
- `immediate_elastic_settlement(q, b, es, nu, influence)`, `corner_influence_factor(l_over_b)`,
  `centre_influence_factor(l_over_b)` (added: twice the corner factor, as the task text says)
- `secondary_compression_settlement(c_alpha, e_p, h, t1, t2)`

## Measured accuracy

Against `tools/oracle/settlement.py` (mpmath, written from the equations; `tests/data/settlement.tsv`):

- point, line, strip, circle centre, rectangle, time factor, settlements: relative error below 1e-12; derivatives
  below 1e-9.
- `circular_load_stress_at`: 2048 trapezoid intervals on the half circle; absolute error below 1e-11 q for
  `z >= 0.02 a` (tested at `z/a` from 0.02 to 5, and `r/a` from 0 to 3). Below `z = 0.02 a` the rule is not
  resolved and the error grows; use a smaller depth with care.
- `degree_of_consolidation`: below 1e-13 absolute for every `T` tested (0.001 to 4).
- `degree_of_consolidation_at_depth`: the sum stops at terms below 1e-20 (at most 400 000 terms); error below 1e-11
  for `tv >= 0.02` in the tests; use `tv >= 1e-6`.
- `degree_of_consolidation_hand`: the largest difference from the series is 0.003591 (U), at the change of form near
  `T = 0.283`, measured on a grid of 0.001 from 0.001 to 4.
- The task numbers (`0.17522148257`, `0.243939619959`, `0.646446609407`, `0.500338122825`, `0.899978924188`,
  `0.561099852339`, `0.102858186523`) are tests of the plain calls.

## Uncertainty notes

`primary_consolidation_settlement_u` gives the seam at `sigma0 + d_sigma = pc` as `near_limit` (the value is
continuous). `degree_of_consolidation_hand_u` gives `Unavailable` within two standard deviations of its seam (the
value has a step of about 0.004). The seam test uses the standard deviation of the seam variable without
correlation. A not finite slope (`degree_of_consolidation` at `tv = 0`) gives `Unavailable`.

## Left out

Nothing named in the task. No batch function (the batch tasks write them). `corner_influence_factor` is for a deep
layer only; a layer of finite depth (the full Steinbrenner table) is not included.
