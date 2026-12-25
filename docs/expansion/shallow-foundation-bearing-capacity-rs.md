# Shallow foundation bearing capacity (module `bearing`)

Source: UFC 3-220-20 (16 January 2025), file pages 325 to 334 (printed 287 to 296); PROVENANCE.md has the row.
Numbers were read on the text layer and on the page image (Table 5-8 and Figure 5-5 on the image).

## Signatures

- `terzaghi_bearing_capacity(c, q, gamma, b, phi, shape: TerzaghiShape, local_shear: bool) -> Result<Bearing, Error>`; `_with(&Settings, ..)`, `_table(&Settings, &UfcTable52, ..)`, `_u(&Settings, Measured.., shape, local_shear) -> Uncertain<f64>` (q_ult), `_propagate(&Settings, &[f64;5], &[f64;5], Option<&[[f64;5];5]>, shape, local_shear)`.
- `meyerhof_bearing_capacity(c, q, gamma, b, l, df, phi, theta)`, `_u`, `_propagate` (8 inputs).
- `hansen_bearing_capacity(c, q, gamma, b, l, df, phi, v, h, ca, eta, beta)`, `_u`, `_propagate` (12 inputs).
- `general_bearing_capacity(c, q, gamma, b, nc, nq, ng, pc, pq, pg)`, `_u`, `_propagate` (10 inputs).
- `groundwater_bearing_correction(gamma, gamma_sat, df, b, dw) -> GroundwaterCorrection {surcharge, weight}`, `_with`, `_u` (pair of `Uncertain`), `_propagate` (both outputs).
- `effective_footing(b, l, e_b, e_l) -> EffectiveFooting {b, l}`, `_u`, `_propagate`.
- `gross_factor_of_safety(q_ult, q_applied)`, `net_factor_of_safety(q_ult, q_applied, q0)`, each with `_u` and `_propagate`.
- Setting `local_shear_fraction` (default 2/3). Calibration set `ufc_table_5_2` (`UfcTable52`; the Terzaghi Ng column).

## How derivatives are made

Each formula is written once over a forward-mode differentiation type. The plain value, the `_u` value and the
gradient come from one code path, so the value of an uncertain result has the same bits as the plain result.
The derivatives are exact formulas (not finite differences). The reference values and derivatives come from
`tools/oracle/bearing.py` (mpmath, 50 digits; its derivatives are numerical differentiation at 50 digits),
stored in `tests/data/bearing.tsv`.

## Measured accuracy

Values agree with the generator to a relative 1e-12 and gradients to 1e-9 at 37 reference points
(`tests/bearing.rs`). The numbers of the task agree: Terzaghi Nq 22.4557416185 and Nc 37.1624345974 at 30
degrees; Meyerhof and Hansen Nq 18.4011222187, Nc 30.1396277915; Ng 15.668040821 (Meyerhof) and 15.0698138958
(Hansen); the Hansen strip gives 602.47685006 kPa. A Monte Carlo check with a fixed seed (20000 samples,
correlated phi and c, Meyerhof) agrees with the first-order standard deviation within 5 %.

## Two readings (neutral words)

- Nq of Table 5-8 prints `tan^2(pi + phi/2) e^(pi tan phi)` on the page image; Table 5-6 prints
  `K_P e^(pi tan phi)` with `K_P = tan^2(pi/4 + phi/2)`. Table 5-2 lists Nq of Meyerhof and Hansen as one
  column, and the values (for example 18 at 30 degrees) agree with the form `K_P e^(pi tan phi)`. The library
  uses `K_P e^(pi tan phi)` for both methods; the printed `pi + phi/2` form gives other numbers.
- Nq of Terzaghi: the task text gives `exp(2 (3 pi/4 - phi/2) tan phi)/(2 cos^2(pi/4 + phi/2))`; this is
  written as `exp((3 pi/2 - phi) tan phi)/(1 - sin phi)` (equal by an identity). The value at 30 degrees agrees
  with Table 5-2 (22).
- Table 5-4 prints 0.67 for the local shear reduction; the setting default is the fraction 2/3.
- Figure 5-5 prints for Terzaghi Ng the approximation `2 (Nq + 1) tan phi/(1 + 0.4 sin(4 phi))`; the library
  interpolates the printed table as the task says. At 30 degrees the approximation gives about 20.1, the table 20.
- Table 5-6 prints a column "phi' > 10 degrees" and one for phi = 0, with no column for 0 to 10 degrees. The
  library uses the phi > 0 column for every phi above 0; the factors sq and dq of the q term therefore jump at
  phi = 0 (the N values and Nc are continuous, with limit pi + 2). Table 5-7 and Table 5-8 also differ at phi = 0
  (for example sc 0.2 B/L against about 0.195 B/L).
- The printed `k` of Table 5-7 and 5-8 is Df/B below 1 and atan(Df/B) from 1; the two meet with a step at 1, and
  the library keeps the printed form. Meyerhof uses k = Df/B.
- Table 5-7 prints the shape factor of an inclined load as `0.2 ic (B/L)`, which is 0 for H = 0; the library uses
  `0.2 (B/L)` for H = 0 and the inclined form for H above 0.

## Left out, with the reason (gaps)

- Vesic Ng: Figure 5-5 prints no equation for it (it prints the Terzaghi, Meyerhof and Hansen Ng only), so no set
  was added. The planner check 22.4024862711 (2 (Nq + 1) tan phi at 30 degrees with Nq 18.4011222187) is not
  from a printed equation.
- The other columns of Table 5-2 (Nc, Nq, Ng of Meyerhof and Hansen) are not shipped: the functions use the
  formulas.
- The shape factors of Terzaghi between square and continuous (interpolation by B/L): the table prints only the
  three shapes; `TerzaghiShape` has those three.
- Eq. 5-8 and 5-9 (effective footing) and the equations of the net pressure are on pages that this task did not
  read; `effective_footing` follows the formula named in the task text and the factor of safety is derived from
  the definition. The groundwater cases are derived from hydrostatic pressure; Figure 5-6 text was read, the
  figure itself was not used as a source of numbers.
- Hansen with the horizontal load along both directions at once (the shape factors with iγL and iγB both
  not 1): the function takes H along `b`; the other direction is a call with `b` and `l` swapped.
- The seam rule of `spec/uncertainty.md` is not applied: the Terzaghi Ng corners (at each node of the table),
  the step of Hansen `k` at Df/B = 1, the branch switches at phi = 0, theta = 0 and H = 0, and the corners of the
  groundwater cases give the derivative of the branch that applies at the nominal point. The value is
  continuous at the groundwater corners and the Ng nodes; it is not at the other switches.
- The depth factors of Hansen use the effective B given by the caller; the source says to use the actual
  dimensions to be conservative: pass the actual `b` for the depth and accept the effective `b` in the width
  term only through a separate call. No separate argument was added.
- Local shear with the variable reduction of Vesic (1973) and the compressibility factors (Table 5-4): not
  implemented (a relation of Dr and a rigidity index, outside this task).
