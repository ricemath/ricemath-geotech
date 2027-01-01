// Node tests of the Excel package: coverage of the C header, the reference data, one invalid input for each
// function, the uncertain forms, the settings and spec/config_cases.tsv.
// Usage: node --no-warnings excel/tests/functions.test.mjs
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
import { FUNCTIONS, functionTable, register } from "../src/index.ts";
import { ExcelError } from "../src/core.ts";
import { loadWasm, setDefaultSettings, settingsFromEnvironment } from "../src/node.mjs";
import { applyText, describeRows } from "../src/settings.ts";

async function main() {
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
await loadWasm(join(root, "wasm", "js", "ricemath_geotech.wasm"));

// The shim of Office.js: `associate` collects the functions and `Error` keeps the code.
const registered = new Map();
class CfError extends Error {
  constructor(code, message) { super(message); this.code = code; }
}
const cf = {
  associate: (id, fn) => registered.set(id, fn),
  Error: CfError,
  ErrorCode: { invalidValue: "#VALUE!", invalidNumber: "#NUM!" },
};
const count = register(cf);
const table = functionTable();
assert.equal(count, Object.keys(table).length);
assert.equal(registered.size, count);

// Coverage: the C header is the list. Each function of the header has an Excel function; none found is an error.
const header = readFileSync(join(root, "capi", "include", "ricemath_geotech.h"), "utf8");
const names = [...header.matchAll(/int32_t rm_geotech_(\w+)\(/g)].map((m) => m[1])
  .filter((n) => !n.startsWith("settings_") && n !== "info_count");
assert.ok(names.length > 0, "no function found in the C header");
const expectId = (n) => {
  if (n.endsWith("_with")) return n.slice(0, -5).toUpperCase();
  if (n.endsWith("_u")) return n.slice(0, -2).toUpperCase() + "_U";
  return n.toUpperCase();
};
const meta = JSON.parse(readFileSync(join(root, "excel", "generated", "functions.json"), "utf8")).functions;
const metaIds = new Set(meta.map((m) => m.id));
for (const n of names) {
  const id = expectId(n);
  assert.ok(id in table, `header function ${n}: no Excel function ${id}`);
  assert.ok(metaIds.has(id), `header function ${n}: ${id} is not in functions.json`);
}
for (const id of Object.keys(table)) assert.ok(metaIds.has(id), `registered ${id} has no metadata`);
for (const id of metaIds) assert.ok(id in table, `functions.json lists ${id}, which is not registered`);
for (const id of ["SETTINGS_DEFAULT", "SETTINGS_YAML", "SETTINGS_FROM_FILE", "SETTINGS_FROM_ENV",
  "SETTINGS_SET_DEFAULT", "SETTINGS_DESCRIBE", "SETTINGS_APPLY_YAML", "SETTINGS_FINGERPRINT",
  "SETTINGS_GET", "SETTINGS_SET", "SETTINGS_SET_FRACTION", "SETTINGS_SET_NAMED",
  "SETTINGS_VALIDATE", "SETTINGS_INFO_COUNT", "SETTINGS_INFO"]) assert.ok(id in table, id);
// A function with a `_u` or `_propagate` form in the header has the Excel form.
for (const n of names.filter((x) => x.endsWith("_u"))) assert.ok(`${n.slice(0, -2).toUpperCase()}_U` in table, n);
for (const n of names.filter((x) => x.endsWith("_propagate"))) assert.ok(n.toUpperCase() in table, n);

const near = (a, b, tol = 1e-9) => assert.ok(a === b || Math.abs(a - b) <= tol * Math.max(1e-300, Math.abs(b)), `${a} vs ${b}`);
const call = (id, ...args) => table[id](...args);
const rejects = async (promise, code, pattern) => {
  try {
    await promise;
  } catch (e) {
    assert.ok(e instanceof ExcelError, `not an ExcelError: ${e}`);
    if (code) assert.equal(e.code, code);
    if (pattern) assert.match(e.message, pattern);
    return e;
  }
  throw new assert.AssertionError({ message: "the call did not fail" });
};

// Reference data of the finished languages, read in place (tests/data/*.tsv).
let compared = 0;
const dataDir = join(root, "tests", "data");
for (const file of readdirSync(dataDir).filter((f) => f.endsWith(".tsv")).sort()) {
  for (const line of readFileSync(join(dataDir, file), "utf8").split("\n")) {
    const f = line.split("\t");
    if (f.length < 3 || f[0] === "name") continue;
    const def = FUNCTIONS.find((d) => d.id === f[0].toUpperCase() && d.form === "plain" && d.result === "number");
    const args = f[1].split(";").map(Number);
    const want = Number(f[2]);
    const user = def?.args.filter((a) => a.type !== "settings") ?? [];
    if (!def || user.length !== args.length || Number.isNaN(want) || args.some(Number.isNaN)) continue;
    near(await call(def.id, ...args), want);
    compared += 1;
  }
}
assert.ok(compared >= 50, `only ${compared} reference rows compared`);

// Given the settings aliases, when called with default settings, then they replay the oracle records too.
const defaultsForReplay = await call("SETTINGS_DEFAULT");
const recordOf = (result) => Object.fromEntries(result[0].map((key, i) => [key, result[1][i]]));
for (const line of readFileSync(join(dataDir, "bearing.tsv"), "utf8").trim().split("\n")) {
  const [name, inputs, expected] = line.split("\t");
  const args = inputs.split(";").map(Number);
  if (name.startsWith("terzaghi_")) {
    const shape = name.includes("square") ? 1 : name.includes("circle") ? 2 : 0;
    const local = name.includes("local") ? 1 : 0;
    const result = recordOf(await call("TERZAGHI_BEARING_CAPACITY", ...args, shape, local, defaultsForReplay));
    near(result.q_ult, Number(expected));
  } else if (name.startsWith("groundwater_")) {
    const result = recordOf(await call("GROUNDWATER_BEARING_CORRECTION", ...args, defaultsForReplay));
    near(result[name === "groundwater_surcharge" ? "surcharge" : "weight"], Number(expected));
  }
}
const soilRows = readFileSync(join(dataDir, "soil.tsv"), "utf8").trim().split("\n").slice(1).map((r) => r.split("\t"));
for (const [name, inputs, expected] of soilRows.filter((r) => r[0].startsWith("unit_weight_"))) {
  const args = inputs.split(";").map(Number);
  near(await call(name.toUpperCase(), ...args, defaultsForReplay), Number(expected));
}
for (const [, inputs] of soilRows.filter((r) => r[0] === "unit_weight_moist")) {
  const args = inputs.split(";").map(Number);
  const record = recordOf(await call("UNIT_WEIGHTS", ...args, defaultsForReplay));
  for (const field of ["dry", "moist", "saturated", "buoyant"]) {
    const scalarArgs = field === "moist" ? args : args.slice(0, 2);
    near(record[field], await call(`UNIT_WEIGHT_${field.toUpperCase()}`, ...scalarArgs, defaultsForReplay));
  }
}
// A single-layer profile uses the dimensions and weights of the generated bearing rows.
for (const line of readFileSync(join(dataDir, "bearing.tsv"), "utf8").trim().split("\n")) {
  const [name, inputs] = line.split("\t");
  if (name !== "groundwater_surcharge") continue;
  const [gamma, , depth, , waterDepth] = inputs.split(";").map(Number);
  const profile = recordOf(await call("LAYERED_VERTICAL_STRESS", [[depth]], [[gamma]], waterDepth, depth, defaultsForReplay));
  near(profile.total, gamma * depth);
  near(profile.pore, Math.max(0, depth - waterDepth) * (await call("SETTINGS_GET", defaultsForReplay, "unit_weight_water"))[0][0]);
  near(profile.effective, profile.total - profile.pore);
}
const coverageRows = readFileSync(join(root, "docs", "language-coverage.md"), "utf8").split("\n").filter((r) => r.startsWith("| excel |"));
for (const name of ["groundwater_bearing_correction", "layered_vertical_stress", "terzaghi_bearing_capacity",
  "unit_weight_buoyant", "unit_weight_dry", "unit_weight_moist", "unit_weight_saturated", "unit_weights"]) {
  assert.ok(coverageRows.some((row) => row.split("|")[2].trim() === `${name}_with`), name);
}
for (const row of coverageRows) {
  const match = /the name is RICEMATH\.GEOTECH\.(\w+)/.exec(row);
  assert.ok(match, row);
  const def = FUNCTIONS.find((d) => d.id === match[1]);
  assert.ok(def?.args.some((a) => a.name === "settings" && a.optional), row);
}


// One invalid input for each function: a wrong type names the argument, and gives #VALUE!.
const sample = (a) => (a.type === "number" ? 1 : a.type === "string" ? "a" : a.type === "settings" ? undefined : [[1]]);
for (const def of FUNCTIONS) {
  const first = def.args.findIndex((a) => a.type !== "settings");
  const args = def.args.map(sample);
  args[first] = def.args[first].type === "string" ? 5 : "x";
  await rejects(call(def.id, ...args), "invalidValue", new RegExp(def.args[first].name));
}
// A number that is not finite or not in the range gives #NUM! and the name of the argument.
{
  const e = await rejects(call("VOID_RATIO_FROM_POROSITY", 2), "invalidNumber", /OutOfRange/);
  assert.match(e.message, /porosity/);
  await rejects(call("VOID_RATIO_FROM_POROSITY", Number.NaN), "invalidNumber", /porosity/);
  await rejects(call("VOID_RATIO_FROM_POROSITY_U", 0.3, -1), "invalidNumber", /BadStdDev/);
}
await rejects(call("SETTINGS_FROM_FILE", 5), "invalidValue", /file_text/);
await rejects(call("SETTINGS_FROM_ENV", 5), "invalidValue", /env_text/);
await rejects(call("SETTINGS_YAML", "geotech:\n  nope: 1\n"), "invalidValue", /CfgUnknownKey/);
await rejects(call("SETTINGS_YAML", [["unit_weight_water", "x"]]), "invalidValue", /CfgUnknownKey.*settings|settings.*CfgUnknownKey/);
// The error reaches Office.js as a CustomFunctions.Error with the code and the message.
await assert.rejects(registered.get("VOID_RATIO_FROM_POROSITY")(2),
  (e) => e instanceof CfError && e.code === "#NUM!" && /porosity/.test(e.message));
await assert.rejects(registered.get("VOID_RATIO_FROM_POROSITY")("x"),
  (e) => e instanceof CfError && e.code === "#VALUE!");

// Plain values, the `_U` row, ranges and the `_PROPAGATE` row.
const plain = await call("UNIT_WEIGHT_SATURATED", 2.7, 0.6);
near(plain, 20226.215625);
const u = await call("UNIT_WEIGHT_SATURATED_U", 2.7, 0.6, 0.02, 0.05);
assert.equal(u.length, 1);
assert.equal(u[0].length, 3);
near(u[0][0], plain);
assert.ok(u[0][1] > 340 && u[0][1] < 355);
assert.equal(u[0][2], "");
const batch = await call("VOID_RATIO_FROM_POROSITY_BATCH", [[0.25], [0.5]]);
assert.deepEqual(batch.map((r) => r.length), [1, 1]);
near(batch[0][0], await call("VOID_RATIO_FROM_POROSITY", 0.25));
await rejects(call("VOID_RATIO_FROM_POROSITY_BATCH", [[0.25], [2]]), "invalidNumber", /OutOfRange/);
const prop = await call("UNIT_WEIGHT_SATURATED_PROPAGATE", [[2.7, 0.6]], [[0.02, 0.05]], null);
near(prop[0][0], plain);
near(prop[0][1], u[0][1], 1e-9);
assert.equal(prop[0].length, 5, "value, std_dev, note and 2 gradient numbers");
const corr = await call("UNIT_WEIGHT_SATURATED_PROPAGATE", [[2.7, 0.6]], [[0.02, 0.05]], [[1, 0.5], [0.5, 1]]);
assert.notEqual(corr[0][1], prop[0][1]);
await rejects(call("UNIT_WEIGHT_SATURATED_PROPAGATE", [[2.7]], [[0.02]], null), "invalidValue", /Length/);
await rejects(call("UNIT_WEIGHT_SATURATED_PROPAGATE", [[2.7, 0.6]], [[0.02, 0.05]], [[1, 2], [2, 1]]), "invalidNumber", /BadCorrelation/);
// A record result is a header row and a value row; records in a range are read by column.
const rec = await call("DARCY_SEEPAGE", 1e-5, 0.5, 2, 0.4);
assert.equal(rec.length, 2);
assert.equal(rec[0].length, rec[1].length);
const slices = [[1e5, 2, 0.3, 0, 5e3, 0.5], [1e5, 2, 0.1, 0, 5e3, 0.5]];
const fos = await call("FELLENIUS_SLICES", slices);
assert.ok(fos > 0);
await rejects(call("FELLENIUS_SLICES", [[1, 2, 3]]), "invalidValue", /slices/);

// Settings: the defaults, a file, variables, the default of the workbook, YAML and describe.
const defaultYaml = await call("SETTINGS_DEFAULT");
assert.match(defaultYaml, /^geotech:/);
assert.equal(await call("SETTINGS_YAML"), defaultYaml);
const withWater = "geotech:\n  unit_weight_water: 9800\n";
const fromFile = await call("SETTINGS_FROM_FILE", withWater);
assert.match(fromFile, /unit_weight_water: 9800/);
assert.equal(await call("SETTINGS_YAML", withWater), fromFile);
const fromEnv = await call("SETTINGS_FROM_ENV", "RICEMATH_GEOTECH_UNIT_WEIGHT_WATER=9800\nOTHER=1\n");
assert.equal(fromEnv.replace(/\s*#.*$/gm, ""), fromFile.replace(/\s*#.*$/gm, ""));
assert.equal(settingsFromEnvironment({ RICEMATH_GEOTECH_UNIT_WEIGHT_WATER: "9800", HOME: "/x" }), fromEnv);
const settled = await call("UNIT_WEIGHT_SATURATED", 2.7, 0.6, withWater);
assert.notEqual(settled, plain);
assert.equal(await call("UNIT_WEIGHT_SATURATED", 2.7, 0.6, [["unit_weight_water", 9800]]), settled);
const fp = await call("SETTINGS_SET_DEFAULT", withWater);
assert.match(fp, /^[0-9a-f]+$/);
assert.equal(await call("UNIT_WEIGHT_SATURATED", 2.7, 0.6), settled);
assert.equal(await call("SETTINGS_SET_DEFAULT"), "defaults of the library");
assert.equal(await call("UNIT_WEIGHT_SATURATED", 2.7, 0.6), plain);
setDefaultSettings(null);
const rows = await call("SETTINGS_DESCRIBE", [["unit_weight_water", 9800, 5]]);
assert.deepEqual(rows[0], ["key", "value", "std_dev", "source"]);
const water = rows.find((r) => r[0] === "unit_weight_water");
assert.deepEqual(water.slice(0, 3), ["unit_weight_water", 9800, 5]);
assert.ok(rows.some((r) => r[0] === "constants.speed_of_light" && r[1] === 299792458));
// A settings argument changes a function that uses a constant, with the standard deviation of the setting.
const withSd = await call("CYCLIC_STRESS_RATIO_WITH_U", 0.3, 5e4, 3e4, 0.9, 0.05, 1e3, 1e3, 0.05, [["equivalent_stress_fraction", 0.65, 0.05]]);
assert.ok(withSd[0][1] > 0);

// Given worksheet settings operations, when they run, then inputs stay unchanged and outputs compose.
assert.equal(await call("SETTINGS_FINGERPRINT", withWater), fp);
assert.equal(await call("SETTINGS_VALIDATE", fromFile), "valid");
assert.deepEqual(await call("SETTINGS_GET", rows.slice(1).filter((r) => r[0] === "unit_weight_water").map((r) => r.slice(0, 3)), "unit_weight_water"), [water.slice(1, 3)]);
const changed = await call("SETTINGS_SET", defaultYaml, ...water.slice(0, 3));
assert.deepEqual(await call("SETTINGS_GET", changed, water[0]), [water.slice(1, 3)]);
assert.equal(await call("SETTINGS_APPLY_YAML", defaultYaml, withWater), fromFile);
assert.equal(await call("SETTINGS_YAML", defaultYaml), defaultYaml);
assert.equal(await call("SETTINGS_SET_NAMED", defaultYaml, "constants", "codata2022"), defaultYaml);
await rejects(call("SETTINGS_GET", defaultYaml, "unknown"), "invalidValue", /CfgUnknownKey/);
await rejects(call("SETTINGS_SET", defaultYaml, water[0], -1), "invalidValue", /CfgOutOfRange/);
await rejects(call("SETTINGS_SET", defaultYaml, water[0], water[1], -1), "invalidValue");
await rejects(call("SETTINGS_SET_NAMED", defaultYaml, "constants", "unknown"), "invalidValue", /CfgUnknownSet/);
await rejects(call("SETTINGS_APPLY_YAML", defaultYaml, "geotech:\n  unknown: 1\n"), "invalidValue", /CfgUnknownKey/);
for (const bad of [0, -1, 1.5, Infinity, NaN, 2 ** 54]) {
  await rejects(call("SETTINGS_SET_FRACTION", defaultYaml, "local_shear_fraction", 1, bad), "invalidValue");
}
await rejects(call("SETTINGS_SET_FRACTION", defaultYaml, "local_shear_fraction", 1.5, 2), "invalidValue");
await rejects(call("SETTINGS_SET_FRACTION", defaultYaml, "unknown", 1, 2), "invalidValue");
await rejects(call("SETTINGS_GET", defaultYaml, 1), "invalidValue", /key/);
await rejects(call("SETTINGS_SET", defaultYaml, water[0], "x"), "invalidValue", /value/);
// The metadata is read from the loaded C interface, including the exact flag and every text field.
const settingSpec = readFileSync(join(root, "spec", "settings.tsv"), "utf8").trim().split("\n").slice(1).map((r) => r.split("\t"));
assert.equal(await call("SETTINGS_INFO_COUNT"), settingSpec.length);
for (const [index, fields] of settingSpec.entries()) {
  const info = await call("SETTINGS_INFO", index);
  assert.deepEqual(info[0], ["key", "unit", "citation", "locator", "text", "exact"]);
  assert.deepEqual(info[1], [fields[0], fields[4], fields[7], fields[8], fields[9], fields[3] === "0"]);
}
for (const index of [-1, 1.5, NaN, settingSpec.length]) {
  await rejects(call("SETTINGS_INFO", index), "invalidValue", /index/);
}
assert.equal(meta.find((m) => m.id === "SETTINGS_GET").result.dimensionality, "matrix");
assert.equal(meta.find((m) => m.id === "SETTINGS_INFO").result.dimensionality, "matrix");
assert.equal(meta.find((m) => m.id === "SETTINGS_INFO_COUNT").result.dimensionality, "scalar");

// spec/config_cases.tsv: the same cases as the other languages.
const unescape = (s) => s.replaceAll("\\n", "\n").replaceAll("\\r", "\r").replaceAll("\\t", "\t");
let cases = 0;
for (const line of readFileSync(join(root, "spec", "config_cases.tsv"), "utf8").split("\n")) {
  if (!line || line.startsWith("#")) continue;
  const c = line.split("\t");
  const [id, form, expect] = [c[0], c[1], c[3]];
  const text = unescape(c[2]);
  const words = expect.split(" ");
  const id2 = form === "yaml" ? "SETTINGS_FROM_FILE" : "SETTINGS_FROM_ENV";
  if (words[0] === "ok") {
    assert.equal(applyText(form, text).count, Number(words[1]), id);
    const yaml = await call(id2, text);
    if (form === "yaml") {
      assert.equal(await call("SETTINGS_APPLY_YAML", defaultYaml, text), yaml, id);
      for (const match of text.matchAll(/^ +([a-z_][a-z0-9_.]*): (-?\d+)\/(\d+)$/gm)) {
        const [, key, numerator, denominator] = match;
        const result = await call("SETTINGS_SET_FRACTION", defaultYaml, key, Number(numerator), Number(denominator));
        assert.deepEqual(await call("SETTINGS_GET", result, key), [[Number(numerator) / Number(denominator), 0]], id);
      }
    }
    assert.equal(await call("SETTINGS_VALIDATE", yaml), "valid", id);
    const got = new Map(describeRows(yaml).slice(1).map((r) => [r[0], [r[1], r[2]]]));
    for (const check of (c[4] ?? "").split(";").filter(Boolean)) {
      const [key, vs] = check.split("=");
      const [v, sd] = vs.split(" ").map(Number);
      const key2 = key === "constants" ? "constants" : key;
      if (!got.has(key2)) continue; // a key of a named set is read with `set`; the rows of describe are checked in api tests
      assert.deepEqual(got.get(key2), [v, sd], `${id} ${key}`);
    }
  } else {
    const e = await rejects(call(id2, text), "invalidValue", new RegExp("Cfg" + words[1]));
    assert.match(e.message, new RegExp(`line ${words[2]}\\)$`), id);
  }
  cases += 1;
}
assert.ok(cases >= 41, `only ${cases} config cases`);
console.log(`excel tests: ${names.length} header functions, ${compared} reference rows, ${FUNCTIONS.length} functions, ${cases} config cases`);
}
main().catch((e) => {
  console.error(e);
  process.exit(1);
});
