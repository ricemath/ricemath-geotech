# Language coverage

Each language package has the functions of the C library. A function that a package does not have yet
is in `tools/language_gaps/LANGUAGE.txt`, which only becomes shorter. A function that a package cannot
have has a row in the table below, with the technical reason. An empty table means that no function
is left out for a reason.

| language | function | reason |
| --- | --- | --- |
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

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
