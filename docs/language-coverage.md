# Language coverage

Each language package has the functions of the C library. A function that a package does not have yet
is in `tools/language_gaps/LANGUAGE.txt`, which only becomes shorter. A function that a package cannot
have has a row in the table below, with the technical reason. An empty table means that no function
is left out for a reason.

| language | function | reason |
| --- | --- | --- |
| excel | groundwater_bearing_correction_with | the name is RICEMATH.GEOTECH.GROUNDWATER_BEARING_CORRECTION (optional settings argument) |
| excel | layered_vertical_stress_with | the name is RICEMATH.GEOTECH.LAYERED_VERTICAL_STRESS (optional settings argument) |
| excel | terzaghi_bearing_capacity_with | the name is RICEMATH.GEOTECH.TERZAGHI_BEARING_CAPACITY (optional settings argument) |
| excel | unit_weight_buoyant_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_BUOYANT (optional settings argument) |
| excel | unit_weight_dry_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_DRY (optional settings argument) |
| excel | unit_weight_moist_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_MOIST (optional settings argument) |
| excel | unit_weight_saturated_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHT_SATURATED (optional settings argument) |
| excel | unit_weights_with | the name is RICEMATH.GEOTECH.UNIT_WEIGHTS (optional settings argument) |

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
