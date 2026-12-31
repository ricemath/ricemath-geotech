# Find the active earth pressure coefficient

Use the friction angle and backfill slope to find the Rankine active coefficient.
`rankine_ka` returns a dimensionless coefficient, not a force.

## Example

<!-- example: wall.rankine_ka dimensionless -->
```rust
use ricemath_geotech::wall::rankine_ka;

fn main() -> Result<(), ricemath_geotech::Error> {
    // Inputs use the SI units in the table below.
    let result = rankine_ka(0.5235987755982989, 0.0)?;
    println!("{result:.6} dimensionless");
    Ok(())
}
```
```output
0.333333 dimensionless
```

```python
import pyrmathgeotech as g

# Inputs use the SI units in the table below.
result = g.rankine_ka(0.5235987755982989, 0.0)
print(f"{result:.6f} dimensionless")
```
```output
0.333333 dimensionless
```
<!-- /example -->

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `phi` | rad | finite, 0 <= phi <= pi/2 | `OutOfRange` |
| `beta` | rad | finite, 0 <= beta <= phi | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for an invalid angle.
Python raises `ValueError` for that angle.
Check angle units and ensure the backfill slope does not exceed friction.
`NotFinite` reports a non-finite result; check the limiting geometry.

## Pitfalls

Convert degrees to radians before calling.
The level backfill case has `beta = 0`.
At `beta = phi`, the uncertainty form reports `Unavailable` for the derivative.
The coefficient alone does not include water pressure or wall stability.
Use `f64`, rather than `f32`.

## Related

[Functions](../pages/functions.md#earth-pressure-and-walls) lists `rankine_kp` and `rankine_lateral_force`.
[Effective stress](calculate-effective-stress.md) explains the water pressure correction.
[Uncertainty forms](../../spec/uncertainty.md) describes `rankine_ka_u`.
[Guide index](index.md).
