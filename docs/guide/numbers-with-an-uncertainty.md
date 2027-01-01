# Numbers with an uncertainty

Start with the plain call: `effective_vertical_stress(total_stress, pore_pressure)`.
It subtracts pore water pressure from total stress to find the stress carried by soil grains, in Pa.

## Without uncertainty nothing changes

The plain call is unchanged: plain numbers go in and one number comes out.
Use the uncertain call when measured inputs have a known spread and you need the spread of the result.
`std_dev` means **one standard deviation**, in the same unit as the value.
It describes the spread assigned to a measurement; it is not a maximum error or a safety factor.
`std_dev` 0 means an **exact** number for this calculation, not proof that an instrument is perfect.
Rust writes that as `Measured::exact(value)` or `Measured::new(value, 0.0)`.
A standard deviation must be finite and nonnegative.

## Inputs

For a daily effective-stress check, use total stress from the overburden and pore pressure from a water-pressure reading.
Both inputs and their standard deviations are in Pa. Convert kPa to Pa before calling.
Total stress must be finite and nonnegative; pore pressure may be any finite value, including suction.
The following examples use independent measurements and print the plain result followed by the uncertain result.
The nominal result is unchanged by adding uncertainty.

Rust's `_u` form takes one `Measured(value, std_dev)` for each real input.
The `_propagate` form takes a values array, an equally sized standard-deviations array and an optional correlation matrix.
Python, JavaScript and MATLAB accept measured arguments in the plain function.
Perl and R use a `std_dev` array or list beside the plain inputs.
Excel Office.js puts all standard deviations after the values; Excel XLL puts each standard deviation next to its value.
See the package READMEs for installation before running the examples.
In Excel, the uncertain result spills across cells: Office.js gives value, standard deviation and note; XLL gives value, standard deviation, warning code and input name. An empty note means no warning.
The examples below print rounded whole Pa; Ada keeps one decimal place.

<!-- uncertainty-examples -->
### Rust

```rust
use ricemath_geotech::soil::{
    effective_vertical_stress, effective_vertical_stress_u,
};
use ricemath_geotech::uncertain::{Measured, UncertainError};
fn main() -> Result<(), UncertainError> {
    let plain = effective_vertical_stress(100000.0, 30000.0)?;
    let u = effective_vertical_stress_u(Measured::new(100000.0, 3000.0)?, Measured::new(30000.0, 4000.0)?)?;
    println!("{plain:.0} Pa");
    println!("{:.0} +/- {:.0} Pa", u.value, u.std_dev);
    Ok(())
}
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Python

```python
import pyrmathgeotech as g
plain = g.effective_vertical_stress(100000.0, 30000.0)
u = g.effective_vertical_stress(g.Uncertain(100000.0, 3000.0), g.Uncertain(30000.0, 4000.0))
print(f"{plain:.0f} Pa")
print(f"{u.value:.0f} +/- {u.std_dev:.0f} Pa")
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Go

```go
package main
import (
    "fmt"
    g "github.com/ricemath/ricemath-geotech/go"
)
func main() {
    plain, err := g.EffectiveVerticalStress(100000.0, 30000.0)
    if err != nil { panic(err) }
    total, err := g.NewMeasured(100000.0, 3000.0)
    if err != nil { panic(err) }
    pore, err := g.NewMeasured(30000.0, 4000.0)
    if err != nil { panic(err) }
    u, err := g.EffectiveVerticalStressU(total, pore)
    if err != nil { panic(err) }
    fmt.Printf("%.0f Pa\n%.0f +/- %.0f Pa\n", plain, u.Value, u.StdDev)
}
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### C

```c
#include "ricemath_geotech.h"
#include <stdio.h>
int main(void) {
    double plain;
    rm_geotech_uncertain u;
    rm_geotech_detail detail;
    if (rm_geotech_effective_vertical_stress(100000.0, 30000.0, &plain, &detail)) return 1;
    if (rm_geotech_effective_vertical_stress_u((rm_geotech_measured){100000.0, 3000.0},
        (rm_geotech_measured){30000.0, 4000.0}, &u, &detail)) return 1;
    printf("%.0f Pa\n%.0f +/- %.0f Pa\n", plain, u.value, u.std_dev);
    return 0;
}
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### JavaScript

