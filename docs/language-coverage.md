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

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
