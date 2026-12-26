# ricemath-geotech

Formulas for soil mechanics: bearing capacity, earth pressure, settlement, slopes and piles with uncertainty.

This library holds the short formulas of soil mechanics: phase relations, effective stress, seepage, bearing capacity, earth pressure, retaining walls, stress under loads, consolidation, settlement, slopes, piles and a first liquefaction check.

Status: in development. No version is published yet.

## Why

Reports and student projects write these formulas again, with the constants typed by hand. Then two results from
"the same" relation can differ, and a reader cannot see why. This library does three things about that:

1. **You can see and change each constant.** A function holds only the form of a formula. Each number that a
   paper measured, fitted or chose is a setting with its citation. You change it as an attribute in your program,
   in a section `geotech:` of a `.yml` file, or with a `RICEMATH_GEOTECH_*` line of a `.env` file.
2. **Each result can have its uncertainty.** Each number is measured (a value and a standard deviation) or
   exact. The simple call uses plain numbers. One more call gives the standard deviation of the result, and for an
   estimate from a fitted relation you get the parts apart: from your inputs, from the coefficients of the
   relation, and the intrinsic scatter.
3. **It is small.** Rust, `no_std`, no memory allocation, one dependency (`libm`). Packages for Python, JavaScript, Excel (Office.js), C#, Java
   (`java/`, Java 22 or later), Fortran, COBOL (`cobol/`, GnuCOBOL), Perl, MATLAB / GNU Octave and other languages use the same core, so each language
   gives the same numbers.

The library also runs on small processors without an operating system (tested build: ARM Cortex-M4F and M7, Rust target `thumbv7em-none-eabihf`).

The library can write its full settings as text, with the citation of each value, and a short fingerprint of
them. You can print the fingerprint in a paper or attach the text, so that a reader can repeat the calculation.

The C library is described in [docs/c-api.md](docs/c-api.md).

## When not to use this library

These are calculation aids. Soil changes from place to place: a design needs a site investigation, the governing code and the
review of a licensed engineer. Do not use these results as the only basis for the safety of people.

## Licence

MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.

Go: see `go/README.md` (the Go library has the soil, bearing and wall functions, the settings and the uncertain forms; the modules settlement, slope, pile and liquefaction are not in it yet).

Ada: see `ada/README.md` (an Ada 2022 port; it has the soil, bearing, settlement and wall functions).
The Excel XLL add-in in `excel-xll/` is a native add-in with the same functions; see `excel-xll/README.md`.

Ada: see `ada/README.md` (an Ada 2022 port; it has the soil, bearing, settlement, slope, pile, liquefaction and wall functions so far).