```js
import { load, effectiveVerticalStress } from "@ricemath/geotech";
await load();
const plain = effectiveVerticalStress(100000.0, 30000.0);
const u = effectiveVerticalStress({value: 100000.0, stdDev: 3000.0}, {value: 30000.0, stdDev: 4000.0});
console.log(`${plain.toFixed(0)} Pa`);
console.log(`${u.value.toFixed(0)} +/- ${u.stdDev.toFixed(0)} Pa`);
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Perl

```perl
use strict;
use warnings;
use Math::RiceMath::Geotech qw(effective_vertical_stress);
my $plain = effective_vertical_stress(100000.0, 30000.0);
my $u = effective_vertical_stress(100000.0, 30000.0, {std_dev => [3000.0, 4000.0]});
printf "%.0f Pa\n%.0f +/- %.0f Pa\n", $plain, $u->value, $u->std_dev;
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### R

```r
library(ricemathgeotech)
plain <- effective_vertical_stress(100000.0, 30000.0)
u <- effective_vertical_stress(100000.0, 30000.0, std_dev = list(3000.0, 4000.0))
cat(sprintf("%.0f Pa\n%.0f +/- %.0f Pa\n", plain, u$value, u$std_dev))
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Matlab

```matlab
plain = ricemath.geotech.effective_vertical_stress(100000.0, 30000.0);
[v, u] = ricemath.geotech.effective_vertical_stress( ...
    ricemath.geotech.measured(100000.0, 3000.0), ricemath.geotech.measured(30000.0, 4000.0));
printf('%.0f Pa\n%.0f +/- %.0f Pa\n', plain, v, u.std_dev);
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Php

```php
<?php
require 'php/src/autoload.php';
use RiceMath\Geotech\Geotech;
use RiceMath\Geotech\Measured;
$plain = Geotech::effectiveVerticalStress(100000.0, 30000.0);
$u = Geotech::effectiveVerticalStressU(new Measured(100000.0, 3000.0),
            new Measured(30000.0, 4000.0));
printf("%.0f Pa\n%.0f +/- %.0f Pa\n", $plain, $u->value, $u->stdDev);
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Java

```java
import com.ricemath.geotech.*;
public class Example {
    public static void main(String[] args) {
        double plain = Geotech.effectiveVerticalStress(100000.0, 30000.0);
        Uncertain u = Geotech.effectiveVerticalStressU(new Measured(100000.0, 3000.0),
            new Measured(30000.0, 4000.0));
        System.out.printf(java.util.Locale.ROOT, "%.0f Pa%n%.0f +/- %.0f Pa%n",
            plain, u.value(), u.stdDev());
    }
}
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Kotlin

```kotlin
import com.ricemath.geotech.kotlin.Geotech
import com.ricemath.geotech.Measured
fun main() {
    val plain = Geotech.effectiveVerticalStress(100000.0, 30000.0)
    val u = Geotech.effectiveVerticalStressU(Measured(100000.0, 3000.0), Measured(30000.0, 4000.0))
    System.out.printf(java.util.Locale.ROOT, "%.0f Pa%n%.0f +/- %.0f Pa%n",
        plain, u.value(), u.stdDev())
}
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Swift

```swift
import Foundation
import RiceMathGeotech
let plain = try Geotech.effectiveVerticalStress(totalStress: 100000.0, porePressure: 30000.0)
let u = try Geotech.effectiveVerticalStressU(
    totalStress: Measured(100000.0, stdDev: 3000.0),
    porePressure: Measured(30000.0, stdDev: 4000.0))
