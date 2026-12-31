# Estimate consolidation settlement

Use layer thickness, soil indices and effective stresses to estimate compression.
`primary_consolidation_settlement` returns primary consolidation settlement in m.
It splits loading at the preconsolidation pressure when needed.

## Example

<!-- example: settlement.primary_consolidation_settlement m -->
```rust
use ricemath_geotech::settlement::primary_consolidation_settlement;

fn main() -> Result<(), ricemath_geotech::Error> {
    // Inputs use the SI units in the table below.
    let result = primary_consolidation_settlement(4.0, 0.8, 0.3, 0.05, 100000.0, 100000.0, 150000.0)?;
    println!("{result:.6} m");
    Ok(())
}
```
```output
0.102858 m
```

```python
import pyrmathgeotech as g

# Inputs use the SI units in the table below.
result = g.primary_consolidation_settlement(4.0, 0.8, 0.3, 0.05, 100000.0, 100000.0, 150000.0)
print(f"{result:.6f} m")
```
```output
0.102858 m
```
<!-- /example -->

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `h` | m | finite, >= 0 | `OutOfRange` |
| `e0` | 1 | finite, >= 0 | `OutOfRange` |
| `cc` | 1 | finite, >= 0 | `OutOfRange` |
| `cr` | 1 | finite, >= 0 | `OutOfRange` |
| `sigma0` | Pa | finite, > 0 | `OutOfRange` |
| `d_sigma` | Pa | finite, sigma0 + d_sigma > 0 | `OutOfRange` |
| `pc` | Pa | finite, >= sigma0 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for an invalid input.
Python raises `ValueError` for that input.
Check the initial and final stresses and the preconsolidation pressure.
`NotFinite` reports numerical overflow; check the stress and thickness magnitudes.

## Pitfalls

Use effective stresses in Pa and thickness in m.
The compression and recompression indices use log10, as the specification states.
A negative stress increment is allowed if the final stress stays positive.
The uncertainty form warns near the branch at `sigma0 + d_sigma = pc`.
This call gives settlement, not its time history.
Use `f64`, rather than `f32`.

## Related

[Functions](../pages/functions.md#stress-and-settlement) lists `consolidation_time_factor` and `degree_of_consolidation`.
[Effective stress](calculate-effective-stress.md) explains the stress inputs.
[Uncertainty forms](../../spec/uncertainty.md) describes `primary_consolidation_settlement_u`.
[Guide index](index.md).
