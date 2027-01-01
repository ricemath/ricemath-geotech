# ricemath-geotech

**Languages:** [Rust](https://github.com/ricemath/ricemath-geotech/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-geotech/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-geotech/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-geotech/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-geotech/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-geotech/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-geotech/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-geotech/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-geotech/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-geotech/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-geotech/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-geotech/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-geotech/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-geotech/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-geotech/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-geotech/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-geotech/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-geotech/blob/main/vb/README.md)

Formulas for soil mechanics: bearing capacity, earth pressure, settlement, slopes and piles with uncertainty.

This library holds the short formulas of soil mechanics: phase relations, effective stress, seepage, bearing capacity, earth pressure, retaining walls, stress under loads, consolidation, settlement, slopes, piles and a first liquefaction check.

## Install

```sh
cargo add ricemath-geotech
```

There is no release yet: `Cargo.toml` has `publish = false`, so this command does not find the crate for now.
Use the source folder until a release is out.

For a system without the standard library, use this dependency line in `Cargo.toml`:

```toml
ricemath-geotech = { version = "0.1.0", default-features = false }
```

The default `std` feature adds `std::error::Error` implementations for the error types. The optional `simd`
feature enables SIMD kernels for batch calls.

## Quick start

```rust
use ricemath_geotech::soil::mohr_coulomb_shear_strength;

fn main() {
    // Cohesion 10 kPa, effective stress 100 kPa, friction angle 30 degrees.
    let phi = 30.0_f64.to_radians();
    let tau = mohr_coulomb_shear_strength(10e3, 100e3, phi).unwrap();
    println!("shear strength: {tau:.1} Pa");
}
```

It prints:

```text
shear strength: 67735.0 Pa
```

## Functions

The list of all functions, with their units and settings, is in [docs/pages/functions.md](docs/pages/functions.md). Worked calculations are in [Worked examples](docs/pages/examples.md).
For [numbers with an uncertainty](https://github.com/ricemath/ricemath-geotech/blob/main/docs/guide/numbers-with-an-uncertainty.md), see the uncertainty guide.
For worked tasks in Rust and Python, see the [task guides](docs/guide/index.md).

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

## Release notes

There is no release yet. The changes of the library are in [CHANGELOG.md](CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-geotech/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
