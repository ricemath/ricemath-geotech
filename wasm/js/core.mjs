// @ricemath/geotech: JavaScript values in, JavaScript values out; the memory of the WebAssembly file stays inside.
// Call `await load()` once to load the bundled module, or supply WebAssembly bytes.
import { STRUCTS, ERRORS, FUNCTIONS } from "./generated.mjs";

export const version = "0.1.0";
export const Shape = Object.freeze({ Continuous: 0, Square: 1, Circular: 2 });

let x = null; // the exports of the WebAssembly instance
const enc = new TextEncoder();
const dec = new TextDecoder();
const WARNINGS = [null, "NearLimit", "OutsideCalibration"];

/** Load the bundled module, or use the source supplied by the caller. */
export async function load(source) {
  let src = await source;
  if (src === undefined) {
    const url = new URL("./ricemath_geotech.wasm", import.meta.url);
    if (typeof process !== "undefined" && process.versions?.node) {
      const { readFile } = await import("node:fs/promises");
      src = await readFile(url);
    } else {
      src = await fetch(url);
      if (!src.ok) throw new Error(`@ricemath/geotech: unable to load ${url}: HTTP ${src.status}`);
    }
  }
  let module = src;
  if (typeof Response !== "undefined" && src instanceof Response) module = await src.arrayBuffer();
  const result = await WebAssembly.instantiate(module, {});
  x = (result.instance ?? result).exports;
}
/** Backwards-compatible name for load. */
export const init = load;
/** The exports of the instance, for tests of the memory. */
export const wasmExports = () => need();

function need() {
  if (!x) throw new Error("@ricemath/geotech: call `await init(wasmBytes)` first");
  return x;
}

const words = (s) => s.split("_").map((w) => w[0] + w.slice(1).toLowerCase()).join("");
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());

export class GeotechError extends Error {
  constructor(code, d = {}) {
    const kind = words(ERRORS[code] ?? "UNKNOWN");
    super(`${kind}${d.argument ? ` (${d.argument})` : ""}: ${d.reason ?? ""}`);
    this.name = "GeotechError";
    this.kind = kind;
    this.code = code;
    this.argument = d.argument ?? "";
    this.reason = d.reason ?? "";
    this.line = d.line ?? 0;
    this.start = d.start ?? 0;
    this.end = d.end ?? 0;
    this.badIndex = d.badIndex ?? null;
  }
}

/** The blocks of one call. `done` gives all of them back, also after an error. */
class Frame {
  constructor() { this.blocks = []; }
  alloc(n) {
    const len = Math.max(8, (n + 7) & ~7);
    const p = need().rm_wasm_alloc(len);
    if (p === 0) throw new Error("@ricemath/geotech: out of memory");
    this.blocks.push([p, len]);
    return p;
  }
  text(s) {
    const b = enc.encode(s);
    const p = this.alloc(b.length);
    new Uint8Array(x.memory.buffer, p, b.length).set(b);
    return [p, b.length];
  }
  dv() { return new DataView(x.memory.buffer); }
  done() { for (const [p, n] of this.blocks) x.rm_wasm_free(p, n); this.blocks = []; }
}

const isFlag = (n) => n.startsWith("has_") || n === "converged" || n === "low_m_a" || n === "outside_limits";
function readStruct(dv, ptr, name) {
  const out = {};
  for (const f of STRUCTS[name].fields) {
    const at = ptr + f.off;
    if (f.kind === "f64") out[f.name] = dv.getFloat64(at, true);
    else if (f.kind === "i32") out[f.name] = isFlag(f.name) ? dv.getInt32(at, true) !== 0 : dv.getInt32(at, true);
    else if (f.kind === "u32") out[f.name] = dv.getUint32(at, true);
    else {
      const bytes = new Uint8Array(dv.buffer, at, f.len);
      const end = bytes.indexOf(0);
      out[f.name] = dec.decode(end < 0 ? bytes : bytes.subarray(0, end));
    }
  }
  return out;
}
function writeStruct(dv, ptr, name, obj) {
  for (const f of STRUCTS[name].fields) {
    const v = obj[f.name] ?? obj[camel(f.name)];
    if (typeof v !== "number") throw new TypeError(`${name}: field ${f.name} must be a number`);
    if (f.kind === "f64") dv.setFloat64(ptr + f.off, v, true);
    else dv.setInt32(ptr + f.off, v, true);
  }
}
const isMeasured = (v) => v !== null && typeof v === "object" && !Array.isArray(v) && "value" in v;
const uncertain = (r) => ({
  value: r.value, stdDev: r.std_dev,
  warning: r.warning_kind ? { kind: WARNINGS[r.warning_kind], input: r.warning_input } : null,
});

