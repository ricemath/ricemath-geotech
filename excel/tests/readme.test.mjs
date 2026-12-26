// Runs each formula of the user page (excel/README.md) and compares its output with the page.
// Usage: node --no-warnings excel/tests/readme.test.mjs
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
import { functionTable, FUNCTIONS } from "../src/index.ts";
import { ExcelError } from "../src/core.ts";
import { loadWasm } from "../src/node.mjs";

async function main() {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const page = readFileSync(join(root, "excel", "README.md"), "utf8");
  assert.ok(page.startsWith("<!-- user-page -->"), "the mark <!-- user-page --> is the first line");
  assert.ok(!/registry|npmjs|pip install|crates\.io/i.test(page), "the page names no registry");
  await loadWasm(join(root, "wasm", "js", "ricemath_geotech.wasm"));
  const table = functionTable();
  for (const def of FUNCTIONS) assert.ok(page.includes(`RICEMATH.GEOTECH.${def.id}\``), `function ${def.id} is not on the page`);

  const parse = (text) => {
    const m = /^=RICEMATH\.GEOTECH\.(\w+)\((.*)\)$/.exec(text.trim());
    assert.ok(m, `not a formula: ${text}`);
    const args = m[2].split(",").map((a) => a.trim()).filter(Boolean)
      .map((a) => (a.startsWith('"') ? JSON.parse(a) : Number(a)));
    return [m[1], args];
  };
  const show = (v) => (Array.isArray(v) ? v.map((r) => r.join("\t")).join("\n") : String(v));

  let run = 0;
  for (const m of page.matchAll(/```excel\n([\s\S]*?)```\n```output\n([\s\S]*?)```/g)) {
    const [id, args] = parse(m[1]);
    let got;
    try {
      got = show(await table[id](...args));
    } catch (e) {
      assert.ok(e instanceof ExcelError);
      got = `${e.code === "invalidNumber" ? "#NUM!" : "#VALUE!"} ${e.message}`;
    }
    assert.equal(got.trimEnd(), m[2].trimEnd(), `output of ${m[1].trim()}`);
    run += 1;
  }
  assert.ok(run >= 3, "the page has at least 3 examples");
  console.log(`excel readme: ${run} examples, ${FUNCTIONS.length} functions on the page`);
}
main().catch((e) => {
  console.error(e);
  process.exit(1);
});
