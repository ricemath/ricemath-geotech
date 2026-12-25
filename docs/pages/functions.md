# Types and functions

Later tasks add the functions of soil mechanics here. The types:

- `Error`: `OutOfRange { argument }` and `NotFinite { argument }`.
- `Measured<f64>`: a value and a standard deviation (`new`, `exact`, `value`, `std_dev`).
- `Uncertain<T>`: a result with its standard deviation and an optional `Warning`.
- `Propagated<T, N>` and `Budget<T>`: the results of the `_propagate` and `_budget` forms.
- `UncertainError`, `Unavailable` and `Field<T>`: errors and outputs that cannot give a standard deviation.
- `linear_from_log10` and `log10_from_linear`: change between a value in log10 (dex) and a linear value.

```rust
use ricemath_geotech::uncertain::{linear_from_log10, Measured};
let (value, low, high) = linear_from_log10(Measured::new(2.0, 0.1).unwrap());
assert!(low < value && value < high);
```
