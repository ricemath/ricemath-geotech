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
gives the measured difference from the series.