function fail(f, status, detailPtr, badPtr) {
  const d = readStruct(f.dv(), detailPtr, "detail");
  if (badPtr) d.badIndex = f.dv().getUint32(badPtr, true);
  throw new GeotechError(status, d);
}

function userParams(form) {
  return form.params.filter(([, k]) => ["d", "i", "m", "T", "D", "P", "PC"].includes(k) || k.startsWith("A:"));
}

/** Read the values of the user arguments from the call: one object, or the positions. */
function collect(entry, args) {
  const forms = Object.values(entry.forms);
  const lists = forms.map((f) => userParams(f).map(([n]) => n));
  const names = lists[0].map((_, i) => [...new Set(lists.map((l) => l[i]).filter(Boolean))]);
  const vals = [];
  let settings = null;
  let list = [...args];
  if (list.length && list[list.length - 1] instanceof Settings) settings = list.pop();
  if (list.length === 1 && list[0] !== null && typeof list[0] === "object" && !Array.isArray(list[0]) && !isMeasured(list[0])
      && !ArrayBuffer.isView(list[0])) {
    const o = list[0];
    if (o.settings) settings = o.settings;
    names.forEach((alts, i) => {
      const key = alts.flatMap((a) => [a, camel(a)]).find((k) => k in o);
      if (key === undefined && !(entryOptional(entry, i))) throw new TypeError(`missing argument ${alts[0]}`);
      vals.push(o[key]);
    });
  } else {
    names.forEach((_, i) => vals.push(list[i]));
  }
  return { vals, settings };
}
const entryOptional = (entry, i) => Object.values(entry.forms).some((f) => userParams(f)[i]?.[1] === "PC");

function invoke(form, vals, settings, entry) {
  const f = new Frame();
  const fn = need()[form.c];
  const user = userParams(form);
  const wasm = [];
  const outs = [];
  let len = null;
  let temp = null;
  let textLen = 0;
  let detailPtr = 0;
  let badPtr = 0;
  const nProp = entry.n ?? 0;
  const lens = [];
  try {
    let u = 0;
    for (const [name, kind] of form.params) {
      if (kind === "S") {
        if (!settings) temp = settings = new Settings();
        wasm.push(settings._ptr);
      } else if (kind === "d" || kind === "i") {
        const v = vals[u++];
        if (typeof v !== "number") throw new TypeError(`argument ${name} must be a number`);
        wasm.push(v);
      } else if (kind === "m") {
        const v = vals[u++];
        const p = f.alloc(16);
        const m = isMeasured(v) ? v : { value: v, stdDev: 0 };
        if (typeof m.value !== "number") throw new TypeError(`argument ${name} must be a number or {value, stdDev}`);
        f.dv().setFloat64(p, m.value, true);
        f.dv().setFloat64(p + 8, m.stdDev ?? m.std_dev ?? 0, true);
        wasm.push(p);
      } else if (kind === "T") {
        const v = vals[u++];
        if (typeof v !== "string") throw new TypeError(`argument ${name} must be a string`);
        const [p, n] = f.text(v);
        textLen = n;
        wasm.push(p);
      } else if (kind === "TL") {
        wasm.push(textLen);
      } else if (kind === "D" || kind === "P") {
        const v = vals[u++];
        if (v === undefined || v === null || typeof v.length !== "number") throw new TypeError(`argument ${name} must be an array`);
        if (kind === "P" && v.length !== nProp) throw new GeotechError(12, { argument: name, reason: `needs ${nProp} numbers` });
        const p = f.alloc(v.length * 8);
        new Float64Array(x.memory.buffer, p, v.length).set(Array.from(v, Number));
        lens.push([name, v.length]);
        wasm.push(p);
      } else if (kind === "PC") {
        const v = vals[u++];
        if (v === undefined || v === null) wasm.push(0);
        else {
          if (v.length !== nProp * nProp) throw new GeotechError(12, { argument: name, reason: `needs ${nProp * nProp} numbers` });
          const p = f.alloc(v.length * 8);
          new Float64Array(x.memory.buffer, p, v.length).set(Array.from(v, Number));
          wasm.push(p);
        }
      } else if (kind.startsWith("A:")) {
        const v = vals[u++];
        const st = kind.slice(2);
        if (!v || typeof v.length !== "number") throw new TypeError(`argument ${name} must be an array`);
        const p = f.alloc(v.length * STRUCTS[st].size);
        for (let i = 0; i < v.length; i++) writeStruct(f.dv(), p + i * STRUCTS[st].size, st, v[i]);
        lens.push([name, v.length]);
        wasm.push(p);
      } else if (kind === "L") {
        const n = lens.length ? lens[0][1] : 0;
        const other = lens.find(([, l]) => l !== n);
        if (other) throw new GeotechError(12, { argument: other[0], reason: `length ${other[1]} is not ${n}` });
        len = n;
        wasm.push(n);
      } else if (kind === "oX") {
        wasm.push((detailPtr = f.alloc(STRUCTS.detail.size)));
      } else if (kind === "oB") {
        wasm.push((badPtr = f.alloc(4)));
      } else {
        // an output block
        let size = 8;
        if (kind === "oD") size = 8 * len;
        else if (kind === "oG") size = 8 * nProp;
        else if (kind === "oU") size = STRUCTS.uncertain.size;
        else if (kind === "oM") size = 16;
        else if (kind.startsWith("oA:")) size = STRUCTS[kind.slice(3)].size * vals[user.findIndex(([n]) => n === "n")];
        else if (kind.startsWith("o:")) size = STRUCTS[kind.slice(2)].size;
        const p = f.alloc(size);
        outs.push([kind, p, size]);
        wasm.push(p);
      }
    }
    const status = fn(...wasm);
    if (status !== 0) fail(f, status, detailPtr, badPtr);
    const dv = f.dv();
    const res = {};
    for (const [kind, p] of outs) {
      if (kind === "od") res.value = dv.getFloat64(p, true);
      else if (kind === "oD") res.value = new Float64Array(x.memory.buffer.slice(p, p + 8 * len));
      else if (kind === "oG") res.gradient = Array.from(new Float64Array(x.memory.buffer, p, nProp));
      else if (kind === "oU") res.u = uncertain(readStruct(dv, p, "uncertain"));
      else if (kind.startsWith("oA:")) {
        const st = kind.slice(3);
        const n = vals[user.findIndex(([nm]) => nm === "n")];
        res.value = Array.from({ length: n }, (_, i) => readStruct(dv, p + i * STRUCTS[st].size, st));
      } else res.value = readStruct(dv, p, kind.slice(2));
    }
    if (res.u) return res.gradient ? { ...res.u, gradient: res.gradient } : res.u;
    return res.value;
  } finally {
    f.done();
    if (temp) temp.free();
  }
}

