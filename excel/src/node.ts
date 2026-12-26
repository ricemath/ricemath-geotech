// Helpers for Node (tests, scripts). The add-in itself reads no file and no environment.
import { readFileSync } from "node:fs";
import { ensureReady, setDefaultYaml } from "./core.ts";
import { applyText, environmentText } from "./settings.ts";

/** Load the WebAssembly file from a path. */
export async function loadWasm(path: string): Promise<void> {
  const { setWasmSource } = await import("./core.ts");
  setWasmSource(readFileSync(path));
  await ensureReady();
}

/** Settings from the text of a file: the config text of the result (use it as the settings argument). */
export function settingsFromFile(path: string): string {
  return applyText("yaml", readFileSync(path, "utf8")).yaml;
}

/** Settings from the variables `RICEMATH_GEOTECH_*`: the config text of the result. */
export function settingsFromEnvironment(env: Record<string, string | undefined> = process.env): string {
  return applyText("env", environmentText(env)).yaml;
}

/** Use these settings (config text) as the default of the workbook. */
export function setDefaultSettings(yaml: string | null): void {
  setDefaultYaml(yaml);
}
