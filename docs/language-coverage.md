# Language coverage

Each language package has the functions of the C library. A function that a package does not have yet
is in `tools/language_gaps/LANGUAGE.txt`, which only becomes shorter. A function that a package cannot
have has a row in the table below, with the technical reason. An empty table means that no function
is left out for a reason.

| language | function | reason |
| --- | --- | --- |
| perl | cyclic_stress_ratio_with_u | the C function takes four records (`rm_geotech_measured`) by value, and the Perl FFI layer passes no record by value; `cyclic_stress_ratio` with the option `std_dev` has no settings form in the C library |

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