function dispatch(entry, args) {
  const { vals, settings } = collect(entry, args);
  const f = entry.forms;
  const measured = vals.some(isMeasured);
  let form;
  if (measured) {
    form = f.u;
    if (!form) throw new TypeError("this function takes no {value, stdDev} argument");
  } else if (f.batch || f.propagate) form = f.batch ?? f.propagate;
  else form = (settings && f.with) || f.plain || f.with || f.u;
  return invoke(form, vals, settings, entry);
}

/** Make the public function `name` (used by functions.mjs). */
export function make(name) {
  const entry = FUNCTIONS[name];
  const fn = { [name]: (...args) => dispatch(entry, args) }[name];
  return fn;
}

const registry = new FinalizationRegistry(([p, n]) => { if (x) x.rm_wasm_free(p, n); });

/** Run one settings call on a block with a frame; throw GeotechError on a status. */
function call(settings, cname, build) {
  const f = new Frame();
  try {
    const detail = f.alloc(STRUCTS.detail.size);
    const status = need()[cname](...build(f, detail));
    if (status !== 0) fail(f, status, detail, 0);
    return f;
  } catch (e) {
    f.done();
    throw e;
  }
}
function withFrame(cname, build, read) {
  let f;
  try {
    f = call(null, cname, build);
    return read ? read(f) : undefined;
  } finally {
    f?.done();
  }
}

