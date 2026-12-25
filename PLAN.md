# ricemath-geotech plan

## Purpose

This library holds the short formulas of soil mechanics: phase relations, effective stress, seepage, bearing capacity, earth pressure, retaining walls, stress under loads, consolidation, settlement, slopes, piles and a first liquefaction check.

Users: civil and geotechnical engineers who check a footing, a wall or a settlement by hand, and students.

## The rule of the design

A function holds only the form of a formula. Each number that a paper measured, fitted or chose is data: a physical constant, a choice, or a calibration set (the fitted coefficients of one relation from one paper, with a key). The user sets a number in one of three ways: an attribute of the `Settings` record, a section `geotech:` of a `.yml` file, or a `RICEMATH_GEOTECH_*` line of a `.env` file or the environment. `spec/settings.md` is the full rule.

Each number is measured (a value and a standard deviation) or exact. Each function has a plain call for a novice and calls that give the standard deviation of the result. An estimate from a calibration gives its uncertainty in three parts: from the inputs, from the coefficients, and the intrinsic scatter of the relation. `spec/uncertainty.md` is the full rule.

Where two papers give different forms or numbers for one quantity, both are named sets. The documentation says which paper each set follows. The library does not say which one is right.

## Units

SI everywhere: m, kg, s, N, Pa, rad, K. Another unit is in the name of the argument.

## Modules

| Module | Contents |
|---|---|
| `error, uncertain, settings, config` | the error type, the types of `spec/uncertainty.md`, `Settings`, `Constants` and the config text of `spec/settings.md` |
| `soil` | soil phase relations, effective stress, seepage and shear strength |
| `bearing` | bearing capacity of shallow foundations by four methods |
| `wall` | earth pressure coefficients, wall forces and wall stability |
| `settlement` | stress increase under loads, consolidation and settlement |
| `slope, pile, liquefaction` | slope stability, pile capacity and a first liquefaction check |

## Tasks (a chain, in this order)

| Task | Work |
|---|---|
| `GEOTECH-SETTINGS-AND-CONFIG-TEXT-RS` (done) | settings, cited constants and the config text forms |
| `GEOTECH-EXACT-NUMBERS-STAY-EXACT-RS` | exact numbers: fractions in code and config text, and the gate check |
| `GEOTECH-SOIL-PHASES-STRENGTH-AND-SEEPAGE-RS` (done) | soil phase relations, effective stress, seepage and shear strength |
| `GEOTECH-SHALLOW-FOUNDATION-BEARING-CAPACITY-RS` (done) | bearing capacity of shallow foundations by four methods |
| `GEOTECH-EARTH-PRESSURE-AND-RETAINING-WALLS-RS` (done) | earth pressure coefficients, wall forces and wall stability |
| `GEOTECH-STRESS-UNDER-LOADS-AND-SETTLEMENT-RS` (done) | stress increase under loads, consolidation and settlement |
| `GEOTECH-SLOPES-PILES-AND-LIQUEFACTION-RS` (done) | slope stability, pile capacity and a first liquefaction check |

After the chain: the batch calls, then the other languages (C, Python and JavaScript first) and the user pages with worked examples.

## Batch calls and SIMD

A batch call takes one slice for each input and writes the results into a slice of the caller. Its results have the same bits as the plain function. The batch task writes these calls after the chain above. Candidates:

- each function that a user calls for a table of loads or sizes, or for a Monte Carlo sample.

A SIMD kernel (feature `simd`, off by default) is written only where a measurement shows a gain. A formula that is one or two `libm` calls for each element gives no gain; the benchmark page states the measured numbers in both cases.

## Not in this library

- Beams on soil springs and frames: ricemath-beams, ricemath-frame. Column buckling: ricemath-stability.
- Tables of soil properties: the caller gives the value.
- Finite element analysis, and slope search over many slip circles.
- Any formula that could not be read with certainty in its source. The expansion note of each task names them.

## Later

- Fitted coefficients that a task left out, when a source that can be read has them.
- The Python settings loader and recipe pages.
