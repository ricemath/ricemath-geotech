<!-- user-page -->
# ricemath_geotech for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Geotechnical engineering functions in Ada 2022: a port of the Rust crate `ricemath-geotech`, not a binding. It uses no C library and raises no exception for a bad input. At present the Ada library has the modules `soil` (phase relations, effective stress, seepage and shear strength), `slope` (infinite slope and the method of slices), `bearing` (bearing capacity of shallow foundations), `settlement` (stress under loads, consolidation and settlement), `wall` (earth pressure and retaining walls), `pile` (axial pile capacity) and `liquefaction` (cyclic stress ratio and factor of safety), the settings record and the types for uncertain numbers. The other modules are open and are added in later releases.

## Install

Build from the source folder with GNAT and `gprbuild`, or with Alire:

```sh
cd ada
gprbuild -P ricemath_geotech.gpr      # library in ada/lib
```

In your own project: `with "path/to/ada/ricemath_geotech.gpr";`. With Alire, pin the folder: `alr with ricemath_geotech --use=path/to/ada`.

## Example

```ada
with Ada.Text_IO;
with Ricemath_Geotech;           use Ricemath_Geotech;
with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Soil;

procedure Example is
   Dry : constant Result := Soil.Unit_Weight_Dry (2.7, 0.6);
   Unc : constant Uncertain_Result :=
     Soil.Unit_Weight_Dry_U (Settings.Default, (2.7, 0.05), (0.6, 0.02));
   Bad : constant Result := Soil.Void_Ratio_From_Porosity (1.5);
begin
   Ada.Text_IO.Put_Line ("dry unit weight:" & Long_Float'Image (Dry.Value));
   Ada.Text_IO.Put_Line ("std dev:" & Long_Float'Image (Unc.Output.Std_Dev));
   Ada.Text_IO.Put_Line
     (Status_Kind'Image (Bad.Status) & ": " & Argument_Name (Bad) & " - " & Reason (Bad.Status));
end Example;
```

Output:

```text
dry unit weight: 1.65487218750000E+04
std dev: 3.69739159976058E+02
OUT_OF_RANGE: porosity - the argument is outside its allowed range
```

## How to read an error

A function gives a `Result` with `Status`, `Argument` and `Value`. `Status` is `Ok` or the kind of error. `Argument_Name (R)` is the name of the input at fault, as in the Rust crate (for example `porosity`). `Reason (Status)` is one line of words. When `Status` is not `Ok`, `Value` is 0 and must not be used.

## How to give an uncertainty

A `Measured` is a value and a standard deviation: `(2.7, 0.05)`; `Exact (2.7)` has standard deviation 0. The `_U` form takes one `Measured` for each input and gives an `Uncertain_Result` with `Output.Value`, `Output.Std_Dev` and `Output.Warning` (`Near_Limit` when the value plus or minus 2 standard deviations leaves the range of an input). The `_Propagate` form takes `Values` and `Std_Dev` arrays, with a `Correlation` matrix when the inputs are correlated, and gives the gradient in `Gradient`. A negative standard deviation gives `Bad_Std_Dev`; a standard deviation that cannot be given (an infinite derivative, or an input within two standard deviations of a step in the formula) gives `Unavailable`; a matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite gives `Bad_Correlation`.

## Settings

`Ricemath_Geotech.Settings.Settings_Type` has the fields `Unit_Weight_Water` (9806.65 N/m^3), `Local_Shear_Fraction` (2/3) and `Equivalent_Stress_Fraction` (0.65), each a `Measured`. `Settings.Default` has the defaults. A function that uses a setting has a `_With` form that takes the record first. The record `Settings.Msf_Set` holds the exponent of a named magnitude scaling set (`Settings.Nceer_Lower`, `Settings.Nceer_Upper`). Settings text is supported by `Settings.Apply_Yaml`; file and environment loaders are not provided.

### Settings by name and YAML text

`Settings.Default` is the default record. `Settings.Get` and `Settings.Set` read and change a
numeric key (including the suffix `_sd`). `Settings.Set_Fraction` accepts signed 64-bit integers
with magnitudes at most 2^53 and a positive denominator. `Settings.Set_Named` selects
`constants: codata2022`. The `Constants` array holds the physical constants in SI units,
indexed by `Settings_Data.Constant_Id`.

Each operation returns a `Config_Result`: `Success` or an error, and `Line` for YAML errors.
A failed write leaves the original record unchanged. `Settings.Validate` checks all numeric fields.
`Settings.Apply_Yaml` reads the YAML subset described in `spec/settings.md`, including nested
constants, fractions, quoted values and comments; `Applied` gives the number of applied entries.
It reads only the text supplied by the caller. File and environment loaders are not provided.
`Settings.Yaml` writes canonical YAML and `Settings.Fingerprint` returns its 64-bit FNV-1a fingerprint.

