<!-- user-page -->
# Worked examples

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

These examples show calculations that engineers use to check soil, footings, walls and settlement.

## Check saturated soil weight

A soil has specific gravity 2.7 and void ratio 0.6. Both are dimensionless.

```rust
use ricemath_geotech::soil::unit_weight_saturated;
let gamma = unit_weight_saturated(2.7, 0.6).unwrap();
println!("{gamma:.1} N/m^3");
```
```python
import pyrmathgeotech as g
print(f"{g.unit_weight_saturated(2.7, 0.6):.1f} N/m^3")
```
```output
20226.2 N/m^3
```
This is the soil's weight per unit volume when its voids are full of water.

## Estimate footing bearing capacity

A strip footing is 2 m wide and 1 m deep. The soil has friction angle 32 degrees, surcharge 18 kPa and unit weight 18 kN/m^3.

```rust
use ricemath_geotech::bearing::meyerhof_bearing_capacity;
let phi = 32.0_f64.to_radians();
let q = meyerhof_bearing_capacity(0.0, 18.0e3, 18.0e3, 2.0, f64::INFINITY, 1.0, phi, 0.0).unwrap();
println!("{:.0} Pa", q.q_ult);
```
```python
import pyrmathgeotech as g
from math import inf, radians
q = g.meyerhof_bearing_capacity(0.0, 18.0e3, 18.0e3, 2.0, inf, 1.0, radians(32.0), 0.0)
print(f"{q.q_ult:.0f} Pa")
```
```output
886974 Pa
```
This is the estimated ultimate pressure for the stated Meyerhof method, not an allowable design pressure.

## Find pressure from a wall

A level sand fill has friction angle 32 degrees. Its unit weight is 18 kN/m^3 and the vertical wall is 4 m high.

```rust
use ricemath_geotech::wall::{rankine_ka, rankine_lateral_force};
let ka = rankine_ka(32.0_f64.to_radians(), 0.0).unwrap();
let f = rankine_lateral_force(ka, 18.0e3, 4.0, 0.0, 0.0, true).unwrap();
println!("{:.0} N/m at {:.3} m above base", f.force_kept, f.arm_kept.unwrap());
```
```python
import pyrmathgeotech as g
from math import radians
ka = g.rankine_ka(radians(32.0), 0.0)
f = g.rankine_lateral_force(ka, 18.0e3, 4.0, 0.0, 0.0, True)
print(f"{f.force_kept:.0f} N/m at {f.arm_kept:.3f} m above base")
```
```output
44245 N/m at 1.333 m above base
```
The result gives the lateral force per metre of wall and where it acts above the base.

## Estimate stress below a point load

A 100 kN load acts at the ground surface. Find its added vertical stress 2 m below and 1 m to the side.

```rust
use ricemath_geotech::settlement::point_load_stress;
let stress = point_load_stress(100.0e3, 1.0, 2.0).unwrap();
println!("{stress:.1} Pa");
```
```python
import pyrmathgeotech as g
print(f"{g.point_load_stress(100.0e3, 1.0, 2.0):.1f} Pa")
```
```output
6832.9 Pa
```
This is the added vertical stress at that location under the point-load model.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
