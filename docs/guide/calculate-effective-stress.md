# Calculate effective stress

Subtract the water pressure from the total vertical stress.
Use `effective_vertical_stress` to get the stress carried by the soil skeleton, in Pa.

## Example

<!-- example: soil.effective_vertical_stress Pa -->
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
