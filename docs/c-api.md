# C library

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

The crate `ricemath-geotech-capi` (folder `capi/`) gives the library to C. The header is
`capi/include/ricemath_geotech.h`. It is written by `tools/gen_capi.py`; do not edit it. The Rust
functions are the reference: each C call gives the same bits as its Rust function. The function
list, formulas and units are in [pages/functions.md](pages/functions.md).

## Install

### Use a C archive

The workflow `c-release.yml` builds one archive per platform when a tag `v*` is pushed. To use one:
unpack it (`tar -xzf <archive>`; on Windows unpack the `.zip`), add the `include` folder of the
archive to the include path (`-Ipath/include`, with `#include "ricemath_geotech.h"`), and link the
static library of the archive: `cc -std=c99 -Ipath/include main.c path/lib/libricemath_geotech_capi.a -lpthread -ldl -lm -o main`.
On Windows (MSVC) link `ricemath_geotech_capi.lib` instead.

A program finds the shared library by its short name: on Linux the library has the SONAME
`libricemath_geotech_capi.so`, and on macOS its install name is `@rpath/libricemath_geotech_capi.dylib`.
Put the library in a folder of the dynamic loader's search path, or add an rpath to the link.

### Build and link

```sh
cargo build --release -p ricemath-geotech-capi
cc -std=c99 -Icapi/include main.c target/release/libricemath_geotech_capi.a -lpthread -ldl -lm -o main
```

`target/release/` also has the shared library `libricemath_geotech_capi.so`. Add
`--features simd` to the build to switch on the feature `simd` of the root crate. The results have
the same bits.

## The settings block

All calls with the suffix `_with` and the batch calls with settings take a settings block. The caller
owns the block:

1. Get `rm_geotech_settings_size()` and `rm_geotech_settings_align()`.
2. Give an aligned block of that size (for example `malloc(size + align)`, then round up).
3. Call `rm_geotech_settings_default(block, &detail)`.

Change values with `rm_geotech_settings_set`, `_set_fraction`, `_set_named` or `rm_geotech_settings_apply_yaml`.
The `.yml` text has the form:

```yaml
geotech:
  constants.speed_of_light: 3e8
```

`apply_yaml` gives the number of applied keys. After an error no setting changes, and the detail has the
line of the text. `rm_geotech_settings_yaml` writes the full settings as text (call it with a null buffer
to get the size in `needed`). `rm_geotech_settings_fingerprint` gives a 64-bit fingerprint. A block is
read-only during a call: threads may share one, or each thread may have its own.

## Read a status

Each call returns an `int32_t`. `RM_GEOTECH_OK` (0) is success. Other values are the `RM_GEOTECH_ERR_*`
constants of the header, for example `ERR_NULL_POINTER` (1), `ERR_OUT_OF_RANGE` (3), `ERR_NOT_FINITE` (4),
`ERR_UNAVAILABLE` (7), `ERR_MISALIGNED` (9), `ERR_LENGTH` (12) and the config errors (32 and up).
The last argument `rm_geotech_detail* detail` may be null. When it is not null, a call writes `kind` (the
status), `argument` (the name of the invalid input, a text with a final zero byte) and, for config
errors, `line`, `start`, `end`. After an error, the result buffers are unchanged, except in a batch call
with an invalid element (see below).

## Calls

- Plain: `rm_geotech_<name>(a, b, ..., &out, &detail)`. Inputs are `double`, SI units (m, kg, s, N, Pa,
  rad). Angles are in radians. A result is a `double*` or a record struct.
- With settings: `rm_geotech_<name>_with(settings, a, b, ..., &out, &detail)`.
- With uncertainty: `_u` takes an `rm_geotech_measured` (value, std_dev) for each input and gives an
  `rm_geotech_uncertain`. `_propagate` takes `values`, `std_devs`, a correlation matrix row by row (or
  null) and a gradient buffer (or null).
- Batch: below.

For the inputs, units and results of each plain function, read its entry in
[pages/functions.md](pages/functions.md); the C call has the same arguments in the same order, and the result
goes through the out pointer. Slices (for example the slices of a slope) are a pointer and a length.

## Batch calls

Form: one `const double*` for each input, one `size_t len`, the results in `double* out` (room for `len`
numbers), `size_t* bad_index` (may be null) and the detail.

