// Types of the package of wasm/js/.
export * from "../../wasm/js/index.js";

/** The loaded module exports, used for the settings description C boundary. */
export function wasmExports(): WebAssembly.Exports;
