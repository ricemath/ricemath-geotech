# Convert porosity to void ratio

Divide porosity by the solid fraction to get void ratio.
Use `void_ratio_from_porosity` with porosity as a fraction, not a percentage.

## Example

<!-- example: soil.void_ratio_from_porosity dimensionless -->
<!-- /example -->

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `porosity` | 1 | finite, 0 <= porosity < 1 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for an invalid porosity.
Python raises `ValueError` for that input.
Convert a percentage to a fraction before retrying.

## Pitfalls

Porosity is pore volume divided by total volume.
Void ratio is pore volume divided by solid volume.
Zero porosity gives zero void ratio; porosity equal to one is rejected.
The result grows near that excluded upper limit.
Use `f64`, rather than `f32`.

## Related

[Functions](../pages/functions.md#soil) lists `porosity_from_void_ratio` for the reverse call.
[Settlement](estimate-consolidation-settlement.md) uses an initial void ratio.
[Uncertainty forms](../../spec/uncertainty.md) describes `void_ratio_from_porosity_u`.
[Guide index](index.md).