`Settings.Info_Count` gives the number of setting descriptions. `Settings.Info (Index, Field)`
uses one-based indices and fields `Key`, `Unit_Name`, `Citation`, `Locator` and `Description`
from `Settings_Data`. `Settings.Info_Exact` describes whether the default is exact.
An out-of-range metadata index returns an empty string and a false exact flag.

### Soil batches

The following procedures are in `Ricemath_Geotech.Soil`. Each input is a `Real_Array`;
the caller supplies an `in out Real_Array` for `Output`, a `Result` for `Item`, and a
`Natural` for `Bad_Index`. Water-weight procedures take `Settings_Type` first.

| Procedure | Inputs |
|---|---|
| `Void_Ratio_From_Porosity_Batch` | porosity |
| `Effective_Vertical_Stress_Batch` | total stress, pore pressure |
| `Darcy_Velocity_Batch` | permeability, gradient |
| `Critical_Hydraulic_Gradient_Batch` | specific gravity, void ratio |
| `Unit_Weight_Dry_Batch` | settings, specific gravity, void ratio |
| `Unit_Weight_Saturated_Batch` | settings, specific gravity, void ratio |
| `Mohr_Coulomb_Shear_Strength_Batch` | cohesion, effective stress, friction angle |

Arrays may have different lower bounds but must have equal lengths. Empty arrays succeed.
A length mismatch gives `Out_Of_Range` with argument `length` before writing any output.
A scalar error stops the batch and preserves the failing output and its suffix; `Bad_Index`
is the index in the first input array. It is zero on success or a length mismatch.
Results have the same bits and units as the scalar calls.

## Functions

Module `Ricemath_Geotech.Soil`. Units are SI: m, m^3, kg, N/m^3, Pa, s; angles in radians. Each function has the plain call; `_With` where it uses the unit weight of water; `_U` and `_Propagate` for the functions with a fixed number of real inputs.

| Function | Inputs | Result |
|---|---|---|
| `Void_Ratio_From_Porosity` | porosity n (0 up to, not including, 1) | void ratio e = n/(1 - n) |
| `Porosity_From_Void_Ratio` | void ratio e (0 or more) | porosity n = e/(1 + e) |
| `Void_Ratio_From_Volumes` | void volume, solid volume (m^3) | e = Vv/Vs |
| `Porosity_From_Volumes` | void volume, total volume (m^3) | n = Vv/Vt |
| `Degree_Of_Saturation` | water volume, void volume (m^3) | S = Vw/Vv (0 to 1) |
| `Water_Content` | water mass, solid mass (kg) | w = Mw/Ms |
| `Saturation_From_Water_Content` | w, Gs, e | S = w Gs/e (above 1 is an error) |
| `Unit_Weight_Dry`, `_With` | Gs, e | N/m^3 |
| `Unit_Weight_Moist`, `_With` | Gs, e, saturation S | N/m^3 |
| `Unit_Weight_Saturated`, `_With` | Gs, e | N/m^3 |
| `Unit_Weight_Buoyant`, `_With` | Gs, e | N/m^3 |
| `Unit_Weights`, `_With`, `_U` | Gs, e, S | dry, moist, saturated and buoyant unit weight |
| `Relative_Density_Value`, `_U`, `_Propagate` | e, e_max, e_min | Dr = (e_max - e)/(e_max - e_min); the value is not cut |
| `Relative_Density` | e, e_max, e_min | the value and the flag `Outside_Limits` |
| `Effective_Vertical_Stress` | total stress, pore pressure (Pa) | sigma' = sigma - u, Pa |
| `Layered_Vertical_Stress`, `_With` | thickness and unit weight arrays, water depth, depth z | total, pore and effective stress, Pa (no `_U`: the inputs are arrays) |
| `Darcy_Velocity` | permeability k (m/s), gradient i | v = k i, m/s |
| `Darcy_Flow` | k, i, area (m^2) | q = k i A, m^3/s |
| `Seepage_Velocity` | k, i, porosity n | k i/n, m/s |
| `Darcy_Seepage`, `_U` | k, i, area, porosity | velocity, flow and seepage velocity |
| `Equivalent_Permeability` | thickness and permeability arrays | along and across the layers, m/s (no `_U`: the inputs are arrays) |
| `Critical_Hydraulic_Gradient` | Gs, e | (Gs - 1)/(1 + e) |
| `Exit_Gradient_Safety` | critical gradient, exit gradient | the ratio ic/ie |
| `Mohr_Coulomb_Shear_Strength` | cohesion c, effective stress sigma' (Pa), friction angle phi (rad) | c + sigma' tan(phi), Pa |
| `Mohr_Coulomb_Safety` | major stress, minor stress, cohesion (Pa), friction angle (rad) | radius of the strength circle over the radius of the stress circle; below 1 the circle crosses the line |


