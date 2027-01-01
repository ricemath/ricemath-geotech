# Language coverage

Each language package has the functions of the C library. A function that a package does not have yet
is in `tools/language_gaps/LANGUAGE.txt`, which only becomes shorter. A function that a package cannot
have has a row in the table below, with the technical reason. An empty table means that no function
is left out for a reason.

| language | function | reason |
| --- | --- | --- |
| ada | settings_apply_yaml | the name is Ricemath_Geotech.Settings.Apply_Yaml |
| ada | settings_default | the name is Ricemath_Geotech.Settings.Default |
| ada | settings_fingerprint | the name is Ricemath_Geotech.Settings.Fingerprint |
| ada | settings_get | the name is Ricemath_Geotech.Settings.Get |
| ada | settings_info | the name is Ricemath_Geotech.Settings.Info |
| ada | settings_info_count | the name is Ricemath_Geotech.Settings.Info_Count |
| ada | settings_set | the name is Ricemath_Geotech.Settings.Set |
| ada | settings_set_fraction | the name is Ricemath_Geotech.Settings.Set_Fraction |
| ada | settings_set_named | the name is Ricemath_Geotech.Settings.Set_Named |
| ada | settings_validate | the name is Ricemath_Geotech.Settings.Validate |
| ada | settings_yaml | the name is Ricemath_Geotech.Settings.Yaml |
| perl | cyclic_stress_ratio_with_u | the C function takes four records (`rm_geotech_measured`) by value, and the Perl FFI layer passes no record by value; `cyclic_stress_ratio` with the option `std_dev` has no settings form in the C library |
| excel | groundwater_bearing_correction_with | the name is RICEMATH.GEOTECH.GROUNDWATER_BEARING_CORRECTION (optional settings argument) |
| excel | layered_vertical_stress_with | the name is RICEMATH.GEOTECH.LAYERED_VERTICAL_STRESS (optional settings argument) |
| excel | terzaghi_bearing_capacity_with | the name is RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY (optional settings argument) |
| excel | unit_weight_buoyant_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT (optional settings argument) |
| excel | unit_weight_dry_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_DRY (optional settings argument) |
| excel | unit_weight_moist_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST (optional settings argument) |
| excel | unit_weight_saturated_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED (optional settings argument) |
| excel | unit_weights_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHTS (optional settings argument) |
| r | critical_hydraulic_gradient_batch | the name is `critical_hydraulic_gradient`; numeric vector inputs are recycled |
| r | darcy_velocity_batch | the name is `darcy_velocity`; numeric vector inputs are recycled |
| r | effective_vertical_stress_batch | the name is `effective_vertical_stress`; numeric vector inputs are recycled |
| r | mohr_coulomb_shear_strength_batch | the name is `mohr_coulomb_shear_strength`; numeric vector inputs are recycled |
| r | unit_weight_dry_batch | the name is `unit_weight_dry`; numeric vector inputs are recycled |
| r | unit_weight_saturated_batch | the name is `unit_weight_saturated`; numeric vector inputs are recycled |
| r | void_ratio_from_porosity_batch | the name is `void_ratio_from_porosity`; numeric vector inputs are recycled |
| go | critical_hydraulic_gradient_batch | the pure Go package has no foreign call to amortise: a batch call of the C library exists to cross the boundary once for an array, and Go code calls the scalar function `CriticalHydraulicGradient` in a loop |
| go | darcy_velocity_batch | the pure Go package has no foreign call to amortise: a batch call of the C library exists to cross the boundary once for an array, and Go code calls the scalar function `DarcyVelocity` in a loop |
| go | effective_vertical_stress_batch | the pure Go package has no foreign call to amortise: a batch call of the C library exists to cross the boundary once for an array, and Go code calls the scalar function `EffectiveVerticalStress` in a loop |
| go | mohr_coulomb_shear_strength_batch | the pure Go package has no foreign call to amortise: a batch call of the C library exists to cross the boundary once for an array, and Go code calls the scalar function `MohrCoulombShearStrength` in a loop |
| go | settings_apply_yaml | the name is Settings.ApplyYAML |
| go | settings_default | the name is DefaultSettings |
| go | settings_fingerprint | the name is Settings.Fingerprint |
| go | settings_get | the name is Settings.Get |
| go | settings_info | the name is Info |
| go | settings_info_count | the count of the table is `len(Info())`; a Go slice has its own length, so no separate function exists |
| go | settings_set | the name is Settings.Set |
| go | settings_set_fraction | the name is Settings.SetFraction |
| go | settings_set_named | the name is Settings.SetNamed |
| go | settings_validate | the name is Settings.Validate |
| go | settings_yaml | the name is Settings.YAML |
| go | unit_weight_dry_batch | the pure Go package has no foreign call to amortise: a batch call of the C library exists to cross the boundary once for an array, and Go code calls the scalar function `UnitWeightDry` in a loop |
| go | unit_weight_saturated_batch | the pure Go package has no foreign call to amortise: a batch call of the C library exists to cross the boundary once for an array, and Go code calls the scalar function `UnitWeightSaturated` in a loop |
| go | void_ratio_from_porosity_batch | the pure Go package has no foreign call to amortise: a batch call of the C library exists to cross the boundary once for an array, and Go code calls the scalar function `VoidRatioFromPorosity` in a loop |
| matlab | critical_hydraulic_gradient_batch | the name is ricemath.geotech.critical_hydraulic_gradient with array inputs |
| matlab | cyclic_stress_ratio_with | the name is ricemath.geotech.cyclic_stress_ratio with the 'settings' option |
| matlab | cyclic_stress_ratio_with_u | the name is ricemath.geotech.cyclic_stress_ratio with measured inputs, two outputs and the 'settings' option |
| matlab | darcy_velocity_batch | the name is ricemath.geotech.darcy_velocity with array inputs |
| matlab | effective_vertical_stress_batch | the name is ricemath.geotech.effective_vertical_stress with array inputs |
| matlab | groundwater_bearing_correction_with | the name is ricemath.geotech.groundwater_bearing_correction with the 'settings' option |
| matlab | layered_vertical_stress_with | the name is ricemath.geotech.layered_vertical_stress with the 'settings' option |
| matlab | mohr_coulomb_shear_strength_batch | the name is ricemath.geotech.mohr_coulomb_shear_strength with array inputs |
| matlab | terzaghi_bearing_capacity_table | the name is ricemath.geotech.terzaghi_bearing_capacity with the 'calibration' option |
| matlab | terzaghi_bearing_capacity_with | the name is ricemath.geotech.terzaghi_bearing_capacity with the 'settings' option |
| matlab | unit_weight_buoyant_with | the name is ricemath.geotech.unit_weight_buoyant with the 'settings' option |
| matlab | unit_weight_dry_batch | the name is ricemath.geotech.unit_weight_dry with array inputs |
| matlab | unit_weight_dry_with | the name is ricemath.geotech.unit_weight_dry with the 'settings' option |
| matlab | unit_weight_moist_with | the name is ricemath.geotech.unit_weight_moist with the 'settings' option |
| matlab | unit_weight_saturated_batch | the name is ricemath.geotech.unit_weight_saturated with array inputs |
| matlab | unit_weight_saturated_with | the name is ricemath.geotech.unit_weight_saturated with the 'settings' option |
| matlab | unit_weights_with | the name is ricemath.geotech.unit_weights with the 'settings' option |
| matlab | void_ratio_from_porosity_batch | the name is ricemath.geotech.void_ratio_from_porosity with array inputs |

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