print(String(format: "%.0f Pa\n%.0f +/- %.0f Pa", plain, u.value, u.stdDev))
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### C#

```csharp
using System;
using System.Globalization;
using Ricemath.Geotech;
CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
double plain = Geotech.EffectiveVerticalStress(100000.0, 30000.0);
Uncertain u = Geotech.EffectiveVerticalStressU(new Measured(100000.0, 3000.0),
            new Measured(30000.0, 4000.0));
Console.WriteLine($"{plain:F0} Pa");
Console.WriteLine($"{u.Value:F0} +/- {u.StdDev:F0} Pa");
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Visual Basic

```vb
Imports System
Imports System.Globalization
Imports Ricemath.Geotech
Module Example
    Sub Main()
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture
        Dim plain = Geotech.EffectiveVerticalStress(100000.0, 30000.0)
        Dim u = Geotech.EffectiveVerticalStressU(New Measured(100000.0, 3000.0), New Measured(30000.0, 4000.0))
        Console.WriteLine($"{plain:F0} Pa")
        Console.WriteLine($"{u.Value:F0} +/- {u.StdDev:F0} Pa")
    End Sub
End Module
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Fortran

```fortran
program example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_geotech
  implicit none
  real(c_double) :: plain
  type(uncertain) :: u
  call effective_vertical_stress(100000.0_c_double, 30000.0_c_double, plain)
  call effective_vertical_stress(measured(100000.0_c_double, 3000.0_c_double), &
      measured(30000.0_c_double, 4000.0_c_double), u)
  print '(f0.0,a)', plain, ' Pa'
  print '(f0.0,a,f0.0,a)', u%value, ' +/- ', u%std_dev, ' Pa'
end program example
```
```output
70000. Pa
70000. +/- 5000. Pa
```

### Ada

```ada
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Geotech; use Ricemath_Geotech;
with Ricemath_Geotech.Soil;
procedure Example is
   package Number_IO is new Ada.Text_IO.Float_IO (Real);
   Plain : constant Result := Soil.Effective_Vertical_Stress (100000.0, 30000.0);
   U : constant Uncertain_Result := Soil.Effective_Vertical_Stress_U ((100000.0, 3000.0), (30000.0, 4000.0));
begin
   if Plain.Status /= Ok or U.Status /= Ok then raise Program_Error; end if;
   Number_IO.Put (Plain.Value, Fore => 1, Aft => 0, Exp => 0); Put_Line (" Pa");
   Number_IO.Put (U.Output.Value, Fore => 1, Aft => 0, Exp => 0); Put (" +/- ");
   Number_IO.Put (U.Output.Std_Dev, Fore => 1, Aft => 0, Exp => 0); Put_Line (" Pa");
end Example;
```
```output
70000.0 Pa
70000.0 +/- 5000.0 Pa
```

### Cobol

```cobol
identification division.
program-id. example.
data division.
working-storage section.
copy "geotech-const.cpy".
copy "geotech-structs.cpy".
copy "geotech-args.cpy".
01 total-stress comp-2 value 100000.0.
01 pore-pressure comp-2 value 30000.0.
01 total-measured.
   02 total-value comp-2 value 100000.0.
   02 total-sd comp-2 value 3000.0.
01 pore-measured.
   02 pore-value comp-2 value 30000.0.
   02 pore-sd comp-2 value 4000.0.
01 shown pic Z(8)9.
01 shown-sd pic Z(8)9.
procedure division.
    call "rm_geotech_effective_vertical_stress" using
        by value total-stress pore-pressure by reference GT-OUT GT-DETAIL
        returning GT-STATUS
    end-call
    if GT-STATUS not = 0 move 1 to return-code goback end-if
    move GT-OUT to shown
    display function trim(shown) " Pa"
    call "rm_geotech_cobol_effective_vertical_stress_u" using
        by reference total-measured pore-measured GT-UNCERTAIN GT-DETAIL
        returning GT-STATUS
    end-call
    if GT-STATUS not = 0 move 1 to return-code goback end-if
    move GT-UNCERTAIN-VALUE to shown
    move GT-UNCERTAIN-STD-DEV to shown-sd
    display function trim(shown) " +/- " function trim(shown-sd) " Pa"
    goback.
```
```output
70000 Pa
70000 +/- 5000 Pa
```

