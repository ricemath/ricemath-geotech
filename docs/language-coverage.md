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

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
