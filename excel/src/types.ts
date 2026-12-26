// Types of the Excel (Office.js) package. The function table in generated/table.ts uses them.

export type ArgType = "number" | "string" | "numbers" | "records" | "settings";
export interface ArgDef {
  name: string;
  type: ArgType;
  optional: boolean;
  /** The field names of a `records` range, in column order. */
  fields?: string[];
  /** The argument takes a {value, stdDev} in the `_U` form; its standard deviation is another argument. */
  measured?: boolean;
  /** The name of the argument that this argument gives the standard deviation of. */
  sdOf?: string;
  doc?: string;
}
export type ResultType = "number" | "column" | "record" | "table" | "uncertain";
export interface FunctionDef {
  /** The Excel name without the namespace, for example `VOID_RATIO_FROM_POROSITY_U`. */
  id: string;
  /** The name of the function in the package of wasm/js/. */
  wasm: string;
  form: "plain" | "u" | "propagate" | "batch";
  args: ArgDef[];
  result: ResultType;
  n: number;
}

/** One value of a cell. */
export type Cell = number | string | boolean | null | undefined;
/** The value that Excel gives for an argument: a cell or a range. */
export type Arg = Cell | Cell[][];
/** The value that a function gives back: a cell or a range. */
export type Out = number | string | boolean | (number | string | boolean)[][];

/** The part of the Office.js object `CustomFunctions` that this package uses. */
export interface CustomFunctionsApi {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidValue: string; invalidNumber: string };
}
