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

export const SETTINGS_FUNCTIONS: Record<string, (...args: Arg[]) => Promise<Out>> = {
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
