// Given the built wrapper, pack and install it outside the checkout, then load its bundled module.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const wrapper = join(root, "wasm", "js");
const pkg = JSON.parse(readFileSync(join(wrapper, "package.json"), "utf8"));

function run(command, args, cwd, input) {
  const result = spawnSync(command, args, {
    cwd, input, encoding: "utf8", timeout: 20000,
    env: { ...process.env, npm_config_cache: join(cwd, "npm-cache") },
  });
  assert.equal(result.status, 0, `${command}: ${result.error ?? ""}\n${result.stderr}\n${result.stdout}`);
  return result.stdout;
}

test("installed npm archive loads without an argument and keeps explicit sources", { timeout: 55000 }, () => {
  const work = mkdtempSync(join(tmpdir(), "geotech-npm-"));
  try {
    assert.equal(pkg.name, "@ricemath/geotech");
    const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
    assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"/m)[1]);
    assert.equal(Object.hasOwn(pkg, "private"), false);
    assert.deepEqual(pkg.publishConfig, { access: "public" });
    assert.deepEqual(pkg.engines, { node: ">=22" });
    assert.equal(pkg.repository.url, "git+https://github.com/ricemath/ricemath-geotech.git");
    assert.equal(pkg.repository.directory, "wasm/js");
    for (const name of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
      assert.equal(readFileSync(join(wrapper, name), "utf8"), readFileSync(join(root, name), "utf8"));
    }
    const packed = JSON.parse(run("npm", ["pack", "--cache", join(work, "npm-cache"), "--offline", "--ignore-scripts", "--json", "--pack-destination", work], wrapper));
    assert.equal(packed.length, 1);
    const archive = join(work, packed[0].filename);
    const expected = [...pkg.files, "package.json"].sort();
    assert.ok(expected.includes("ricemath_geotech.wasm"));
    assert.deepEqual(packed[0].files.map((f) => f.path).sort(), expected);
    const actual = run("tar", ["-tzf", archive], work).trim().split("\n").map((f) => f.replace(/^package\//, "")).sort();
    assert.deepEqual(actual, expected, "archive contains exactly the declared files plus package.json");

    const client = join(work, "client");
    mkdirSync(client);
    writeFileSync(join(client, "package.json"), JSON.stringify({ private: true, type: "module" }));
    run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--ignore-scripts", archive], client);
    // Values come from tools/oracle/soil.py via the committed reference table.
    const row = readFileSync(join(root, "tests", "data", "soil.tsv"), "utf8")
      .split("\n").find((line) => line.startsWith("void_ratio_from_porosity\t")).split("\t");
    const reference = JSON.stringify({ inputs: row[1].split(";").map(Number), value: Number(row[2]) });
    const script = `
      import assert from "node:assert/strict";
      import { readFile } from "node:fs/promises";
      import { load, init, voidRatioFromPorosity } from "@ricemath/geotech";
      const reference = ${reference};
      const check = () => assert.equal(voidRatioFromPorosity(...reference.inputs), reference.value);
      await load();
      check();
      const bytes = await readFile(new URL(import.meta.resolve("@ricemath/geotech/geotech.wasm")));
      for (const source of [bytes, await WebAssembly.compile(bytes), new Response(bytes), Promise.resolve(new Response(bytes))]) {
        await load(source);
        check();
      }
      await init(bytes);
      check();
      assert.equal(init, load);
      await assert.rejects(load(new Uint8Array()), WebAssembly.CompileError);
      const savedProcess = globalThis.process;
      const savedFetch = globalThis.fetch;
      try {
        globalThis.process = undefined;
        let fetched = 0;
        globalThis.fetch = async (url) => {
          assert.equal(url.href, new URL(import.meta.resolve("@ricemath/geotech/geotech.wasm")).href);
          fetched += 1;
          return new Response(bytes);
        };
        await load();
        check();
        assert.equal(fetched, 1);
        globalThis.fetch = async () => new Response(null, { status: 404 });
        await assert.rejects(load(), /HTTP 404/);
      } finally {
        globalThis.process = savedProcess;
        globalThis.fetch = savedFetch;
      }
      console.log("installed archive: load(), explicit sources, browser fetch and errors pass");
    `;
    writeFileSync(join(client, "check.mjs"), script);
    assert.match(run(process.execPath, ["check.mjs"], client), /installed archive:/);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
