// Helpers for Node (tests, scripts). The add-in itself reads no file and no environment.
import { readFileSync } from "node:fs";
import { ensureReady, setDefaultYaml, setWasmSource } from "./core.ts";
import { applyText, environmentText } from "./settings.ts";

/** Load the WebAssembly file from a path. */
export async function loadWasm(path) {
  setWasmSource(readFileSync(path));
  await ensureReady();
}

/** Settings from the text of a file: the config text of the result (use it as the settings argument). */
export function settingsFromFile(path) {
  return applyText("yaml", readFileSync(path, "utf8")).yaml;
}

/** Settings from the variables `RICEMATH_GEOTECH_*`: the config text of the result. */
export function settingsFromEnvironment(env = process.env) {
  return applyText("env", environmentText(env)).yaml;
}

/** Use these settings (config text) as the default of the workbook; null: the defaults of the library. */
export function setDefaultSettings(yaml) {
  setDefaultYaml(yaml);
}
