# Soil phases, strength and seepage (module `soil`)

## New setting

`unit_weight_water`, N/m^3, default 9806.65 (1000 kg/m^3 times 9.80665 m/s^2, exact by choice), above 0.
It is a field of `Settings`, one entry of the table of keys and a line of `spec/settings.tsv`. The writer of
`Settings::yaml()` now also writes a numeric key that is not part of a named set, so a changed value is kept
when the text is read again. The parser is not changed.

## Signatures

All functions return `Result<f64, Error>` and have the forms `_u` and `_propagate`; a name with `*` has `_with`.

- Phase: `void_ratio_from_porosity(n)`, `porosity_from_void_ratio(e)`, `void_ratio_from_volumes(vv, vs)`,
  `porosity_from_volumes(vv, v)`, `degree_of_saturation(vw, vv)`, `water_content(mw, ms)`,
  `saturation_from_water_content(w, gs, e)`.
- Unit weights: `unit_weight_dry*(gs, e)`, `unit_weight_moist*(gs, e, s)`, `unit_weight_saturated*(gs, e)`,
  `unit_weight_buoyant*(gs, e)`; `unit_weights*(gs, e, s) -> UnitWeights` and `unit_weights_u`.
- `relative_density(e, e_max, e_min) -> RelativeDensity { value, outside_limits }`; the forms `_u` and
  `_propagate` belong to `relative_density_value`.
- `effective_vertical_stress(sigma, u)`; `layered_vertical_stress*(thickness, unit_weight, water_depth, z) -> StressProfile`.
- `darcy_velocity(k, i)`, `darcy_flow(k, i, area)`, `seepage_velocity(k, i, n)`; `darcy_seepage(k, i, area, n) -> Seepage`
  and `darcy_seepage_u`. `equivalent_permeability(thickness, k) -> EquivalentPermeability { along, across }`.
- `critical_hydraulic_gradient(gs, e)`, `exit_gradient_safety(i_critical, i_exit)`.
- `mohr_coulomb_shear_strength(c, sigma_eff, phi)`, `mohr_coulomb_safety(s1, s3, c, phi)`.

Forms that the task text names differently: the functions with more than one result (`unit_weights`,
`darcy_seepage`) have a `_u` form that gives each result with its own standard deviation and no `_propagate`
form (one output only); the single functions have the full forms. The functions with slice inputs
(`layered_vertical_stress`, `equivalent_permeability`) have no `_u` or `_propagate` form.

## Sources and derivations

No document was read. Every formula is derived from the definition of its quantity:

- e = Vv/Vs, n = Vv/V, so e = n/(1 - n) and n = e/(1 + e); S = Vw/Vv; w = mw/ms; S e = w Gs.
- Unit weights from the weights of solids and water in a volume with Vs = 1: Gs gw, S e gw, e.
- Critical gradient: the upward gradient where the seepage force equals the buoyant weight, i = g'/gw = (Gs - 1)/(1 + e).
- Mohr-Coulomb line tau = c + sigma' tan(phi). Safety: the distance of the circle centre (p, 0) to the line is
  c cos(phi) + p sin(phi); the stress circle has the radius q.
- Layers in parallel: sum(k h)/sum(h); in series: sum(h)/sum(h/k).

No printed form differs from the text of the task, and no calibration set is shipped (`shipped.tsv` is unchanged).

## Accuracy

Values and gradients equal the generator `tools/oracle/soil.py` (mpmath, 50 digits; derivatives by numerical
differentiation of the formula, not by the crate formulas) to a relative 1e-12 (values) and 1e-9 (gradients).
The test `tests/soil.rs` also checks the task numbers (dry 16548.721875, moist 18387.46875, saturated 20226.215625,
buoyant 10419.565625 N/m^3, critical gradient 1.0625, porosity 0.375, strength 67735.026919 Pa), the errors, the
warnings, the correlation checks and a Monte Carlo run with a fixed seed (40000 samples) for three functions,
one with correlated inputs; the standard deviations agree to 2 %.

## Left out

- No `_budget` form: no calibration is used.
- No batch forms (the batch tasks write them).
- The `near_limit` warning checks the range of each input alone. A limit that depends on two inputs (S above 1,
  Vv above V) is an error at the nominal point only.
- The pore pressure of `layered_vertical_stress` is hydrostatic from the water table (no seepage).