### Wall

Module `Ricemath_Geotech.Wall`. Units are SI: m, N/m^3, Pa, N per m of wall, N m per m of wall; angles in radians. No function of this module uses a setting, so there is no `_With` form. Each function with a fixed number of real inputs has the plain call, `_U` and `_Propagate`. In the Ada names the friction angle `delta` is `Delta_Angle`.

| Function | Inputs | Result |
|---|---|---|
| `Rankine_Ka`, `Rankine_Kp` | friction angle phi, backfill slope beta (rad; beta not above phi) | active or passive coefficient |
| `Rankine_Coefficients` | phi, beta | Ka and Kp (plain call only) |
| `Rankine_Tension_Crack_Depth`, `_U`, `_Propagate` | cohesion c (Pa), unit weight gamma (N/m^3), Ka | 2 c/(gamma sqrt(Ka)), m |
| `Rankine_Lateral_Force`, `Rankine_Lateral_Force_U`, `_Propagate` | k, gamma, height h (m), c, surcharge (Pa), active or passive | pressure at the top and bottom (Pa), force and height of its line of action (m), with the tension zone kept and left out. `_U` and `_Propagate` take the output to differentiate (`Wall.Top_Pressure`, `Bottom_Pressure`, `Force_Kept`, `Arm_Kept`, `Force_Cut`, `Arm_Cut`). An arm that is not defined has its `Has_Arm_` flag False |
| `Coulomb_Ka`, `Coulomb_Kp` | phi, delta (`Delta_Angle`, wall friction), beta, theta (angle of the wall back from the vertical) | Coulomb coefficients |
| `Coulomb_Coefficients` | phi, delta, beta, theta | Ka and Kp (plain call only) |
| `At_Rest_Coefficient` | phi, overconsolidation ratio (1 or more) | K0 = (1 - sin phi) OCR^(sin phi) |
| `Mononobe_Okabe_Ka`, `Mononobe_Okabe_Kp` | phi, delta, beta, theta, horizontal and vertical seismic coefficients kh, kv (in gravity) | seismic coefficients; `phi-beta-psi` is the argument of the error when there is no equilibrium |
| `Mononobe_Okabe_Force` | the same, and gamma (N/m^3), height h (m) | 0.5 gamma H^2 (1 - kv) K, N per m |
| `Overturning_Safety_Factor` | resisting moment, overturning moment (N m per m) | Mr/Mo |
| `Sliding_Safety_Factor` | vertical force, base friction angle (rad), adhesion (Pa), base width b (m), passive force, horizontal force (N per m) | (V tan(delta_b) + c_a B + Pp)/H |
| `Eccentricity` | b, resisting moment, overturning moment, vertical force | e = B/2 - (Mr - Mo)/V, m; positive toward the toe |
| `Base_Pressure_Max`, `Base_Pressure_Min` | vertical force (N per m), b (m), eccentricity e (m) | largest and smallest pressure under the base, Pa (the smallest is 0 for partial contact) |
| `Retaining_Wall_Stability` | an array of `Wall_Force` (vertical, horizontal, arm_x, arm_y), b, base friction, adhesion, passive force | the sums, moments, safety factors, eccentricity and pressures (plain call only: the number of forces is not fixed) |

Not in Ada: use a loop (the array calls, `_batch`).

### Slope (`Ricemath_Geotech.Slope`)

Angles in rad, unit weights in N/m^3, stresses in Pa, lengths in m. Each function has the plain call, `_U` and `_Propagate`.

| Function | Inputs | Result |
|---|---|---|
| `Infinite_Slope_Safety` | slope angle beta (rad, above 0 and below pi/2), depth h, unit weight gamma, cohesion c, friction angle phi | factor of safety c/(gamma h cos^2(beta) tan(beta)) + tan(phi)/tan(beta) |
| `Infinite_Slope_Safety_Water` | beta, h, gamma above the water, gamma_sat, gamma_w, c, phi, water height ratio m (0 to 1) | factor of safety with seepage parallel to the slope |

### Method of slices (`Ricemath_Geotech.Slope.Slices`)

A `Slice` has `Weight` (N per m), `Width` (m), `Alpha` (rad, base angle), `U` (pore pressure, Pa), `C` (Pa) and `Phi` (rad). A `Slice_Array` is a list of slices.

