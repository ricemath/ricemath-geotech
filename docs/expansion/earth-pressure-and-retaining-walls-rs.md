# Earth pressure and retaining walls (module `wall`)

## Sources

UFC 3-220-20 (16 January 2025), recorded in PROVENANCE.md. Read: printed page 177 (file page 215) for Eq. 4-2
and printed page 214 (file page 252) for Eq. 4-15; the text layer and the page image of page 252 agree. The
other pages named in the task (printed pages 175 to 200) were not read for a number: the Rankine, Coulomb and
wall-stability formulas are derived from the definitions (limit equilibrium of a trial wedge; moment and
force sums), as the task allows. No code of another library was read.

## New settings and calibration sets

None. No function uses a setting and no coefficient is fitted, so `spec/settings.tsv` and
`spec/calibrations/shipped.tsv` have no new line.

## Signatures

Each scalar function `f` has `f`, `f_u` and `f_propagate`; there is no `_with` form because there is no setting.
All plain functions return `Result<f64, Error>` unless noted.

- `rankine_ka(phi, beta)`, `rankine_kp(phi, beta)`; `rankine_coefficients(phi, beta) -> RankineCoefficients` (plain only).
- `rankine_tension_crack_depth(c, gamma, ka)`.
- `rankine_lateral_force(k, gamma, h, c, surcharge, active) -> LateralForce` (plain); `rankine_lateral_force_u(output, active, ...)` and
  `rankine_lateral_force_propagate(output, active, values, std_devs, correlation)` with `output: LateralOutput` (one result per call).
- `coulomb_ka`, `coulomb_kp(phi, delta, beta, theta)`; `coulomb_coefficients` (plain only).
- `at_rest_coefficient(phi, ocr)`.
- `mononobe_okabe_ka`, `mononobe_okabe_kp(phi, delta, beta, theta, kh, kv)`; `mononobe_okabe_force(..., kh, kv, gamma, h)`.
- `overturning_safety_factor(mr, mo)`, `sliding_safety_factor(v, base_friction, adhesion, b, passive, h)`,
  `eccentricity(b, mr, mo, v)`, `base_pressure_max(v, b, e)`, `base_pressure_min(v, b, e)`.
- `retaining_wall_stability(&[WallForce], b, base_friction, adhesion, passive) -> WallStability` (plain only: the number of forces is not known at compile time).

Derivatives are exact: the formulas are written once for a value with its partial derivatives (forward mode).

## Choices the task left open

- The level Rankine case uses the slope formula with `beta = 0`, which equals tan^2(pi/4 -+ phi/2), so the two cases are continuous.
  At `beta = phi` the derivative is not finite; the `_u` form returns `Unavailable`.
- The sign of `theta`. The task says that `theta` is positive when the wall leans into the fill. Eq. 4-15 prints `cos(delta + theta + psi)` and
  `cos(beta - theta)`, and the text of the page defines `theta` only as the "slope of wall back" with no sign statement. The page
  that holds the figure of the Coulomb wedge was not read. The oracle solves a trial wedge in which the top of the back leans
  away from the fill for positive `theta`; with this geometry the printed equation gives the wedge result (value and the
  derivative with respect to `theta`). With the top leaning into the fill the sign of `theta` is the opposite. Both readings are
  recorded here; the code follows the printed equation, and the docs say which way it leans.
- `Kp` (Coulomb and Mononobe-Okabe) has the minus sign in front of the square root; the planar wedge result is used up to `delta = phi`, and
  the docs warn that it is too large above `phi/2`. In `mononobe_okabe_kp` the horizontal inertia force acts in the direction that lowers the resistance.
- A seismic active result with `phi - beta - psi < 0` is the error `OutOfRange { argument: "phi-beta-psi" }`.
- Wall stability: a force is `(vertical, horizontal, arm_x, arm_y)`; the moment about the toe `V x - H y` resists when positive and overturns
  when negative. The passive force is used for sliding only.
- Base pressure uses `|e|`; `base_pressure_min` is 0 in partial contact.

## Accuracy

`tests/wall.rs` compares each function and each gradient with `tools/oracle/wall.py` (50 digits; Coulomb and Mononobe-Okabe from a
trial wedge, the other functions from the formulas). The tolerance is 1e-9 (relative; gradient relative to its largest entry). The
numbers of the task are matched: Ka = 1/3 and Kp = 3 at 30 degrees; Ka = 0.349519833814 at beta = 10 degrees; Coulomb 0.297313857205;
Mononobe-Okabe 0.453961994183; K0 = 1 at OCR 4. A Monte Carlo test with a fixed seed (20000 samples, `mononobe_okabe_ka`) agrees with the
first-order deviation to 5 %.

## Left out

- Batch forms (the batch tasks write them).
- `_u` and `_propagate` for the three functions that return more than one result, as above.
- The cases of a wall with water behind it, anchored walls, a cohesive Coulomb wedge and a curved failure surface are not in the module.
- The figure of Coulomb's wedge (sign of `theta`) was not read.
