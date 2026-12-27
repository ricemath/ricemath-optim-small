import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const document = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(text: string, language: string, after = ""): { text: string; line: number } {
  const start = text.indexOf(after);
  assert.ok(start >= 0, `missing marker ${after}`);
  const fence = `\n\x60\x60\x60${language}\n`;
  const open = text.indexOf(fence, start + after.length);
  assert.ok(open >= 0, `missing ${language} block`);
  const content = open + fence.length;
  const end = text.indexOf("\n\x60\x60\x60", content);
  assert.ok(end >= 0, `unclosed ${language} block`);
  return { text: text.slice(content, end) + "\n", line: text.slice(0, content).split("\n").length };
}

function compareOutput(text: string, actual: string): void {
  const expected = block(text, "text", marker);
  const wanted = expected.text.split("\n");
  const got = actual.split("\n");
  for (let i = 0; i < Math.max(wanted.length, got.length); i++) {
    assert.equal(got[i], wanted[i], `docs/excel.md line ${String(expected.line + i)}`);
  }
}

await test("Given the document, when the wasm example runs, then every output line matches", (): void => {
  const path = process.env.RICEMATH_OPTIM_SMALL_WASM;
  assert.ok(path, "RICEMATH_OPTIM_SMALL_WASM must name the wasm module");
  const text = readFileSync(document, "utf8");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      new URL("../examples/example.ts", import.meta.url).pathname,
      path,
    ],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(text, result.stdout);
});

await test("Given changed output, when compared, then the differing document line is named", (): void => {
  const text = readFileSync(document, "utf8");
  const expected = block(text, "text", marker);
  const lines = expected.text.trimEnd().split("\n");
  for (const [i, line] of lines.entries()) {
    const changed = lines.slice();
    changed[i] = line + " changed";
    const mutated = text.replace(expected.text, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(mutated, expected.text);
      },
      new RegExp(`docs/excel\\.md line ${String(expected.line + i)}\\b`),
    );
  }
  assert.throws((): void => {
    compareOutput(text, expected.text + "extra\n");
  }, /line/);
  assert.throws((): void => {
    compareOutput(text, lines.slice(0, -1).join("\n") + "\n");
  }, /line/);
});

await test("Given the example source, when documented, then the TypeScript block is identical", (): void => {
  assert.equal(
    block(readFileSync(document, "utf8"), "ts").text,
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
});

await test("Given the guide, when inspected, then every id and required section is present", (): void => {
  const text = readFileSync(document, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const fn of metadata.functions) {
    assert.ok(text.includes(`\n### \x60${fn.id}\x60\n`), `missing function ${fn.id}`);
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(text.includes(`\n## ${section}\n`), `missing section ${section}`);
  }
  assert.match(text, /Do these steps by hand on your computer/);
  assert.doesNotMatch(text, /TODO/);
});

await test("Given each function section, when its example is read, then the line is in the checked output", (): void => {
  const text = readFileSync(document, "utf8");
  const output = block(text, "text", marker).text.split("\n");
  let found = 0;
  for (const section of text.split("\n### ").slice(1)) {
    const part = /\*\*Example:\*\* the formula[^\n]*\n\n```text\n([^`]*)```/.exec(section);
    if (!part?.[1]) continue;
    for (const line of part[1].trimEnd().split("\n")) {
      assert.ok(output.includes(line), `example line not in the output block: ${line}`);
      found++;
    }
  }
  assert.ok(found >= 5, "function sections must hold the checked example lines");
});
