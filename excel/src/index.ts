// Entry of the package: register each function in the namespace RICEMATH.GEOTECH.
import { FUNCTIONS } from "../generated/table.ts";
import { callDef, ExcelError, setWasmSource } from "./core.ts";
import { SETTINGS_FUNCTIONS } from "./settings.ts";
import type { Arg, CustomFunctionsApi, Out } from "./types.ts";

export { setWasmSource, FUNCTIONS, SETTINGS_FUNCTIONS };

/** The Excel function table: id to function. Errors are `ExcelError`; `register` turns them into cell errors. */
export function functionTable(): Record<string, (...args: Arg[]) => Promise<Out>> {
  const table: Record<string, (...args: Arg[]) => Promise<Out>> = { ...SETTINGS_FUNCTIONS };
  for (const def of FUNCTIONS) table[def.id] = (...args) => callDef(def, args);
  return table;
}

/** Register all functions with Office.js (`CustomFunctions.associate`). */
export function register(cf: CustomFunctionsApi): number {
  const table = functionTable();
  for (const [id, fn] of Object.entries(table)) {
    cf.associate(id, async (...args: never[]) => {
      try {
        return await fn(...(args as Arg[]));
      } catch (e) {
        if (e instanceof ExcelError) throw new cf.Error(cf.ErrorCode[e.code], e.message);
        throw e;
      }
    });
  }
  return Object.keys(table).length;
}
