import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const callbackFunctions = [
  "bfgs_fd",
  "bracket_min",
  "brent_min",
  "derivative_richardson",
  "golden",
  "gradient_fd",
  "gradient_richardson",
  "hessian_fd",
  "jacobian_fd",
  "lbfgs",
  "levenberg_marquardt",
  "levenberg_marquardt_fd",
  "levenberg_marquardt_robust",
  "levenberg_marquardt_weighted",
  "nelder_mead",
  "nelder_mead_bounded",
  "odr_fit_cov",
  "odr_fit_fd",
  "odr_fixed",
  "powell_bounded",
];

await test("Given callback C exports, when Excel coverage is read, then each has a cell limitation", async (): Promise<void> => {
  const header = await readFile(
    new URL("../../capi/include/ricemath_optimsmall.h", import.meta.url),
    "utf8",
  );
  const text = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  for (const name of callbackFunctions) {
    const declaration = header
      .split("\n")
      .find((line: string): boolean => line.includes(`rm_optimsmall_${name}(`));
    assert.match(declaration ?? "", /rm_optimsmall_fn(?:1|_n|_vec|_grad|_odr)\b/, name);
    const row = text
      .split("\n")
      .filter((line: string): boolean => line.startsWith(`| excel | ${name} |`));
    assert.equal(row.length, 1, name);
    assert.match(row[0] ?? "", /callback.*cell cannot hold/);
  }
});

await test("Given native default options, when Excel coverage is read, then the record boundary is explained", async (): Promise<void> => {
  const text = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  assert.match(text, /\| excel \| options_default \|[^\n]*options record[^\n]*cell/);
});

await test("Given fixed ODR models, when Excel coverage is read, then the worksheet names are recorded", async (): Promise<void> => {
  const text = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  const row = text
    .split("\n")
    .find((line: string): boolean => line.startsWith("| excel | odr_fit_model | the name is "));
  assert.ok(row);
  const source = await readFile(new URL("../src/register.ts", import.meta.url), "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const id of ["ODR_LINE", "ODR_POLYNOMIAL", "ODR_EXPONENTIAL", "ODR_POWER", "ODR_CIRCLE"]) {
    assert.ok(row.includes(`OPTIMSMALL.${id}`), id);
    assert.ok(source.includes(`${id}: odr.${id.toLowerCase()}`), id);
    assert.ok(
      metadata.functions.some((fn): boolean => fn.id === id),
      id,
    );
  }
});

await test("Given the 22 coverage decisions, when Excel gaps are read, then none remains", async (): Promise<void> => {
  const text = await readFile(
    new URL("../../tools/language_gaps/excel.txt", import.meta.url),
    "utf8",
  );
  const gaps = new Set(text.split("\n"));
  for (const name of [...callbackFunctions, "options_default", "odr_fit_model"]) {
    assert.ok(!gaps.has(name), name);
  }
});