### Excel Office.js

```excel
=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS(100000.0,30000.0)
=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_U(100000.0,30000.0,3000.0,4000.0)
```
```output
70000
70000	5000
```

### Excel XLL

```xll
=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS(100000.0,30000.0)
=RICEMATH.GEOTECH.EFFECTIVE_VERTICAL_STRESS_U(100000.0,3000.0,30000.0,4000.0)
```
```output
70000
70000	5000	0
```
<!-- /uncertainty-examples -->

## Inputs that depend on each other

Shared measurements can make inputs correlated. For example, total stress and pore pressure may both depend on the same water-level reading.
Do not assume independence in that case. Use `effective_vertical_stress_propagate` in Rust with arrays in plain-argument order and a correlation matrix.
`None` assumes independence. A matrix must be symmetric, positive semidefinite and have ones on its diagonal.
The result also contains the gradient. Positive correlation reduces uncertainty for this subtraction; negative correlation increases it.
Settings are treated as independent of the inputs and of each other; that form does not encode correlations with settings.

## Errors

Rust returns `Result`: invalid nominal inputs give `UncertainError::Plain`, and invalid standard deviations give `BadStdDev`.
An invalid correlation matrix gives `BadCorrelation`.
A successful `Uncertain` has `value`, `std_dev` and `warning`.
When an input's nominal value plus or minus two standard deviations leaves its valid range, a warning can accompany the result:
`near_limit: total_stress`. Display of a full result appends ` (warning: near_limit: total_stress)`.
A fitted relation can instead warn `outside_calibration: input_name`.
Inspect the warning even though the call succeeded.

When a needed derivative is not finite, or uncertainty crosses a discontinuity too large for propagation, the result can be unavailable.
Rust returns `UncertainError::Unavailable(Unavailable { reason })`, displayed as `unavailable: reason`.
A multi-output call can return `Err(Unavailable { reason })` for one field while the other fields remain usable.
This is different from a numerical result with `std_dev` 0.
Other packages expose these through their error/status and warning fields, described in their READMEs.

## Pitfalls

The method is **first order**: it propagates the local derivatives and covariance, not a full probability distribution.
The effective-stress example is linear, so this propagation is exact for the specified covariance.
For nonlinear formulas, large uncertainties, limits and formula seams can make the local approximation poor.
A standard deviation alone does not specify a probability distribution or a guaranteed interval.
The `_u` and `_propagate` forms combine input and setting uncertainty; a calibration's `_budget` form also reports its intrinsic scatter separately.
A scatter of zero means none was supplied, not evidence that a fitted relation has no scatter.

## Exact and measured settings

The default `unit_weight_water`, `local_shear_fraction` and `equivalent_stress_fraction` have standard deviation zero: they are exact choices in this library.
The CODATA constants `speed_of_light`, `planck_constant`, `boltzmann_constant`, `elementary_charge` and the derived `stefan_boltzmann_constant` are exact.
`constants.gravitational_constant` is measured and has a nonzero standard deviation.
Calibration coefficients carry their own standard deviations: inspect the selected set rather than treating every coefficient as measured or exact.
You can supply a setting's standard deviation through its measured field or its `_sd` configuration key.
Replacing a value in configuration without `_sd` makes that value exact for the calculation.
The plain call uses nominal settings; the uncertain form includes the uncertainty of settings that its formula actually uses.
Effective stress uses no settings, so this example needs no settings argument.

## Related

[Guide index](index.md), [effective stress](calculate-effective-stress.md),
[functions](../pages/functions.md), [settings](../pages/settings.md) and
[calibrations](../pages/calibrations.md).
