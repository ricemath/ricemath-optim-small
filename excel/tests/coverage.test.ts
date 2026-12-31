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
  const header = await readFile(new URL("../../capi/include/ricemath_optimsmall.h", import.meta.url), "utf8");
  const text = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  for (const name of callbackFunctions) {
    const declaration = header.split("\n").find((line: string): boolean => line.includes(`rm_optimsmall_${name}(`));
    assert.match(declaration ?? "", /rm_optimsmall_(?:fn1|fn_n|residual|odr_model)/, name);
    const row = text.split("\n").filter((line: string): boolean => line.startsWith(`| excel | ${name} |`));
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
  assert.match(text, /\| excel \| odr_fit_model \| the name is /);
});
