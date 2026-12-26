# Fortran package

Signatures: for each C function `rm_geotech_X` the module `ricemath_geotech` has the subroutine `X` (and `X_u` /
`X_propagate` forms). Arguments in the C order; a `size_t` length is the size of the array arguments; `settings`,
`bad_index`, `stat` and `errmsg` are optional and last; in `_propagate` the optional `correlation` and `gradient`
come after the result. `X` is generic over real and `measured` arguments when both forms exist. The settings calls
are `settings_*` (see `fortran/README.md`).

Accuracy: the package calls the C library, so each number is the same as in the other languages. The replay test
compares each plain row of `tests/data/*.tsv` with a relative tolerance of 1e-9, as the WebAssembly replay does.

Left out: the environment is read by key name (a variable with an unknown name is not found); there is no origin
tracking for `settings_describe`; the batch calls take whole arrays only.
