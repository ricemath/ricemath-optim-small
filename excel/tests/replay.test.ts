import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/optim-small.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_OPTIM_SMALL_WASM;
assert.ok(path, "RICEMATH_OPTIM_SMALL_WASM must name the wasm module");
const module = await load(await readFile(path));
setEngine(module);
const rows = await results();
const source = await readFile(new URL("../../wasm/js/optim-small.js", import.meta.url), "utf8");
// C names that Excel does not have yet (a later task): read from the language gap list, no fixed list here.
const gapText = await readFile(new URL("../../tools/language_gaps/excel.txt", import.meta.url), "utf8");
const gaps = new Set(
  gapText
    .split("\n")
    .map((line: string): string => line.trim())
    .filter((line: string): boolean => line !== "" && !line.startsWith("#")),
);
const table = [...source.matchAll(/\['(\w+)', '(\w+)', '([^']+)', '\w+'\]/g)].filter(
  (entry: RegExpMatchArray): boolean => !gaps.has(entry[2] ?? ""),
);
const absent = new Set(
  [...source.matchAll(/\['(\w+)', '(\w+)', '([^']+)', '\w+'\]/g)]
    .filter((entry: RegExpMatchArray): boolean => gaps.has(entry[2] ?? ""))
    .map((entry: RegExpMatchArray): string => entry[1] ?? ""),
);
const bound = table.filter(
  (entry: RegExpMatchArray): boolean => !/:[SVRGM]\b/.test(entry[3] ?? ""),
);

function coverage(exports: object): void {
  for (const entry of bound) {
    assert.ok(
      entry[1] && Object.hasOwn(exports, entry[2] ?? ""),
      `missing custom function for ${entry[1] ?? ""}`,
    );
  }
}

function invoke(name: string, args: number[]): unknown {
  const [n = 0, second = 0, third = 0] = args;
  const col = (values: number[]): number[][] => values.map((v: number): number[] => [v]);
  const space = (size: number): number[][] => col(Array<number>(size).fill(0));
  let given: unknown[];
  if (name.endsWith("work_len")) given = args;
  else if (name === "covariance" || name === "covariance_unscaled") {
    given = [col(args.slice(name === "covariance" ? 3 : 2)), n, second];
    if (name === "covariance") given.push(third);
    given.push(space(second * second), space(second * second + second));
  } else if (name === "cholesky_solve" || name === "cholesky_rank1_update") {
    given = [col(args.slice(2, 2 + second)), n, col(args.slice(2 + second))];
  } else {
    given = [col(args.slice(1)), n];
    if (["cholesky_inverse", "standard_errors", "correlation"].includes(name)) {
      given.push(space(name === "standard_errors" ? n : n * n));
    }
  }
  const fn: unknown = Object.getOwnPropertyDescriptor(functions, name)?.value;
  assert.equal(typeof fn, "function", `missing custom function ${name}`);
  return (fn as (...values: unknown[]) => unknown)(...given);
}

await test("Given wrapper members, when coverage runs, then every non-callback member is bound", async (): Promise<void> => {
  // The F32 and Ratio forms of the number-forms list are not Excel functions: cells hold doubles only.
  // Members whose C name is in tools/language_gaps/excel.txt (the batch calls) are left out: Excel gets them later.
  const plain = Object.keys(module.f64).filter(
    (key: string): boolean => !/(F32|Ratio)$/.test(key) && !absent.has(key),
  );
  assert.equal(table.length, plain.length - 1);
  coverage(functions);
  const docs = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const entry of bound) {
    assert.equal(
      docs.split(`@customfunction ${(entry[2] ?? "").toUpperCase()}\n`).length,
      2,
      entry[1],
    );
  }
  for (const entry of bound) {
    const exports = { ...functions };
    Reflect.deleteProperty(exports, entry[2] ?? "");
    assert.throws(
      (): void => {
        coverage(exports);
      },
      new RegExp(`missing custom function for ${entry[1] ?? ""}`),
    );
  }
});

await test("Given native R lines, when replayed, then Excel returns equal bits or mapped errors", (): void => {
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const row of rows) {
    const name = module.functionNames[Number(row[2])] ?? "";
    if (!Object.hasOwn(functions, name)) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const args = numbers(row[4] ?? "-");
    const label = `${name} ${row[3] ?? ""} row ${String(replayed)}`;
    if (Number(row[6]) !== 0) {
      assert.throws(
        (): unknown => invoke(name, args),
        (Number(row[6]) & 255) <= 2 ? /#NUM!/ : /#VALUE!/,
        label,
      );
    } else {
      const result = invoke(name, args);
      const values = typeof result === "number" ? [result] : (result as number[][]).flat();
      assert.deepEqual(values.map(bits), numbers(row[5] ?? "-").map(bits), label);
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  console.log(
    `Excel replayed ${String(replayed)} f64 R lines; callback rows not bound: ${JSON.stringify([...unbound])}`,
  );
});

await test("Given fixture tables, when read, then headers and absent fields are preserved", async (): Promise<void> => {
  const data = await fixtures();
  assert.ok(data.length >= 545 + 469 + 31 + 31);
  assert.deepEqual(numbers("-"), []);
  assert.equal(bits(numbers("8000000000000000")[0] ?? 0), "8000000000000000");
});

await test("Given workspace dimensions, when called, then counts and invalid inputs are preserved", (): void => {
  for (const name of [
    "lm_work_len",
    "lm_robust_work_len",
    "nelder_mead_work_len",
    "powell_work_len",
    "bfgs_work_len",
    "bfgs_fd_work_len",
    "lbfgs_work_len",
  ]) {
    for (const n of [0, 1, 2, 100]) {
      const args = name.startsWith("lm_") ? [n + 1, n] : name === "lbfgs_work_len" ? [n, 3] : [n];
      assert.equal(invoke(name, args), module.f64.call(name, args)[0]);
    }
    for (const n of [-1, 1.5, NaN, Infinity, 2 ** 32]) {
      assert.throws(
        (): unknown =>
          invoke(name, name.startsWith("lm_") || name === "lbfgs_work_len" ? [n, 1] : [n]),
        /#NUM!/,
      );
    }
  }
});

await test("Given short output ranges, when called, then the Excel error names the range", (): void => {
  assert.throws(
    (): unknown => functions.covariance([[1], [1]], 2, 1, 1, [], [[0], [0]]),
    /#NUM!.*cov/,
  );
  assert.throws(
    (): unknown => functions.covariance_unscaled([[1]], 1, 1, [[0]], []),
    /#NUM!.*work/,
  );
  assert.throws((): unknown => functions.standard_errors([[1]], 1, []), /#NUM!.*se/);
  assert.throws((): unknown => functions.correlation([[1]], 1, []), /#NUM!.*corr/);
  assert.throws((): unknown => functions.cholesky_rank1_update([[1]], 1, []), /#NUM!.*v/);
});

await test("Given a count above 2^53, when returned, then Excel receives decimal digit text", (): void => {
  const large = 2n ** 53n + 1n;
  setEngine({ ...module, f64: { ...module.f64, lmWorkLen: (): bigint => large } });
  try {
    assert.equal(functions.lm_work_len(1, 1), large.toString());
  } finally {
    setEngine(module);
  }
});
