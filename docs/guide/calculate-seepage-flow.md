# Calculate seepage flow

Multiply soil permeability, hydraulic gradient and flow area to get water flow.
Use `darcy_flow` for the volume rate in m^3/s.

## Example

<!-- example: soil.darcy_flow m^3/s -->
```rust
use ricemath_geotech::soil::darcy_flow;

fn main() -> Result<(), ricemath_geotech::Error> {
    // Inputs use the SI units in the table below.
    let result = darcy_flow(1e-05, 0.5, 2.0)?;
    println!("{result:.6} m^3/s");
    Ok(())
}
```
```output
0.000010 m^3/s
```

```python
import pyrmathgeotech as g

# Inputs use the SI units in the table below.
result = g.darcy_flow(1e-05, 0.5, 2.0)
print(f"{result:.6f} m^3/s")
```
```output
0.000010 m^3/s
```
<!-- /example -->

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `permeability` | m/s | finite, > 0 | `OutOfRange` |
| `gradient` | 1 | any finite value | `OutOfRange` |
| `area` | m^2 | finite, > 0 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for an invalid input.
Python raises `ValueError` for that input.
Check positive permeability and area before retrying.
An overflowing product returns `NotFinite`; check input magnitudes.

## Pitfalls

A negative gradient gives negative flow in the chosen direction.
A zero gradient is allowed; zero permeability and zero area are rejected.
The volume rate differs from the speed through the pores.
Use SI units and `f64`, rather than `f32`.

## Related

[Functions](../pages/functions.md#soil) lists `darcy_velocity` and `seepage_velocity`.
[Effective stress](calculate-effective-stress.md) accounts for water pressure.
[Uncertainty forms](../../spec/uncertainty.md) describes `darcy_flow_u`.
[Guide index](index.md).
