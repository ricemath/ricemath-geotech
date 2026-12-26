// Replays tests/data/*.tsv and spec/config_cases.tsv through the WebAssembly file.
// Usage: node wasm/tests/replay.mjs [path of the .wasm file]
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const wasmPath = process.argv[2] ?? join(root, "wasm", "ricemath_geotech.wasm");
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const x = instance.exports;
const enc = new TextEncoder();
const mem = () => new DataView(x.memory.buffer);

const OK = 0;
const BAD_LENGTH = 65;
const UNKNOWN_BLOCK = 64;
const cfgCodes = {
  UnknownKey: 32, UnknownSet: 33, BadNumber: 34, OutOfRange: 35, NegativeStdDev: 36,
  BadSyntax: 37, TooDeep: 38, DuplicateKey: 39, DuplicateSection: 40, NotSupported: 41,
};

function alloc(n) {
  const p = x.rm_wasm_alloc(n);
  assert.notEqual(p, 0, "alloc");
  return p;
}
function putText(s) {
  const b = enc.encode(s);
  const p = alloc(b.length);
  new Uint8Array(x.memory.buffer, p, b.length).set(b);
  return [p, b.length];
}

// Memory of the caller: a wrong length is an error status, not a trap.
{
  const p = alloc(16);
  assert.equal(x.rm_wasm_block_len(p), 16);
  assert.equal(x.rm_wasm_free(p, 8), BAD_LENGTH);
  assert.equal(x.rm_wasm_alloc_check(p, 17), BAD_LENGTH);
  assert.equal(x.rm_wasm_free(p, 16), OK);
  assert.equal(x.rm_wasm_free(p, 16), UNKNOWN_BLOCK);
  assert.equal(x.rm_wasm_free(0, 0), UNKNOWN_BLOCK);
}

// Reference files: each row of a plain scalar call gives the value of the file.
let compared = 0;
const out = alloc(8);
const dir = join(root, "tests", "data");
for (const file of readdirSync(dir).filter((f) => f.endsWith(".tsv")).sort()) {
  for (const line of readFileSync(join(dir, file), "utf8").split("\n")) {
    const f = line.split("\t");
    if (f.length < 3 || f[0] === "name") continue;
    const fn = x[`rm_geotech_${f[0]}`];
    const args = f[1].split(";").map(Number);
    const want = Number(f[2]);
    if (!fn || fn.length !== args.length + 2 || Number.isNaN(want)) continue;
    mem().setFloat64(out, NaN, true);
    const st = fn(...args, out, 0);
    assert.equal(st, OK, `${file} ${f[0]} ${f[1]}`);
    const got = mem().getFloat64(out, true);
    const tol = 1e-9 * Math.max(Math.abs(want), 1e-300);
    assert.ok(got === want || Math.abs(got - want) <= tol, `${file} ${f[0]} ${f[1]}: ${got} vs ${want}`);
    compared += 1;
  }
}
assert.ok(compared >= 50, `only ${compared} reference rows compared`);

// Bits: the native calls of the same rows (wasm/tests/native_bits.rs) against the calls of this file.
// No tolerance: the bits of each result are compared as 16 hex digits, a NaN as "NaN". A missing row on
// either side fails.
{
  const nativePath = join(root, "target", "wasm-bits", "native-bits.tsv");
  const native = new Map();
  const lines = readFileSync(nativePath, "utf8").split("\n");
  assert.equal(lines[0], "file\trow\tfunction\tstatus\tbits", "native file header");
  for (const line of lines.slice(1)) {
    if (!line) continue;
    const [file, row, fname, st, bits] = line.split("\t");
    native.set(`${file}:${row}`, { fname, st: Number(st), bits });
  }
  let bitRows = 0;
  const seen = new Set();
  const dir2 = join(root, "tests", "data");
  for (const file of readdirSync(dir2).filter((f) => f.endsWith(".tsv")).sort()) {
    const lines2 = readFileSync(join(dir2, file), "utf8").split("\n");
    for (let i = 0; i < lines2.length; i += 1) {
      const f = lines2[i].split("\t");
      if (f.length < 3 || f[0] === "name") continue;
      const fn = x[`rm_geotech_${f[0]}`];
      const args = f[1].split(";").map(Number);
      if (!fn || fn.length !== args.length + 2) continue;
      const key = `${file}:${i + 1}`;
      const want = native.get(key);
      assert.ok(want, `missing native row ${key} ${f[0]}`);
      assert.equal(want.fname, f[0], key);
      mem().setFloat64(out, NaN, true);
      const st = fn(...args, out, 0);
      assert.equal(st, want.st, `${key} ${f[0]} status`);
      let bits = "-";
      if (st === OK) {
        const v = mem().getFloat64(out, true);
        bits = Number.isNaN(v) ? "NaN" : mem().getBigUint64(out, true).toString(16).padStart(16, "0");
      }
      assert.equal(bits, want.bits, `${key} ${f[0]} ${f[1]}: bits`);
      seen.add(key);
      bitRows += 1;
    }
  }
  assert.equal(seen.size, native.size, `${native.size - seen.size} native rows have no wasm row`);
  assert.ok(bitRows >= 50, `only ${bitRows} rows compared by bits`);
  console.log(`wasm bits: ${bitRows} reference rows compared with no tolerance`);
}

