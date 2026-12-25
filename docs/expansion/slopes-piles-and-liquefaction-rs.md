# Slopes, piles and liquefaction (first part)

## Done

- `slope::infinite_slope_safety(beta, h, gamma, c, phi)` and `slope::infinite_slope_safety_water(beta, h, gamma, gamma_sat, gamma_w, c, phi, m)`, each with `_u` and `_propagate`. Derived from the equilibrium of a block on a plane (oracle: `tools/oracle/slope.py`, 50 digits). Limits checked: m = 0 equals the dry case; m = 1 equals the seepage form. The value of the task (1.7591150307) is reproduced. The `water` argument of the task text is split into the two functions, because the dry case needs no unit weight of water.
- Measured accuracy: values and gradients agree with the oracle to 1e-9 relative; one Monte Carlo check (fixed seed) agrees with the linear standard deviation within 5 %.

- `slope::fellenius_slices`, `slope::bishop_simplified_slices` and `slope::circle_slices` (the slice helper), with `_u` and `_propagate` forms (a slice carries its values, its standard deviations and its gradient as one `Slice` type; the standard deviations are independent). Derived from the definitions; oracle `tools/oracle/slices.py`. Values and gradients agree with the oracle to 1e-9 (gradients to 1e-8 of the largest entry); one Monte Carlo check with a fixed seed agrees within 10 %. Bishop's derivative uses the implicit function theorem. The `m_a < 0.2` warning is a `low_m_a` flag in the outcome and a `NearLimit` warning on `alpha` in the `_u` form. Open: a search over many circles, and an exact slice area when the ground has a kink inside a slice (the weight uses the middle height).

## Open (not written yet)
- Module `pile`: `pile_alpha_side`, `pile_beta`, `pile_beta_side`, `pile_tip`, `pile_allowable_load`, `pile_alpha_transition` (Eq. 6-9), `pile_block_capacity`, `pile_group_capacity` (Eq. 6-37), each with `_u` and `_propagate`, and `pile_total_capacity` (a sum of caller layers, plain only). Read: UFC 3-220-20 printed pages 411 to 416, 420 to 423, 431 and 432 (file page = printed page + 38). The equations are simple definitions; the exponent of Eq. 6-9 was read on the page image, the others on the text layer. The block formula `2 (B+L) Z tau + B L q_b` is derived from the description in the manual (shear on the sides, base resistance of the projected area); the manual prints no equation for it. Oracle: `tools/oracle/pile.py`, agreement to 1e-9; one Monte Carlo check. Left out: the tables of K/K0, delta/phi, beta and Nq (Tables 6-13 to 6-17, factors stay arguments), and any formula of the group efficiency from the spacing (the manual prints only Table 6-26). Eq. 6-9 has no calibration line: its two numbers are in the function, with the page as citation.

## Open (not written yet)

- Module `liquefaction`: cyclic stress ratio, magnitude scaling factor (sets n = -2.56 and n = -3.3), `liquefaction_safety`. The NIST report (PB99117897) is not in docs/sources yet; it was requested with NEEDS_INPUT.json. The clean-sand CRR curve is left out unless a listed document prints it.
- Settings (`equivalent_stress_fraction`), calibration lines, docs/pages/settings.md and calibrations.md for these.
