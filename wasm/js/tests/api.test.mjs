// Node tests of the package: values, settings, errors, memory and the package files.
// Usage: node wasm/js/tests/api.test.mjs
import { readFileSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
import * as g from "../index.mjs";

const dir = join(dirname(fileURLToPath(import.meta.url)), "..");
const root = join(dir, "..", "..");
assert.throws(() => g.voidRatioFromPorosity(0.4), /init/);
assert.throws(() => g.Settings.infoCount(), /init/);
assert.throws(() => g.Settings.info(0), /init/);
await g.init(readFileSync(join(dir, "ricemath_geotech.wasm")));
const near = (a, b, tol = 1e-9) => assert.ok(Math.abs(a - b) <= tol * Math.max(1, Math.abs(b)), `${a} vs ${b}`);

// Package files: name, version of Cargo.toml, licences and the files list.
const pkg = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
const cargo = readFileSync(join(root, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m)[1];
assert.equal(pkg.name, "@ricemath/geotech");
assert.equal(pkg.version, cargo);
assert.equal(g.version, cargo);
assert.equal(pkg.license, "MIT OR Apache-2.0");
for (const f of pkg.files) assert.ok(existsSync(join(dir, f)), `files entry ${f}`);

// Plain values: object form, positional form and camelCase keys give the same number.
const a = g.unitWeightSaturated({ specific_gravity: 2.7, void_ratio: 0.6 });
near(a, 20226.215625);
assert.equal(g.unitWeightSaturated(2.7, 0.6), a);
assert.equal(g.unitWeightSaturated({ specificGravity: 2.7, voidRatio: 0.6 }), a);

// A {value, stdDev} argument gives an uncertain result (the value of the plain call, a standard deviation).
const u = g.unitWeightSaturated({ specific_gravity: { value: 2.7, stdDev: 0.02 }, void_ratio: { value: 0.6, stdDev: 0.05 } });
near(u.value, a);
assert.ok(u.stdDev > 340 && u.stdDev < 355);
assert.equal(u.warning, null);

// Records, slices and a text argument.
const b = g.terzaghiBearingCapacity({ c: 10e3, q: 0, gamma: 18e3, b: 2, phi: 0.5, shape: g.Shape.Square, local_shear: 0 });
assert.ok(b.q_ult > 0 && b.nq > 1);
assert.throws(() => g.terzaghiBearingCapacityTable({ set_key: "nope", c: 1, q: 0, gamma: 1, b: 1, phi: 0.3, shape: 0, local_shear: 0 }),
  (e) => e instanceof g.GeotechError && e.kind === "CfgUnknownSet");
const slices = g.circleSlices({ height: 5, beta: 0.5, xc: 0, yc: 8, radius: 9, x_left: -4, x_right: 6, gamma: 18e3, c: 5e3, phi: 0.5, ru: 0, n: 3 });
assert.equal(slices.length, 3);
const hand = [0.3, 0.1].map((alpha) => ({ weight: 1e5, width: 2, alpha, u: 0, c: 5e3, phi: 0.5 }));
assert.ok(g.felleniusSlices({ slices: hand }) > 0);
assert.throws(() => g.felleniusSlices({ slices: [] }), (e) => e instanceof g.GeotechError);
const rd = g.relativeDensity({ e: 0.9, e_max: 1, e_min: 0.5 });
assert.equal(rd.outside_limits, false);

// Propagation and batch.
const p = g.terzaghiBearingCapacityPropagate({ values: [1e4, 0, 18e3, 2, 0.5], std_devs: [1e3, 0, 1e3, 0.1, 0.02], shape: 1, local_shear: 0 });
assert.equal(p.gradient.length, 5);
near(p.value, b.q_ult);
assert.throws(() => g.terzaghiBearingCapacityPropagate({ values: [1], std_devs: [1], shape: 1, local_shear: 0 }),
  (e) => e instanceof g.GeotechError && e.kind === "Length");
const batch = g.mohrCoulombShearStrengthBatch({ cohesion: [1, 2], effective_stress: [3, 4], friction_angle: [0.5, 0.6] });
assert.ok(batch instanceof Float64Array && batch.length === 2);
near(batch[0], g.mohrCoulombShearStrength(1, 3, 0.5));
assert.throws(() => g.voidRatioFromPorosityBatch({ porosity: [0.2, 2, 0.3] }),
  (e) => e instanceof g.GeotechError && e.kind === "OutOfRange" && e.badIndex === 1);
assert.throws(() => g.mohrCoulombShearStrengthBatch({ cohesion: [1], effective_stress: [3, 4], friction_angle: [0.5] }),
  (e) => e.kind === "Length");

// Errors: kind, argument name, reason.
try {
  g.voidRatioFromPorosity({ porosity: 2 });
  assert.fail("no error");
} catch (e) {
  assert.ok(e instanceof g.GeotechError && e instanceof Error);
  assert.equal(e.kind, "OutOfRange");
  assert.equal(e.argument, "porosity");
  assert.equal(typeof e.reason, "string");
}
assert.throws(() => g.voidRatioFromPorosity({}), TypeError);
assert.throws(() => g.voidRatioFromPorosity({ porosity: "x" }), TypeError);

// Settings: get, set, setNamed, YAML, env text, fingerprint; the same settings change a result.
const s = new g.Settings();
assert.deepEqual(s.get("unit_weight_water"), { value: 9806.65, stdDev: 0 });
const fp = s.fingerprint();
assert.equal(typeof fp, "bigint");
assert.equal(s.set("unit_weight_water", 9800, 5), s);
assert.deepEqual(s.get("unit_weight_water"), { value: 9800, stdDev: 5 });
assert.notEqual(s.fingerprint(), fp);
const withS = g.unitWeightSaturated({ specific_gravity: 2.7, void_ratio: 0.6, settings: s });
assert.notEqual(withS, a);
assert.equal(g.unitWeightSaturated(2.7, 0.6, s), withS);
const y = s.yaml();
assert.match(y, /geotech/);
const s2 = g.Settings.fromYaml(y);
assert.equal(s2.fingerprint(), s.fingerprint());
const s3 = g.Settings.fromEnvText("RICEMATH_GEOTECH_UNIT_WEIGHT_WATER=9800\nRICEMATH_GEOTECH_UNIT_WEIGHT_WATER_SD=5\n# c\nOTHER=1\n");
assert.deepEqual(s3.get("unit_weight_water"), { value: 9800, stdDev: 5 });
assert.throws(() => g.Settings.fromEnvText("RICEMATH_GEOTECH_NO_SUCH_KEY=1"), (e) => e.kind === "CfgUnknownKey");
assert.throws(() => s.get("no.such"), (e) => e.kind === "CfgUnknownKey");
assert.throws(() => g.Settings.fromYaml("geotech:\n  unit_weight_water: x"), (e) => e.kind === "CfgBadNumber" && e.line > 0);
s.validate();
for (const t of [s, s2, s3]) t.free();
assert.throws(() => s.get("unit_weight_water"), /freed/);

// Given generated fractions, when setFraction runs, then the f64 bits and exactness replay.
const fractions = new g.Settings();
for (const line of readFileSync(join(root, "tests/fixtures/exact_numbers.tsv"), "utf8").trim().split("\n").slice(1)) {
  const [id, num, den, bits] = line.split("\t");
  if (num === "-" || BigInt(num) < 0n) continue;
  fractions.set("unit_weight_water", fractions.get("unit_weight_water").value, 1);
  assert.equal(fractions.setFraction("unit_weight_water", BigInt(num), BigInt(den)), fractions);
  const value = fractions.get("unit_weight_water");
  const bytes = new DataView(new ArrayBuffer(8));
  bytes.setFloat64(0, value.value);
  assert.equal(bytes.getBigUint64(0).toString(16).padStart(16, "0"), bits, id);
  assert.equal(value.stdDev, 0);
}
const fractionFingerprint = fractions.fingerprint();
for (const [num, den] of [[1n, 0n], [1n, -1n], [(1n << 63n) - 1n, 1n], [1n, (1n << 63n) - 1n]]) {
  assert.throws(() => fractions.setFraction("unit_weight_water", num, den), (e) => e.kind === "CfgBadNumber");
  assert.equal(fractions.fingerprint(), fractionFingerprint);
}
assert.throws(() => fractions.setFraction("no.such.key", 1n, 3n), (e) => e.kind === "CfgUnknownKey");
assert.throws(() => fractions.setFraction("local_shear_fraction", 2n, 1n), (e) => e.kind === "CfgOutOfRange");
assert.throws(() => fractions.setFraction("unit_weight_water", 1, 3n), TypeError);
assert.throws(() => fractions.setFraction("unit_weight_water", 1n << 64n, 1n), RangeError);
assert.equal(fractions.fingerprint(), fractionFingerprint);
fractions.free();
assert.throws(() => fractions.setFraction("unit_weight_water", 1n, 3n), /freed/);

// Given the settings registry, when metadata is read, then every field matches the specification.
const metadata = readFileSync(join(root, "spec/settings.tsv"), "utf8").trim().split("\n")
  .filter((line) => line && !line.startsWith("#")).map((line) => line.split("\t"));
const columns = metadata.shift();
assert.equal(g.Settings.infoCount(), metadata.length);
for (const [index, row] of metadata.entries()) {
  const expected = Object.fromEntries(columns.map((name, i) => [name, row[i]]));
  const info = g.Settings.info(index);
  assert.equal(info.key, expected.key);
  assert.equal(info.unit, expected.unit);
  assert.equal(info.citation, expected.citation);
  assert.equal(info.locator, expected.locator);
  assert.equal(info.exact, expected.sd === "0");
  assert.equal(info.text, expected.text);
}
assert.throws(() => g.Settings.info(g.Settings.infoCount()), (e) => e.kind === "BadIndex");
assert.throws(() => g.Settings.info(-1), RangeError);
assert.throws(() => g.Settings.info(0.5), RangeError);
assert.throws(() => g.Settings.info(2 ** 32), RangeError);
assert.throws(() => g.Settings.info(NaN), RangeError);

// Memory goes back after each call, also after an error: the next block is at the same place.
const x = g.wasmExports();
const probe = () => { const p = x.rm_wasm_alloc(8); x.rm_wasm_free(p, 8); return p; };
const before = probe();
const pages = x.memory.buffer.byteLength;
for (let i = 0; i < 2000; i++) {
  g.unitWeightSaturated({ specific_gravity: { value: 2.7, stdDev: 0.02 }, void_ratio: 0.6 });
  try { g.voidRatioFromPorosity(2); } catch {}
  try { g.mohrCoulombShearStrengthBatch({ cohesion: [1], effective_stress: [3, 4], friction_angle: [0.5] }); } catch {}
  try { g.Settings.fromYaml("bad"); } catch {}
  g.Settings.info(i % g.Settings.infoCount());
  try { g.Settings.info(g.Settings.infoCount()); } catch {}
  const exactSettings = new g.Settings();
  exactSettings.setFraction("local_shear_fraction", 2n, 3n);
  try { exactSettings.setFraction("local_shear_fraction", 1n, 0n); } catch {}
  exactSettings.free();
}
assert.equal(probe(), before);
assert.equal(x.memory.buffer.byteLength, pages);
console.log("wasm/js api tests: ok");
