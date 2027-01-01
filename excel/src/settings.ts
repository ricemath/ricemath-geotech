// The settings functions of Excel. The parser of the config text is the one of the C library (through
// the package of wasm/js/); nothing here parses a settings file.
import { ensureReady, getDefaultYaml, library as g, resolveSettings, setDefaultYaml, toExcelError } from "./core.ts";
import type { Arg, Out } from "./types.ts";

const ENV_PREFIX = "RICEMATH_GEOTECH_";

async function guarded<T>(work: () => T): Promise<T> {
  try {
    await ensureReady();
    return work();
  } catch (e) {
    throw toExcelError(e);
  }
}

/** Apply the text of a settings file (`yaml`) or of environment lines (`env`) to the defaults of the library. */
export function applyText(form: "yaml" | "env", text: string): { yaml: string; count: number } {
  const s = new g.Settings();
  try {
    const count = form === "yaml" ? s.applyYaml(text) : s.applyEnvText(text);
    return { yaml: s.yaml(), count };
  } finally {
    s.free();
  }
}

/** The lines `NAME=value` of the variables `RICEMATH_GEOTECH_*` of an environment object. */
export function environmentText(env: Record<string, string | undefined>): string {
  return Object.entries(env)
    .filter(([k, v]) => k.startsWith(ENV_PREFIX) && v !== undefined)
    .map(([k, v]) => `${k}=${v}`)
    .join("\n");
}

