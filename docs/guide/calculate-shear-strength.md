# Calculate shear strength

Add cohesion to effective normal stress times the tangent of the friction angle.
Use `mohr_coulomb_shear_strength` to get the Mohr-Coulomb strength in Pa.

## Example

<!-- example: soil.mohr_coulomb_shear_strength Pa -->
```rust
use ricemath_geotech::soil::mohr_coulomb_shear_strength;

fn main() -> Result<(), ricemath_geotech::Error> {
    // Inputs use the SI units in the table below.
    let result = mohr_coulomb_shear_strength(10000.0, 100000.0, 0.5235987755982989)?;
    println!("{result:.6} Pa");
    Ok(())
}
```
```output
67735.026919 Pa
```

```python
import pyrmathgeotech as g

# Inputs use the SI units in the table below.
result = g.mohr_coulomb_shear_strength(10000.0, 100000.0, 0.5235987755982989)
print(f"{result:.6f} Pa")
```
```output
67735.026919 Pa
```
<!-- /example -->

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `cohesion` | Pa | finite, >= 0 | `OutOfRange` |
| `effective_stress` | Pa | finite, >= 0 | `OutOfRange` |
| `friction_angle` | rad | 0 <= angle < pi/2 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for an invalid input.
Python raises `ValueError` for that input.
Check the argument named by the error before retrying.
An overflowing result returns `NotFinite`; check stresses and angle.

## Pitfalls

Use effective normal stress on the plane, rather than total stress.
Convert degrees to radians and kPa to Pa before calling.
Zero cohesion and zero effective stress are allowed.
The upper angle limit is excluded; the tangent grows near that limit.
Use `f64`, rather than `f32`.

## Related

[Effective stress](calculate-effective-stress.md) explains the water pressure correction.
[Functions](../pages/functions.md#soil) lists `mohr_coulomb_safety` for principal stresses.
[Uncertainty forms](../../spec/uncertainty.md) describes `mohr_coulomb_shear_strength_u`.
[Guide index](index.md).