| Call | Inputs (SI) | Result |
|---|---|---|
| `rm_geotech_void_ratio_from_porosity_batch` | `porosity` (-) | void ratio (-) |
| `rm_geotech_effective_vertical_stress_batch` | `total_stress`, `pore_pressure` (Pa) | effective stress (Pa) |
| `rm_geotech_darcy_velocity_batch` | `permeability` (m/s), `gradient` (-) | velocity (m/s) |
| `rm_geotech_critical_hydraulic_gradient_batch` | `specific_gravity`, `void_ratio` (-) | gradient (-) |
| `rm_geotech_unit_weight_dry_batch` (settings first) | `specific_gravity`, `void_ratio` (-) | unit weight (N/m3) |
| `rm_geotech_unit_weight_saturated_batch` (settings first) | `specific_gravity`, `void_ratio` (-) | unit weight (N/m3) |
| `rm_geotech_mohr_coulomb_shear_strength_batch` | `cohesion`, `effective_stress` (Pa), `friction_angle` (rad) | strength (Pa) |

Rules:

- Each result has the bits of the plain function for that element.
- An element with an invalid input gets NaN. The call returns the status of the plain function for the
  first such element and writes its index to `bad_index`. The other elements have their results.
- A length that no slice can have gives `RM_GEOTECH_ERR_LENGTH`; a null pointer with `len > 0` gives
  `RM_GEOTECH_ERR_NULL_POINTER`. In both cases `out` is unchanged. `len == 0` is a success and reads no pointer.
- Each input and `out` must have `len` elements. The C boundary cannot check this; the Rust function
  `ricemath_geotech::batch` gives a typed length error for slices of unequal length.
- The calls allocate no memory and may run on many threads, each thread with its own `out` buffer.

## Example

`capi/examples/batch.c` sets one setting from a `.yml` text, calls `rm_geotech_unit_weight_dry_batch` on
four samples (the last has an invalid void ratio) and shows a pointer error. This is the whole program:

```c
/* Example of the C library: settings from a .yml text, a batch call, a status. C99. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_geotech.h"

int main(void) {
    size_t size = rm_geotech_settings_size();
    size_t align = rm_geotech_settings_align();
    unsigned char *raw = malloc(size + align);
    if (raw == NULL) return 1;
    void *settings = (void *)(((uintptr_t)raw + align - 1) / align * align);
    rm_geotech_detail d;
    if (rm_geotech_settings_default(settings, &d) != RM_GEOTECH_OK) return 1;

    const char *yml = "geotech:\n  constants.speed_of_light: 3e8\n";
    size_t applied = 0;
    if (rm_geotech_settings_apply_yaml(settings, yml, strlen(yml), &applied, &d) != RM_GEOTECH_OK) return 1;
    printf("applied %zu setting\n", applied);

    /* A catalogue of 4 samples: specific gravity and void ratio. The last void ratio is invalid. */
    double gs[4] = {2.65, 2.70, 2.60, 2.65};
    double e[4] = {0.50, 0.75, 1.00, -1.0};
    double out[4] = {0, 0, 0, 0};
    size_t bad = 0;
    int32_t st = rm_geotech_unit_weight_dry_batch(settings, gs, e, 4, out, &bad, &d);
    printf("status %d bad_index %zu argument %s\n", (int)st, bad, d.argument);
    for (int i = 0; i < 3; i++) printf("dry unit weight %d: %.1f N/m3\n", i, out[i]);

    /* A pointer error: the outputs stay as they are. */
    st = rm_geotech_darcy_velocity_batch(NULL, gs, 4, out, NULL, &d);
    printf("status %d\n", (int)st);
    free(raw);
    return 0;
}
```

Its output:

```text
applied 1 setting
status 3 bad_index 3 argument void_ratio
dry unit weight 0: 17325.1 N/m3
dry unit weight 1: 15130.3 N/m3
dry unit weight 2: 12748.6 N/m3
status 1
```

```sh
cc -std=c99 -Icapi/include capi/examples/batch.c target/debug/libricemath_geotech_capi.a -lpthread -ldl -lm -o batch
./batch
```

## Python package

