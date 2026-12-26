# Calibration sets

Rule: a set holds the coefficients of one relation from one source, with the key, the citation, the scatter
and the range. Where two sources differ, each is its own named set; the documentation says which source each set
follows and does not say which is right.

## `ufc_table_5_2`

The Terzaghi column of the bearing capacity factor Ng from Table 5-2 of UFC 3-220-20 (16 January 2025), printed
page 289. The coefficients are `ng_terzaghi.<degrees>` for 0 to 20 degrees in steps of 2 and 21 to 50 degrees in
steps of 1 (41 values, as printed with two or three digits). The table gives no standard deviation and no scatter
(both 0). Valid range: friction angle 0 to 50 degrees (`valid_min.phi`, `valid_max.phi` in radians). The source
says that the values come from an approximation of Coduto et al. (2016) and that large values are rounded. The
set is data that a function takes as an argument (`UfcTable52`, `terzaghi_bearing_capacity_table`); it has no
field in `Settings`, and config text cannot select it. The function interpolates ln Ng between the nodes and is
linear from 0 between 0 and 2 degrees. The other columns of the table are not shipped; the Meyerhof and
Hansen functions compute their N values from formulas.

The module `wall` ships no calibration set: its formulas hold no fitted number.

The module `settlement` ships no calibration set: its formulas hold no fitted number. The constants 1.781 and 0.933 of
`degree_of_consolidation_hand` are the short form of the task text, as exact fractions; the function documentation
gives the measured difference from the series. The Ada functions of this module give the same values.

## `nceer_msf_lower` and `nceer_msf_upper`

The exponent n of the magnitude scaling factor MSF = (M/7.5)^n from section 2.4.1 and Eq. 2.13 of NIST GCR 99-777
(PB99117897). The lower set has n = -2.56 (the lower bound of the range of the 1996 NCEER workshop; the report
uses it for each magnitude). The upper set has n = -3.3 (the upper bound of that range, stated for magnitude at or
below 7.5). Each has one coefficient, `n`, with standard deviation 0. The source gives no scatter. Each set is data
that a function takes as an argument (`MsfSet`); it has no field in `Settings`.

The calibration sets of the library are named by key in each language. In Excel (Office.js), give a row with the
key and the name of the set in the `settings` argument, for example `constants` and `codata2022`; see `excel/README.md`.
The Java package (`java/`) takes a set by its key: `terzaghiBearingCapacityTable(settings, setKey, ...)` and
`magnitudeScalingFactorSet(m, setKey)`. An unknown key throws `GeotechException` with the kind `UnknownSet`.

Go: the soil, wall, settlement, slope, pile and liquefaction modules use no calibration set. The bearing module has one: the set `ufc_table_5_2` is `geotech.UfcTable52Default()` (or `geotech.UfcTable52ByKey(key)`) and goes into `TerzaghiBearingCapacityTable`. The named exponents of the magnitude scaling factor are `geotech.NCEERLower` and `geotech.NCEERUpper`. The sets of constants are there: `geotech.ConstantsKeys()`, `geotech.ConstantsByKey(key)` and `s.SetNamed("constants", key)`.


In C# a calibration set goes in by its key: `Geotech.TerzaghiBearingCapacityTable(setKey, ...)` and
`Geotech.MagnitudeScalingFactorSet(m, setKey)`. An unknown key throws `GeotechException` with the kind
`CfgUnknownSet`. See csharp/README.md.

A calibration set that a function takes as a key (a text) has the same key in Python, JavaScript, Fortran and COBOL, for example `magnitude_scaling_factor_set(m, set_key, ...)` and `terzaghi_bearing_capacity_table`. The Fortran package is in `fortran/README.md`.

In Perl, `Math::RiceMath::Geotech::Settings->set('<field>', '<set key>')` chooses a calibration set by its key. See perl/README.md.

The MATLAB and GNU Octave package (matlab/) does not take a calibration set by name yet:
`terzaghi_bearing_capacity_table` and `magnitude_scaling_factor_set` are not in it.

In Ada, `Ricemath_Geotech.Bearing.Terzaghi_Bearing_Capacity_Table` takes a set of Table 5-2; `Ufc_Table_5_2` is the
printed set (`ufc_table_5_2`). Other calibration sets are not in Ada yet. See ada/README.md.
Excel XLL: the function `TERZAGHI_BEARING_CAPACITY_TABLE` of the add-in takes a calibration set key.