/** One row for each key: key, value, standard deviation, source (the comment of the config text). */
export function describeRows(yaml: string): Out {
  const rows: (string | number)[][] = [];
  const sd = new Map<string, number>();
  let section = "";
  for (const line of yaml.split("\n")) {
    const m = /^( *)([a-z0-9_]+):(?: ([^#]*?))?(?:  # (.*))?$/.exec(line);
    if (!m) continue;
    const [, indent, name, rawValue, source] = m;
    if (indent.length === 0) continue;
    if (rawValue === undefined || rawValue === "") {
      section = name;
      continue;
    }
    const key = indent.length >= 4 ? `${section}.${name}` : name;
    const frac = /^(-?\d+)\/(\d+)$/.exec(rawValue);
    const num = frac ? Number(frac[1]) / Number(frac[2]) : Number(rawValue);
    if (key.endsWith("_sd") && Number.isFinite(num)) {
      sd.set(key.slice(0, -3), num);
      continue;
    }
    rows.push([key === "constants.set" ? "constants" : key, Number.isFinite(num) ? num : rawValue, 0, source ?? ""]);
  }
  for (const r of rows) r[2] = sd.get(String(r[0])) ?? 0;
  return [["key", "value", "std_dev", "source"], ...rows];
}

function yamlOf(arg: Arg): string {
  const s = resolveSettings(arg) ?? new g.Settings();
  try {
    return s.yaml();
  } finally {
    s.free();
  }
}

/** Resolve a temporary copy for one worksheet call and release it even on an error. */
function withSettings<T>(arg: Arg, work: (settings: g.Settings) => T): T {
  const settings = resolveSettings(arg) ?? new g.Settings();
  try {
    return work(settings);
  } finally {
    settings.free();
  }
}

function textArg(name: string, value: Arg): string {
  if (typeof value !== "string") throw new TypeError(`argument ${name} must be text`);
  return value;
}

function numberArg(name: string, value: Arg): number {
  if (typeof value !== "number") throw new TypeError(`argument ${name} must be a number`);
  return value;
}

type InfoExports = {
  memory: WebAssembly.Memory;
  rm_wasm_alloc: (size: number) => number;
  rm_wasm_free: (ptr: number, size: number) => void;
  rm_geotech_settings_info_count: () => number;
  rm_geotech_settings_info: (index: number, field: number, buf: number, cap: number,
    needed: number, exact: number, detail: number) => number;
};
const infoExports = (): InfoExports => g.wasmExports() as unknown as InfoExports;

/** A zero-based C description entry, as a header row and a value row. */
function infoRows(index: Arg): Out {
  const x = infoExports();
  const i = numberArg("index", index);
  if (!Number.isInteger(i) || i < 0 || i >= x.rm_geotech_settings_info_count()) {
    throw new TypeError("argument index must name a settings description entry (zero-based)");
  }
  const outputs = x.rm_wasm_alloc(8);
  if (!outputs) throw new Error("settings description: out of memory");
  const values: (string | boolean)[] = [];
  try {
    // The header defines fields 0 through 4: key, unit, citation, locator and text.
    for (let field = 0; field < 5; field += 1) {
      const status = x.rm_geotech_settings_info(i, field, 0, 0, outputs, outputs + 4, 0);
      // RM_GEOTECH_ERR_BUFFER is the size-query result of the C text boundary.
      if (status !== 10) throw new Error(`settings description: status ${status}`);
      const size = new DataView(x.memory.buffer).getUint32(outputs, true);
      const buf = x.rm_wasm_alloc(size);
      if (!buf) throw new Error("settings description: out of memory");
      try {
        const read = x.rm_geotech_settings_info(i, field, buf, size, outputs, outputs + 4, 0);
        if (read !== 0) throw new Error(`settings description: status ${read}`);
        values.push(new TextDecoder().decode(new Uint8Array(x.memory.buffer, buf, size - 1)));
      } finally {
        x.rm_wasm_free(buf, size);
      }
    }
    values.push(new DataView(x.memory.buffer).getInt32(outputs + 4, true) !== 0);
    return [["key", "unit", "citation", "locator", "text", "exact"], values];
  } finally {
    x.rm_wasm_free(outputs, 8);
  }
}

export const SETTINGS_FUNCTIONS: Record<string, (...args: Arg[]) => Promise<Out>> = {
  SETTINGS_APPLY_YAML: (settings, text) => guarded(() => withSettings(settings, (s) => {
    s.applyYaml(textArg("text", text));
    return s.yaml();
  })),
  SETTINGS_FINGERPRINT: (settings) => guarded(() => withSettings(settings, (s) => s.fingerprint().toString(16))),
  SETTINGS_GET: (settings, key) => guarded(() => withSettings(settings, (s) => {
    const value = s.get(textArg("key", key));
    return [[value.value, value.stdDev]];
  })),
  SETTINGS_SET: (settings, key, value, stdDev) => guarded(() => withSettings(settings, (s) => {
    s.set(textArg("key", key), numberArg("value", value), (stdDev === undefined || stdDev === null || stdDev === "") ? 0 : numberArg("std_dev", stdDev));
    return s.yaml();
  })),
  SETTINGS_SET_NAMED: (settings, key, setKey) => guarded(() => withSettings(settings, (s) => {
    s.setNamed(textArg("key", key), textArg("set_key", setKey));
    return s.yaml();
  })),
  SETTINGS_SET_FRACTION: (settings, key, numerator, denominator) => guarded(() => withSettings(settings, (s) => {
    const name = textArg("key", key);
    s.get(name); // Check a numeric key before putting it into config text.
    const num = numberArg("numerator", numerator);
    const den = numberArg("denominator", denominator);
    if (!Number.isInteger(num) || Math.abs(num) > 2 ** 53 ||
        !Number.isInteger(den) || den < 1 || den > 2 ** 53) {
      throw new TypeError("arguments numerator and denominator must be exact integers; denominator must be positive, both at most 2^53 in size");
    }
    s.applyYaml(`geotech:\n  ${name}: ${num}/${den}\n`);
    return s.yaml();
  })),
  SETTINGS_VALIDATE: (settings) => guarded(() => withSettings(settings, (s) => {
    s.validate();
    return "valid";
  })),
  SETTINGS_INFO_COUNT: () => guarded(() => infoExports().rm_geotech_settings_info_count()),
  SETTINGS_INFO: (index) => guarded(() => infoRows(index)),
  SETTINGS_DEFAULT: () => guarded(() => applyText("yaml", "").yaml),
  SETTINGS_YAML: (settings) => guarded(() => yamlOf(settings)),
  SETTINGS_FROM_FILE: (text) => guarded(() => {
    if (typeof text !== "string") throw new TypeError("argument file_text must be text");
    return applyText("yaml", text).yaml;
  }),
  SETTINGS_FROM_ENV: (text) => guarded(() => {
    if (typeof text !== "string") throw new TypeError("argument env_text must be text");
    return applyText("env", text).yaml;
  }),
  SETTINGS_SET_DEFAULT: (settings) => guarded(() => {
    if (settings === undefined || settings === null || settings === "") {
      setDefaultYaml(null);
      return "defaults of the library";
    }
    const text = yamlOf(settings);
    const check = g.Settings.fromYaml(text);
    try {
      check.validate();
      setDefaultYaml(text);
      return check.fingerprint().toString(16);
    } finally {
      check.free();
    }
  }),
  SETTINGS_DESCRIBE: (settings) => guarded(() => describeRows(yamlOf(settings))),
};

export { getDefaultYaml };
