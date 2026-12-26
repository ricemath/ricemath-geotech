<!-- user-page -->
# @ricemath/geotech

Formulas for soil mechanics (phase relations, effective stress, seepage, bearing capacity, earth pressure,
settlement, slopes, piles and liquefaction) for JavaScript and TypeScript. The numbers are plain JavaScript values.
The mathematics is the Rust crate `ricemath-geotech`, built for WebAssembly. Units are SI (m, kg, s, N, Pa, rad).
The same functions are in Python (`python/`) and in Excel (Office.js, `excel/`, namespace `RICEMATH.GEOTECH`).

## Start

The package reads no file and no environment. Give it the bytes of `ricemath_geotech.wasm` once:

<!-- example -->
```js
import { readFileSync } from "node:fs";
import { init, Settings, unitWeightSaturated, terzaghiBearingCapacity, GeotechError, Shape } from "@ricemath/geotech";

await init(readFileSync(new URL(import.meta.resolve("@ricemath/geotech/geotech.wasm"))));

// A plain call: an object with the Rust argument names, or plain arguments.
console.log(unitWeightSaturated({ specific_gravity: 2.7, void_ratio: 0.6 }));
console.log(unitWeightSaturated(2.7, 0.6));

// An argument {value, stdDev} gives an uncertain result.
const u = unitWeightSaturated({ specific_gravity: { value: 2.7, stdDev: 0.02 }, void_ratio: { value: 0.6, stdDev: 0.05 } });
console.log(u.value.toFixed(1), u.stdDev.toFixed(1));

// A record result.
const b = terzaghiBearingCapacity({ c: 10e3, q: 0, gamma: 18e3, b: 2, phi: 0.5, shape: Shape.Square, local_shear: 0 });
console.log(b.q_ult.toFixed(0));

// Settings: a value and a standard deviation for each key.
const settings = Settings.fromYaml("geotech:\n  unit_weight_water: 9800\n");
console.log(settings.get("unit_weight_water"));
console.log(unitWeightSaturated({ specific_gravity: 2.7, void_ratio: 0.6, settings }));
settings.free();

// An error is an exception with kind, argument and reason.
try {
  unitWeightSaturated(-1, 0.6);
} catch (e) {
  console.log(e instanceof GeotechError, e.kind, e.argument);
}
```

Output:

<!-- output -->
```text
20226.215624999997
20226.215624999997
20226.2 347.9
666951
{ value: 9800, stdDev: 0 }
20212.5
true OutOfRange specific_gravity
```

## Names

- Each function has a camelCase name (`unitWeightSaturated`). The forms `_u`, `_with`, `_propagate` and `_batch` of
  the Rust crate are `unitWeightSaturated({value, stdDev})`, the key `settings`, `...Propagate` and `...Batch`.
- An object has the Rust argument names (`specific_gravity`; the camelCase form `specificGravity` is also accepted).
  A record result has the Rust field names (`q_ult`). A slice (slope, wall) is an array of objects.
- `...Propagate({values, std_devs, correlation})` gives the uncertain result and the `gradient`.
- `...Batch` takes one array for each input and gives a `Float64Array`. An invalid element throws a `GeotechError`
  with `badIndex`.

## Settings

`new Settings()` has the default values. The class has `get`, `set`, `setNamed`, `fromYaml`, `fromEnvText`, `yaml`
and `fingerprint` (also `applyYaml`, `applyEnvText`, `validate` and `free`). Pass it as `settings` to a call, or as
the last plain argument. Order of use: defaults, then the file, then the environment, then values that your program
sets. In Node, the two lines for the file and the environment are:

```js
settings.applyYaml(readFileSync("geotech.yml", "utf8"));
settings.applyEnvText(Object.entries(process.env).map(([k, v]) => `${k}=${v}`).join("\n"));
```

## Errors and memory

A failed call throws `GeotechError` with `kind` (for example `OutOfRange`, `NotFinite`, `CfgUnknownKey`), `argument`,
`reason` and, for config text, `line`, `start` and `end`. The memory of a call goes back after the call, also after an
error. A `Settings` object holds memory until `free()` (or until it is garbage collected).

The same library is also available for C# (csharp/README.md) and Python (python/README.md).

## TypeScript

The package has `index.d.ts`; the types are checked with `tsc --strict`. The licence is MIT OR Apache-2.0.

## Other languages

The same functions are in Python (`python/README.md`), in Java (`java/README.md`), in Go (`go/README.md`), in Fortran (`fortran/README.md`), in Perl (`perl/README.md`) and in MATLAB / GNU Octave (`matlab/README.md`).