| Function | Inputs | Result |
|---|---|---|
| `Fellenius_Slices`, `_U`, `_Propagate` | slices (and a standard deviation for each value of each slice) | factor of safety of the ordinary method; `_Propagate` gives the gradient for each value |
| `Bishop_Simplified_Slices`, `_U`, `_Propagate` | slices, maximum iterations, relative tolerance | `Bishop_Result`: `Factor`, `Iterations`, `Converged`, `Low_M_A` (a divisor m_a is below 0.2) |
| `Circle_Slices` | height, beta, circle centre (xc, yc) and radius, x_left, x_right, gamma, c, phi, pore pressure ratio ru, an array to fill | fills the slices of a circle through a slope; the status is in `Item` |

### Pile (`Ricemath_Geotech.Pile`)

Forces in N, stresses in Pa, lengths in m, angles in rad. Each function has the plain call, `_U` and `_Propagate`, except `Pile_Total_Capacity`.

| Function | Inputs | Result |
|---|---|---|
| `Pile_Alpha_Side` | alpha, undrained strength cu, perimeter p, segment length l | alpha cu p l |
| `Pile_Beta` | k, interface friction angle delta (0 up to pi/2) | beta = k tan(delta) |
| `Pile_Beta_Side` | beta, average effective stress, p, l | beta sigma' p l |
| `Pile_Tip` | area, c, Nc, sigma', Nq | area (c Nc + sigma' Nq) |
| `Pile_Total_Capacity` | array of side resistances, tip resistance | the sum (no `_U`: add the variances yourself) |
| `Pile_Allowable_Load` | ultimate load, factor of safety | Q/FS |
| `Pile_Alpha_Transition` | su, reference pressure pa, coefficient, exponent | coefficient (su/pa)^exponent |
| `Pile_Block_Capacity` | b, l, z, side shear, base resistance | 2 (b + l) z side shear + b l base resistance |
| `Pile_Group_Capacity` | number of piles n (1 or more), single capacity, efficiency (0 to 1), block capacity | the smaller of n single efficiency and the block capacity |

### Liquefaction (`Ricemath_Geotech.Liquefaction`)

