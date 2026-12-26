// Calls of the library from Excel: load the WebAssembly file, convert the arguments, read the settings,
// shape the result and map each error to #VALUE! or #NUM!.
import * as g from "./geotech.mjs";
import type { WasmSource } from "./geotech.mjs";
import type { Arg, ArgDef, Cell, FunctionDef, Out } from "./types.ts";

type Fn = (...args: unknown[]) => unknown;
const lib = g as unknown as Record<string, Fn>;

/** An error for the cell: `code` is the name of the Office.js error code. */
export class ExcelError extends Error {
  code: "invalidValue" | "invalidNumber";
  constructor(code: "invalidValue" | "invalidNumber", message: string) {
    super(message);
    this.name = "ExcelError";
    this.code = code;
  }
}

// ---- loading ----
let source: WasmSource | undefined;
let ready: Promise<void> | null = null;
/** Give the source of the WebAssembly file (default: `fetch("ricemath_geotech.wasm")`). */
export function setWasmSource(s: WasmSource): void {
  source = s;
  ready = null;
}
export function ensureReady(): Promise<void> {
  if (!ready) {
    source ??= fetch("ricemath_geotech.wasm");
    ready = g.init(source).catch((e: unknown) => {
      ready = null;
      throw e;
    });
  }
  return ready;
}

// ---- errors ----
const NUM_KINDS = new Set(["OutOfRange", "NotFinite", "BadStdDev", "BadCorrelation"]);
/** Map any error of a call to an `ExcelError`: #NUM! for a number outside the range, #VALUE! for the rest. */
export function toExcelError(e: unknown): ExcelError {
  if (e instanceof ExcelError) return e;
  if (e instanceof g.GeotechError) {
    const line = e.line ? ` (line ${e.line})` : "";
    return new ExcelError(NUM_KINDS.has(e.kind) ? "invalidNumber" : "invalidValue", e.message + line);
  }
  return new ExcelError("invalidValue", e instanceof Error ? e.message : String(e));
}
const bad = (message: string): ExcelError => new ExcelError("invalidValue", message);

// ---- arguments ----
const omitted = (v: Arg): boolean => v === undefined || v === null || v === "";
const isMatrix = (v: Arg): v is Cell[][] => Array.isArray(v);

function toNumber(name: string, v: Arg): number {
  if (typeof v !== "number") throw bad(`argument ${name} must be a number`);
  return v;
}
function toText(name: string, v: Arg): string {
  if (typeof v !== "string") throw bad(`argument ${name} must be text`);
  return v;
}
function toNumbers(name: string, v: Arg): number[] {
  const rows = isMatrix(v) ? v : [[v]];
  const out: number[] = [];
  rows.forEach((row, r) =>
    row.forEach((cell, c) => {
      if (typeof cell !== "number") throw bad(`argument ${name}: cell ${r + 1},${c + 1} must be a number`);
      out.push(cell);
    }));
  return out;
}
function toRecords(a: ArgDef, v: Arg): Record<string, number>[] {
  const fields = a.fields ?? [];
  if (!isMatrix(v)) throw bad(`argument ${a.name} must be a range with ${fields.length} columns`);
  return v.map((row, r) => {
    if (row.length !== fields.length) throw bad(`argument ${a.name}: needs ${fields.length} columns (${fields.join(", ")})`);
    const rec: Record<string, number> = {};
    fields.forEach((f, c) => {
      const cell = row[c];
      if (typeof cell !== "number") throw bad(`argument ${a.name}: row ${r + 1}, column ${f} must be a number`);
      rec[f] = cell;
    });
    return rec;
  });
}

// ---- settings ----
let defaultYaml: string | null = null;
/** The text of the default of the workbook (null: the defaults of the library). */
export const getDefaultYaml = (): string | null => defaultYaml;
export function setDefaultYaml(text: string | null): void {
  defaultYaml = text;
}

function baseSettings(): g.Settings {
  return defaultYaml === null ? new g.Settings() : g.Settings.fromYaml(defaultYaml);
}
/**
 * The settings for one call, on top of the default of the workbook. The argument is the text of a
 * settings file, or a range of rows key, value[, standard deviation]; a text value selects a named set.
 * Returns undefined when nothing is given and no default is set. The caller calls `free()`.
 */
export function resolveSettings(arg: Arg): g.Settings | undefined {
  if (omitted(arg)) return defaultYaml === null ? undefined : baseSettings();
  const s = baseSettings();
  try {
    if (typeof arg === "string") s.applyYaml(arg);
    else if (isMatrix(arg)) {
      for (const [key, value, sd] of arg) {
        if (typeof key !== "string") throw bad("argument settings: the first column holds the key");
        if (typeof value === "string") s.setNamed(key, value);
        else if (typeof value === "number") s.set(key, value, typeof sd === "number" ? sd : 0);
        else throw bad(`argument settings: key ${key} needs a number or a name`);
      }
    } else throw bad("argument settings must be text or a range");
    return s;
  } catch (e) {
    s.free();
    if (e instanceof g.GeotechError) {
      const t = toExcelError(e);
      throw new ExcelError(t.code, `argument settings: ${t.message}`);
    }
    throw e;
  }
}

// ---- results ----
function row(o: object): (number | string | boolean)[][] {
  return [Object.keys(o), Object.values(o) as (number | string | boolean)[]];
}
function shape(def: FunctionDef, r: unknown): Out {
  switch (def.result) {
    case "number":
      return r as number;
    case "column":
      return Array.from(r as Float64Array, (v) => [v]);
    case "record":
      return row(r as object);
    case "table": {
      const recs = r as Record<string, number | boolean | string>[];
      const head = recs.length ? Object.keys(recs[0]) : [];
      return [head, ...recs.map((x) => Object.values(x))];
    }
    default: {
      const u = r as { value: number; stdDev: number; warning: { kind: string; input: string } | null; gradient?: number[] };
      const note = u.warning ? `${u.warning.kind}: ${u.warning.input}` : "";
      return [[u.value, u.stdDev, note, ...(u.gradient ?? [])]];
    }
  }
}

/** Call one function of the table with the arguments that Excel gives. Errors become `ExcelError`. */
export async function callDef(def: FunctionDef, args: Arg[]): Promise<Out> {
  let settings: g.Settings | undefined;
  try {
    await ensureReady();
    const given = new Map<string, Arg>();
    def.args.forEach((a, i) => given.set(a.name, args[i]));
    const user: unknown[] = [];
    for (const a of def.args) {
      const v = given.get(a.name);
      if (a.type === "settings" || a.sdOf) continue;
      if (omitted(v) && a.optional) user.push(undefined);
      else if (a.type === "number") {
        const x = toNumber(a.name, v);
        const sd = def.args.find((b) => b.sdOf === a.name);
        user.push(sd && a.measured ? { value: x, stdDev: toNumber(sd.name, given.get(sd.name)) } : x);
      } else if (a.type === "string") user.push(toText(a.name, v));
      else if (a.type === "numbers") user.push(toNumbers(a.name, v));
      else user.push(toRecords(a, v));
    }
    const sa = def.args.find((a) => a.type === "settings");
    if (sa) settings = resolveSettings(given.get(sa.name));
    if (settings) user.push(settings);
    return shape(def, lib[def.wasm](...user));
  } catch (e) {
    throw toExcelError(e);
  } finally {
    settings?.free();
  }
}

export { g as library };
