import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/optim-small.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

// Replays tests/data/nnls.tsv (read in place) with the bounds of the Rust test.
const path = process.env.RICEMATH_OPTIM_SMALL_WASM;
assert.ok(path, "RICEMATH_OPTIM_SMALL_WASM must name the wasm module");
setEngine(await load(await readFile(path)));

const list = (text: string): number[] => text.split(",").map(Number);
const col = (values: number[]): number[][] => values.map((v: number): number[] => [v]);
const matrix = (flat: number[], n: number): number[][] => {
  const out: number[][] = [];
  for (let i = 0; i < flat.length; i += n) out.push(flat.slice(i, i + n));
  return out;
};
const text = await readFile(new URL("../../tests/data/nnls.tsv", import.meta.url), "utf8");
const rows = text.split("\n").map((line: string): string[] => line.split("\t"));

await test("Given the generated NNLS problems, when NNLS runs on ranges, then x matches the reference", () => {
  let seen = 0;
  for (const c of rows.filter((r: string[]): boolean => r[0] === "nnls")) {
    const n = Number(c[3]);
    const want = list(c[7] ?? "");
    const got = functions.nnls(matrix(list(c[4] ?? ""), n), col(list(c[5] ?? "")));
    const top = Math.max(1, ...want.map(Math.abs));
    want.forEach((w: number, j: number): void => {
      assert.ok(Math.abs((got[j]?.[0] ?? Number.NaN) - w) <= 1e-10 * (Math.abs(w) + 1e-10 * top));
    });
    seen += 1;
  }
  assert.equal(seen, 80);
});

await test("Given the generated bounded problems, when the function runs, then x matches the reference", () => {
  let seen = 0;
  for (const c of rows.filter((r: string[]): boolean => r[0] === "bounded")) {
    const n = Number(c[3]);
    const [lo, hi] = (c[6] ?? "").split(";").map(list);
    const want = list(c[7] ?? "");
    const got = functions.bounded_least_squares(
      matrix(list(c[4] ?? ""), n),
      col(list(c[5] ?? "")),
      col(lo ?? []),
      col(hi ?? []),
    );
    want.forEach((w: number, j: number): void => {
      assert.ok(Math.abs((got[j]?.[0] ?? Number.NaN) - w) <= 1e-9 * (1 + Math.abs(w)));
    });
    seen += 1;
  }
  assert.equal(seen, 363);
});

await test("Given small problems, when the other functions run, then the results hold", () => {
  const a = [
    [1, 0],
    [0, 1],
    [1, 1],
  ];
  assert.equal(functions.nnls_work_len(3, 2), 20);
  const sum = functions.nnls_with_sum_constraint(a, col([0.9, 0.5, 1.2]), 1);
  assert.ok(Math.abs((sum[0]?.[0] ?? 0) + (sum[1]?.[0] ?? 0) - 1) < 1e-6);
  const cov = functions.nnls_covariance(a, col([1, 0]), 2);
  assert.ok(Math.abs((cov[0]?.[0] ?? 0) - 1) < 1e-13);
  const w = functions.nnls_weighted(a, col([0.9, 0.5, 1.2]), col([1, 2, 4]));
  assert.equal(w.length, 2);
});

await test("Given an invalid input, when NNLS runs, then it throws an error", () => {
  assert.throws(() => functions.nnls([[1, 0]], col([Number.NaN])));
  assert.throws(() => functions.nnls_weighted([[1, 0]], col([1]), col([0])));
});
