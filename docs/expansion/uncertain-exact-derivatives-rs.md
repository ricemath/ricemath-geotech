# Exact derivatives of the remaining uncertainty form

The inventory found one caller of `src/numeric_slope.rs`:
`bearing::terzaghi_bearing_capacity_table_u`. There was no `src/generated/`
directory and no tool or generator using the helper. The helper and its module
line have been removed. No uncertainty form was removed.

The existing signature remains:

```rust,ignore
pub fn terzaghi_bearing_capacity_table_u(
    settings: &Settings,
    table: &UfcTable52,
    inputs: [Measured<f64>; 5],
    shape: TerzaghiShape,
    local_shear: bool,
) -> Result<[Uncertain<f64>; 10], UncertainError>;
```

The five inputs are cohesion, surcharge, unit weight, width and friction angle.
The ten outputs follow the fields of `Bearing`. Each derivative now follows the
same formula and exact forward chain rules as the older bearing forms. For a
log-linear table segment, with `t = (degrees - d0)/(d1 - d0)`,
`Ng = exp(log(g0) + t * (log(g1) - log(g0)))`, so its angle derivative is
`Ng * (log(g1) - log(g0))/(d1 - d0) * 180/pi`. The first segment is linear.
The local-shear transformation uses the derivative of `atan(f * tan(phi))`.
At a knot the two analytic segment derivatives are compared; if they differ,
a nonzero angle uncertainty returns `Unavailable`. Exact angles need no slope
at the knot. Plain calls and their fixtures were not changed.

`tests/uncertain_by_hand.rs` compares every output against test-only central
differences, for each input separately and together. The points derive from
`tools/oracle/bearing.py`'s existing generated data, shifted off table knots.
The 40 cases covered all three shapes and local shear. The largest relative
difference was `2.8054654155340586e-9`, below the required `1e-6`. The tests also
check bit-identical nominal results and exact versus uncertain angles at knots.

As before, this particular form propagates the five input uncertainties only;
uncertainty of the caller's table nodes and of `local_shear_fraction` is not
included. Handling seams within two standard deviations of a nominal point
continues to use the selected nominal segment, as in the earlier bearing forms.
No new public signatures, calibration values or external sources were needed.
The full gate is reserved for merge tests by the session instructions.
