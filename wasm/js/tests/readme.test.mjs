// Runs the example of the user page (wasm/js/README.md) and compares its output with the page.
// Usage: node wasm/js/tests/readme.test.mjs
import { readFileSync, mkdtempSync, mkdirSync, symlinkSync, writeFileSync, rmSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { tmpdir } from "node:os";
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";

const dir = join(dirname(fileURLToPath(import.meta.url)), "..");
const page = readFileSync(join(dir, "README.md"), "utf8");
assert.ok(page.startsWith("<!-- user-page -->"), "the mark <!-- user-page --> is the first line");
const block = (mark, lang) => {
  const m = page.match(new RegExp("<!-- " + mark + " -->\\n```" + lang + "\\n([\\s\\S]*?)\\n```"));
  assert.ok(m, `block after <!-- ${mark} -->`);
  return m[1];
};
const code = block("example", "js");
const want = block("output", "text");

// The package is found as @ricemath/geotech, as a user finds it.
const work = mkdtempSync(join(tmpdir(), "geotech-page-"));
try {
  mkdirSync(join(work, "node_modules", "@ricemath"), { recursive: true });
  symlinkSync(dir, join(work, "node_modules", "@ricemath", "geotech"));
  writeFileSync(join(work, "example.mjs"), code);
  const run = spawnSync(process.execPath, ["example.mjs"], { cwd: work, encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.stdout.trim(), want.trim());
} finally {
  rmSync(work, { recursive: true, force: true });
}
console.log("wasm/js user page: example output matches");
