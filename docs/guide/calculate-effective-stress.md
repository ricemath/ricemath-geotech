# Calculate effective stress

Subtract the water pressure from the total vertical stress.
Use `effective_vertical_stress` to get the stress carried by the soil skeleton, in Pa.

## Example

<!-- example: soil.effective_vertical_stress Pa -->
```rust
use ricemath_geotech::soil::effective_vertical_stress;

fn main() -> Result<(), ricemath_geotech::Error> {
    // Inputs use the SI units in the table below.
    let result = effective_vertical_stress(100000.0, 30000.0)?;
    println!("{result:.6} Pa");
    Ok(())
}
```
```output
70000.000000 Pa
```

```python
import pyrmathgeotech as g

# Inputs use the SI units in the table below.
result = g.effective_vertical_stress(100000.0, 30000.0)
print(f"{result:.6f} Pa")
```
```output
70000.000000 Pa
```
<!-- /example -->

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `total_stress` | Pa | finite, >= 0 | `OutOfRange` |
| `pore_pressure` | Pa | any finite value | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for an invalid input.
Python raises `ValueError` for that input.
Check the named argument and its unit before retrying.
An overflowing subtraction returns `NotFinite`; check the stress magnitudes.

## Pitfalls

Convert kPa to Pa before the call.
A negative pore pressure represents suction and is allowed.
The result may be negative when pore pressure exceeds total stress.
Use `f64`; the library has no `f32` interface.

## Related

[Functions](../pages/functions.md#soil) includes `layered_vertical_stress` for layers.
[Shear strength](calculate-shear-strength.md) uses effective normal stress.
[Uncertainty forms](../../spec/uncertainty.md) describes `effective_vertical_stress_u`.
[Guide index](index.md).