`python/` holds `pyrmathgeotech`, a ctypes package over this library. The loader looks in
`python/pyrmathgeotech/_lib/` first, then in `target/release/` and `target/debug/` (a build from source).
At import it reads the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_GEOTECH_*`; it never
searches a folder. Order: defaults, file, environment, values that the program sets, `settings=` of one call.

```python
from fractions import Fraction
import pyrmathgeotech as g
s = g.Settings.from_file("ricemath.yml")
s.local_shear_fraction = Fraction(2, 3)       # stays exact
s.unit_weight_water = (9800.0, 5.0)           # value and standard deviation
g.unit_weight_dry(2.65, 0.8, settings=s)
```

Errors are `ConfigError` or `CalculationError` (both `ValueError`) with `kind`, `line`, `key`, `reason`.
Python only opens files and reads the environment; the C library parses the text. Not done yet: wrappers
for the other functions (only `unit_weight_dry` is wrapped).

## Excel (Office.js) package

`excel/` holds the custom functions of the namespace `RICEMATH.GEOTECH`, written in TypeScript over the
package of `wasm/js/` (the WebAssembly build of this C library).

## Perl package

`perl/` holds `Math::RiceMath::Geotech`, a package over this library with FFI::Platypus. The loader looks in
`perl/native/` first, then in `target/release/` and `target/debug/` (a build from source). The package reads
settings files and variables itself and gives the text to the parser of the C library. Functions with plain number
inputs have a Perl function; uncertain results use the `_propagate` calls. See perl/README.md.

## C# package

`csharp/` holds the assembly `Ricemath.Geotech`, a `LibraryImport` binding over this library. The loader reads
the file named by `RICEMATH_GEOTECH_LIB`, then the folder of the program, then `target/release/` and
`target/debug/`. C# only opens files and reads the environment; the C library parses
the text.

## Java package

`java/` holds the package `com.ricemath.geotech`. It calls this library with the Foreign Function and Memory API
(Java 22 or later). The loader looks in `target/release/` and `target/debug/` of the current folder and of each
folder above it, or in the file of the property `ricemath.geotech.lib`. Java only reads files and the environment; the C
library parses the text. See `java/README.md`.

## Fortran package

`fortran/` holds the Fortran module `ricemath_geotech` (iso_c_binding, built with `fpm`). It calls each
function of the header above. Each C function has a subroutine with `intent` on each argument and the optional `stat` and
`errmsg`. A generic name gives the `measured` form, and `settings` is an optional argument. See fortran/README.md.

The Go library in `go/` is a port, not a binding of the C library; it does not use cgo.

## MATLAB and GNU Octave package

`matlab/` holds the package `ricemath.geotech`: one MEX file over this library (`matlab/src/ricemath_geotech_mex.c`)
and one `.m` file for each function with plain-number inputs. Build with `sh matlab/build.sh`.

The Excel XLL add-in (`excel-xll/`) is built over this C library; each function of the header has a worksheet form.

## COBOL package

`cobol/` holds the COBOL package (GnuCOBOL, `cobc -x -fstatic-call`). A program calls the functions of the
header above with `CALL "rm_geotech_..."`. See cobol/README.md.

## Release notes

- 0.1.0: first version. The header, the settings block, the status codes, the batch calls and the example.

## Technical notes

### C example

The gate builds it,
runs it and compares the output with `capi/examples/batch.expected`.

### Python checks

The test is `tests/python_package.rs`.

### Excel checks

`tools/gen_excel.py` reads this header and
writes `excel/generated/` (the function table, `functions.json` and the manifest). The test
`excel/tests/functions.test.mjs` reads this header and fails when a function has no Excel function.

### C# generation

`tools/gen_csharp.py` reads `capi/include/ricemath_geotech.h` and writes `csharp/generated/`;
the gate fails when a committed file differs.

### C# checks

The test program is `csharp/tests/Program.cs` (see `csharp/README.md`).

### Java generation

`tools/gen_java.py` reads `capi/include/ricemath_geotech.h` and writes `java/generated/`; the gate fails
when a committed file differs.

### Fortran generation

`tools/gen_fortran.py` reads `capi/include/ricemath_geotech.h` and writes the
interfaces and the wrappers in `fortran/src/` and the replay table of `fortran/test/`; run it after each change
of an export.

### Fortran checks

The tests replay
`tests/data/*.tsv` and `spec/config_cases.tsv`, and a coverage test reads the header.

### MATLAB and GNU Octave generation

`tools/gen_matlab.py` writes the table of the MEX
file (`matlab/generated/table.inc`) and the `.m` files from `capi/include/ricemath_geotech.h`; the gate fails when a
committed file differs.

### MATLAB and GNU Octave checks

The tests are `matlab/tests/run_tests.m` and
`matlab/tests/readme_check.m`, run in GNU Octave.

### COBOL generation

`tools/gen_cobol.py` reads `capi/include/ricemath_geotech.h` and
writes the copybooks in `cobol/copy/`, the C wrapper `cobol/src/geotech_cobol.c` (for the `_u` calls, which
take a `measured` struct by value) and the replay and invalid-input programs of `cobol/tests/`; run it after
each change of an export.

### COBOL checks

The tests replay `tests/data/*.tsv` and `spec/config_cases.tsv`, and a coverage
test reads the header. `cobol/build.sh` builds and runs them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