/** The settings of the library: a block of WebAssembly memory. */
export class Settings {
  constructor() {
    const size = need().rm_geotech_settings_size();
    if (need().rm_geotech_settings_align() > 8) throw new Error("settings alignment is above 8");
    this._size = size;
    this._ptr = need().rm_wasm_alloc(size);
    if (this._ptr === 0) throw new Error("@ricemath/geotech: out of memory");
    this._token = {};
    registry.register(this._token, [this._ptr, size], this._token);
    try {
      withFrame("rm_geotech_settings_default", (f, d) => [this._ptr, d]);
    } catch (e) {
      this.free();
      throw e;
    }
  }
  static fromYaml(text) { const s = new Settings(); try { s.applyYaml(text); } catch (e) { s.free(); throw e; } return s; }
  static fromEnvText(text) { const s = new Settings(); try { s.applyEnvText(text); } catch (e) { s.free(); throw e; } return s; }
  _live() { if (!this._ptr) throw new Error("these settings are freed"); return this._ptr; }
  get(key) {
    return withFrame("rm_geotech_settings_get", (f, d) => {
      const [kp, kl] = f.text(key);
      this._out = f.alloc(16);
      return [this._live(), kp, kl, this._out, d];
    }, (f) => ({ value: f.dv().getFloat64(this._out, true), stdDev: f.dv().getFloat64(this._out + 8, true) }));
  }
  set(key, value, stdDev = 0) {
    withFrame("rm_geotech_settings_set", (f, d) => {
      const [kp, kl] = f.text(key);
      return [this._live(), kp, kl, value, stdDev, d];
    });
    return this;
  }
  /** Set an exact fraction through the C parser; bigint arguments preserve signed 64-bit inputs. */
  setFraction(key, numerator, denominator) {
    for (const value of [numerator, denominator]) {
      if (typeof value !== "bigint") throw new TypeError("fraction arguments must be bigint");
      if (BigInt.asIntN(64, value) !== value) throw new RangeError("fraction argument exceeds signed 64-bit range");
    }
    withFrame("rm_geotech_settings_set_fraction", (f, d) => {
      const [kp, kl] = f.text(key);
      return [this._live(), kp, kl, numerator, denominator, d];
    });
    return this;
  }
  /** The number of entries in the settings description. */
  static infoCount() { return need().rm_geotech_settings_info_count(); }
  /** Read all description fields and the default exactness for one registry index. */
  static info(index) {
    if (!Number.isInteger(index) || index < 0 || index > 0xffffffff) throw new RangeError("invalid settings index");
    const f = new Frame();
    try {
      const np = f.alloc(4);
      const ep = f.alloc(4);
      const d = f.alloc(STRUCTS.detail.size);
      const out = {};
      for (const [field, name] of ["key", "unit", "citation", "locator", "text"].entries()) {
        const status = need().rm_geotech_settings_info(index, field, 0, 0, np, ep, d);
        if (status !== 10) fail(f, status || 2, d, 0);
        const n = f.dv().getUint32(np, true);
        const buf = f.alloc(n);
        const filled = x.rm_geotech_settings_info(index, field, buf, n, np, ep, d);
        if (filled !== 0) fail(f, filled, d, 0);
        out[name] = dec.decode(new Uint8Array(x.memory.buffer, buf, f.dv().getUint32(np, true) - 1));
      }
      out.exact = f.dv().getInt32(ep, true) !== 0;
      return out;
    } finally {
      f.done();
    }
  }
  setNamed(key, setKey) {
    withFrame("rm_geotech_settings_set_named", (f, d) => {
      const [kp, kl] = f.text(key);
      const [sp, sl] = f.text(setKey);
      return [this._live(), kp, kl, sp, sl, d];
    });
    return this;
  }
  _apply(cname, text) {
    let np = 0;
    return withFrame(cname, (f, d) => {
      const [tp, tl] = f.text(text);
      np = f.alloc(4);
      return [this._live(), tp, tl, np, d];
    }, (f) => f.dv().getUint32(np, true));
  }
  applyYaml(text) { return this._apply("rm_geotech_settings_apply_yaml", text); }
  applyEnvText(text) { return this._apply("rm_geotech_settings_apply_env_text", text); }
  yaml() {
    const f = new Frame();
    try {
      const need4 = f.alloc(4);
      const d = f.alloc(STRUCTS.detail.size);
      const st = need().rm_geotech_settings_yaml(this._live(), 0, 0, need4, d);
      if (st !== 10) fail(f, st || 2, d, 0);
      const n = f.dv().getUint32(need4, true);
      const buf = f.alloc(n);
      const st2 = x.rm_geotech_settings_yaml(this._ptr, buf, n, need4, d);
      if (st2 !== 0) fail(f, st2, d, 0);
      return dec.decode(new Uint8Array(x.memory.buffer, buf, f.dv().getUint32(need4, true) - 1));
    } finally {
      f.done();
    }
  }
  fingerprint() {
    let op = 0;
    return withFrame("rm_geotech_settings_fingerprint", (f, d) => [this._live(), (op = f.alloc(8)), d],
      (f) => f.dv().getBigUint64(op, true));
  }
  validate() { withFrame("rm_geotech_settings_validate", (f, d) => [this._live(), d]); }
  free() {
    if (!this._ptr) return;
    registry.unregister(this._token);
    if (x) x.rm_wasm_free(this._ptr, this._size);
    this._ptr = 0;
  }
}