| Function | Inputs | Result |
|---|---|---|
| `Cyclic_Stress_Ratio`, `_With`, `_U`, `_With_U`, `_Propagate` | a_max/g, total stress, effective stress (Pa), stress reduction r_d (0 to 1); the setting `Equivalent_Stress_Fraction` | CSR = fraction (a_max/g) (sigma/sigma') r_d. The `_Propagate` form takes the fraction as its first value |
| `Magnitude_Scaling_Factor`, `_U`, `_Propagate` | magnitude M, exponent n | (M/7.5)^n |
| `Magnitude_Scaling_Factor_Set` | M, a set (`Settings.Nceer_Lower` or `Settings.Nceer_Upper`) | the factor with the exponent of the set; M above the range of the set is an error |
| `Liquefaction_Safety`, `_U`, `_Propagate` | CRR for M 7.5, MSF, CSR | CRR MSF / CSR |

Not in Ada: use a loop. The array calls (`_batch`) of these modules (for example `Pile_Alpha_Side_Batch`) are not in Ada.

## Bearing capacity

Module `Ricemath_Geotech.Bearing`. Units are SI: m, N/m^3, Pa, N; angles in radians. Each function has the plain call; `_With` where it uses a setting; `_U` and `_Propagate` for the inputs that are plain numbers. A bearing capacity function gives a `Bearing_Result` with `Q_Ult` and the terms `Term_C`, `Term_Q`, `Term_G`, the factors `Nc`, `Nq`, `Ng` and the products of the other factors `Pc`, `Pq`, `Pg`. The factors of one method are never used with another.

| Function | Inputs | Result |
|---|---|---|
| `Terzaghi_Bearing_Capacity`, `_With`, `_Table`, `_U`, `_Propagate` | c, q (Pa), gamma (N/m^3), b (m), phi (rad, 0 up to, not including, pi/2), `Shape` (`Continuous`, `Square` or `Circular`), `Local_Shear` | `Bearing_Result`; `_With` uses `Local_Shear_Fraction`; `_Table` takes a set of Table 5-2 (`Ufc_Table_5_2` is the printed set); a phi above 50 degrees gives the warning `Outside_Calibration` in `_U` and `_Propagate` |
| `Meyerhof_Bearing_Capacity`, `_U`, `_Propagate` | c, q, gamma, b and l (m, l at least b, an infinite l is a strip), df (m), phi, theta (load inclination, rad) | `Bearing_Result` (Table 5-6) |
| `Hansen_Bearing_Capacity`, `_U`, `_Propagate` | c, q, gamma, b, l, df, phi, v and h (N), ca (Pa), eta and beta (rad) | `Bearing_Result` (Tables 5-7 and 5-8) |
| `General_Bearing_Capacity`, `_U`, `_Propagate` | c, q, gamma, b, Nc, Nq, Ng, Pc, Pq, Pg | `Bearing_Result`: q_ult = c Nc Pc + q Nq Pq + 0.5 gamma b Ng Pg |
| `Groundwater_Bearing_Correction`, `_With`, `_U`, `_Propagate` | gamma, gamma_sat (N/m^3), df, b, dw (m) | `Groundwater_Result` with `Surcharge` (Pa) and `Weight` (N/m^3); `_U` and `_Propagate` give a `Groundwater_Uncertain` with both outputs |
| `Effective_Footing`, `_U`, `_Propagate` | b, l, e_b, e_l (m) | `Footing_Result` with `B` = b - 2 e_b and `L` = l - 2 e_l; `_U` and `_Propagate` give a `Footing_Uncertain` |
| `Gross_Factor_Of_Safety`, `_U`, `_Propagate` | q_ult, q_applied (Pa) | q_ult/q_applied |
| `Net_Factor_Of_Safety`, `_U`, `_Propagate` | q_ult, q_applied, q0 (Pa) | (q_ult - q0)/(q_applied - q0) |

Not in Ada: use a loop for the array calls (`_batch`) of these functions.

## Settlement functions

Module `Ricemath_Geotech.Settlement`. Units are SI: m, s, Pa; no function uses a setting, so no function has a `_With` form. Each function has the plain call, `_U` and `_Propagate` (with an optional `Correlation` matrix). The array calls (`_batch`) are not in Ada: use a loop.

| Function | Inputs | Result |
|---|---|---|
| `Point_Load_Stress` | load, horizontal distance r, depth z (m) | Boussinesq vertical stress under a point load, Pa |
| `Line_Load_Stress` | load per metre, horizontal distance x, depth z | stress under a line load, Pa |
| `Strip_Load_Stress` | q (Pa), x from the centre line, depth z, width b (m) | stress under a strip load, Pa |
| `Circular_Load_Stress` | q (Pa), depth z, radius a (m) | stress under the centre of a circle, Pa |
| `Circular_Load_Stress_At` | q (Pa), depth z, distance r from the centre, radius a (m) | stress at the distance r, Pa (an integral over the angle) |
| `Rectangular_Corner_Stress` | q (Pa), b, l, depth z (m) | stress under the corner of a rectangle, Pa |
| `Rectangular_Load_Stress` | q (Pa), b, l, point x, y, depth z (m) | stress under any point, by four signed corners, Pa |
| `Primary_Consolidation_Settlement` | h, e0, cc, cr, sigma0, d_sigma (Pa), pc (Pa) | primary settlement, m (`pc` below `sigma0` is an error) |
| `Consolidation_Time_Factor` | cv (m^2/s), t (s), drainage path h_dr (m) | T = cv t / h_dr^2 |
| `Degree_Of_Consolidation` | time factor Tv | average degree of consolidation U (0 to 1) |
| `Time_Factor_From_Degree` | U (0 up to, not including, 1) | the time factor Tv |
| `Degree_Of_Consolidation_At_Depth` | z/H (0 to 2), Tv | degree of consolidation at a depth |
| `Degree_Of_Consolidation_Hand` | Tv | the two short hand forms of U |
| `Immediate_Elastic_Settlement` | q (Pa), b (m), Es (Pa), Poisson ratio nu (0 to 0.5), influence factor | q b (1 - nu^2) I / Es, m |
| `Corner_Influence_Factor` | l/b | influence factor of a flexible rectangle (corner) |
| `Centre_Influence_Factor` | l/b | influence factor of a flexible rectangle (centre) |
| `Secondary_Compression_Settlement` | c_alpha, e_p, h (m), t1, t2 (s) | Ca h/(1 + ep) log10(t2/t1), m |

Not in Ada: use a loop (the array calls `_batch` of these functions).

## Release notes

- 0.1.0: first Ada release: module `soil`, the settings record, the types and propagation of uncertain numbers.
- Module `bearing` with the plain, `_With`, `_Table`, `_U` and `_Propagate` forms.
- Module `wall`: the earth pressure coefficients, the lateral force and the stability of a gravity wall.
- Next: module `bearing`.
- Module `settlement`: the plain, `_U` and `_Propagate` forms of all its functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
