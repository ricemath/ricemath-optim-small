import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
const excel = new URL("../", import.meta.url);
function sandbox(): string {
  const root = mkdtempSync(join(tmpdir(), "optimsmall-addin-"));
  cpSync(excel, join(root, "excel"), { recursive: true });
  return root;
}
function run(root: string, ...args: string[]): string {
  const result = spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}
function fails(root: string, command: string, pattern: RegExp): void {
  const result = spawnSync(
    process.execPath,
    [join(root, "excel/tools/addin.mjs"), command, "--check"],
    {
      encoding: "utf8",
    },
  );
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, pattern);
}
await test("Given metadata, when checked, then all 39 functions match JSDoc", (): void => {
  run(sandbox(), "functions-json", "--check");
  const data = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  assert.equal(data.functions.length, 39);
});
await test("Given changed param text, when checked, then the function is named", (): void => {
  const root = sandbox();
  const file = join(root, "excel/src/functions.ts");
  const original = readFileSync(file, "utf8");
  writeFileSync(file, original.replace("@param a Matrix", "@param a Changed matrix"));
  fails(root, "functions-json", /CHOLESKY_FACTOR.*line/);
  writeFileSync(file, original.replace(/@param a .*/, "@param a"));
  fails(root, "functions-json", /cholesky_factor.*param a/i);
  writeFileSync(
    file,
    original.replace(
      "Factors a symmetric positive definite matrix, preserving its upper triangle.",
      "",
    ),
  );
  fails(root, "functions-json", /cholesky_factor.*description/i);
});
await test("Given invalid manifest resources or namespace, when checked, then rejected", (): void => {
  const root = sandbox();
  const file = join(root, "excel/manifest.xml");
  const original = readFileSync(file, "utf8");
  run(root, "check-manifest");
  for (const [text, pattern] of [
    [original.replaceAll("OPTIMSMALL", "WRONG"), /namespace/i],
    [original.replace("functions.html", "missing.html"), /missing.html/],
    [original.replace("</OfficeApp>", "</Broken>"), /XML/i],
  ] as const) {
    writeFileSync(file, text);
    fails(root, "check-manifest", pattern);
  }
});
await test("Given registration, when mapped, then exactly the metadata ids associate", (): void => {
  const source = readFileSync(new URL("../src/register.ts", import.meta.url), "utf8");
  const data = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const mapped = [...source.matchAll(/^  ([A-Z0-9_]+): (?:functions|odr)\./gm)].map(
    (match): string | undefined => match[1],
  );
  assert.deepEqual(mapped.sort(), data.functions.map((fn): string => fn.id).sort());
});
await test(
  "Given Office ready, when wasm loads, then all functions register and errors map",
  {
    skip: !process.env.RICEMATH_OPTIM_SMALL_WASM,
  },
  async (): Promise<void> => {
    const ids: string[] = [];
    let ready: (() => Promise<void>) | undefined;
    const previous = globalThis.fetch;
    Object.assign(globalThis, {
      Office: {
        onReady: (callback: () => Promise<void>): Promise<void> => {
          ready = callback;
          return Promise.resolve();
        },
      },
      CustomFunctions: {
        associate: (id: string): void => {
          ids.push(id);
        },
        Error: class extends Error {
          constructor(code: string, message: string) {
            super(code + ": " + message);
          }
        },
        ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
      },
    });
    globalThis.fetch = (): Promise<Response> =>
      Promise.resolve(new Response(readFileSync(process.env.RICEMATH_OPTIM_SMALL_WASM ?? "")));
    try {
      const { registrations } = await import("../src/register.ts");
      assert.ok(ready);
      await ready();
      assert.deepEqual(ids.sort(), Object.keys(registrations).sort());
      assert.equal(registrations.CHOLESKY_LOGDET([[2]], 1), 2 * Math.log(2));
      assert.throws((): unknown => registrations.CHOLESKY_LOGDET([[2]], 0), /#NUM!/);
      assert.throws((): unknown => registrations.CHOLESKY_FACTOR([[-1]], 1), /#VALUE!/);
    } finally {
      globalThis.fetch = previous;
    }
  },
);