// An invalid input gives a status and leaves the output.
{
  mem().setFloat64(out, 123.5, true);
  const st = x.rm_geotech_void_ratio_from_porosity(2.0, out, 0);
  assert.notEqual(st, OK);
  assert.equal(mem().getFloat64(out, true), 123.5);
}

// spec/config_cases.tsv: config text in, the status, the count and the values.
const unescape = (s) => s.replaceAll("\\n", "\n").replaceAll("\\r", "\r").replaceAll("\\t", "\t");
const size = x.rm_geotech_settings_size();
const sp = alloc(size);
const np = alloc(8);
const mp = alloc(16);
let cases = 0;
for (const line of readFileSync(join(root, "spec", "config_cases.tsv"), "utf8").split("\n")) {
  if (!line || line.startsWith("#")) continue;
  const c = line.split("\t");
  const [id, form, expect] = [c[0], c[1], c[3]];
  const text = unescape(c[2]);
  assert.equal(x.rm_geotech_settings_default(sp, 0), OK);
  const [tp, tl] = putText(text);
  mem().setUint32(np, 0xdeadbeef, true);
  const apply = form === "yaml" ? x.rm_geotech_settings_apply_yaml : x.rm_geotech_settings_apply_env_text;
  const st = apply(sp, tp, tl, np, 0);
  const words = expect.split(" ");
  if (words[0] === "ok") {
    assert.equal(st, OK, id);
    assert.equal(mem().getUint32(np, true), Number(words[1]), id);
  } else {
    assert.equal(st, cfgCodes[words[1]], id);
  }
  for (const check of (c[4] ?? "").split(";").filter(Boolean)) {
    const [key, vs] = check.split("=");
    const [v, sd] = vs.split(" ").map(Number);
    const [kp, kl] = putText(key);
    assert.equal(x.rm_geotech_settings_get(sp, kp, kl, mp, 0), OK, `${id} ${key}`);
    assert.equal(mem().getFloat64(mp, true), v, `${id} ${key}`);
    assert.equal(mem().getFloat64(mp + 8, true), sd, `${id} ${key} sd`);
    assert.equal(x.rm_wasm_free(kp, kl), OK);
  }
  assert.equal(x.rm_wasm_free(tp, tl), OK);
  cases += 1;
}
assert.ok(cases >= 41, `only ${cases} config cases`);

// Written text out: the settings text fits a block of the size that the call asks for.
{
  assert.equal(x.rm_geotech_settings_default(sp, 0), OK);
  const need = np;
  const small = x.rm_geotech_settings_yaml(sp, 0, 0, need, 0);
  assert.equal(small, 10, "buffer too small");
  const n = mem().getUint32(need, true);
  assert.ok(n > 0);
  const bp = alloc(n);
  assert.equal(x.rm_geotech_settings_yaml(sp, bp, n, need, 0), OK);
  const text = new TextDecoder().decode(new Uint8Array(x.memory.buffer, bp, mem().getUint32(need, true)));
  assert.match(text, /geotech/);
  assert.equal(x.rm_wasm_free(bp, n), OK);
}
console.log(`wasm replay: ${compared} reference rows, ${cases} config cases`);
