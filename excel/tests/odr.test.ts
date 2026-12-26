import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/optim-small.js";
import { setEngine } from "../src/engine.ts";
import * as odr from "../src/odr.ts";

const path = process.env.RICEMATH_OPTIM_SMALL_WASM;
assert.ok(path, "RICEMATH_OPTIM_SMALL_WASM must name the wasm module");
setEngine(await load(await readFile(path)));

// The reference file of the Rust tests, read in place; the case york fills the gaps.
const table = (await readFile(new URL("../../tests/data/odr.tsv", import.meta.url), "utf8"))
  .split("\n")
  .map((line: string): string[] => line.split("\t"));

function reference(name: string): Record<string, number[]> {
  const out: Record<string, number[]> = {};
  for (const base of ["york", name]) {
    for (const [c, field, values] of table) {
      if (c === base && field && values !== undefined && field !== "field")
        out[field] = values.split(",").map(Number);
    }
  }
  return out;
}

const col = (values: number[]): number[][] => values.map((v: number): number[] => [v]);
const field = (f: Record<string, number[]>, name: string): number[] => f[name] ?? [];
const close = (a: number, b: number, rel: number, label: string): void => {
  assert.ok(
    Math.abs(a - b) <= rel * Math.max(Math.abs(b), 1e-300),
    `${label}: ${String(a)} ${String(b)}`,
  );
};

await test("Given the York data, when ODR_LINE runs, then b0, b1 and S match the reference", (): void => {
  const f = reference("york");
  const r = odr
    .odr_line(col(field(f, "x")), col(field(f, "y")), col(field(f, "sx")), col(field(f, "sy")))
    .flat();
  close(r[0] ?? NaN, field(f, "beta")[0] ?? NaN, 1e-8, "b0");
  close(r[1] ?? NaN, field(f, "beta")[1] ?? NaN, 1e-8, "b1");
  close(r[4] ?? NaN, field(f, "s")[0] ?? NaN, 1e-8, "S");
  assert.equal(r[5], 8);
  assert.equal(r.length, 6);
});

await test("Given the exponential data, when ODR_EXPONENTIAL runs, then the parameters match the reference", (): void => {
  const f = reference("expo");
  const r = odr
    .odr_exponential(
      col(field(f, "x")),
      col(field(f, "y")),
      col(field(f, "sx")),
      col(field(f, "sy")),
    )
    .flat();
  close(r[0] ?? NaN, field(f, "beta")[0] ?? NaN, 1e-6, "a");
  close(r[1] ?? NaN, field(f, "beta")[1] ?? NaN, 1e-6, "b");
  close(r[4] ?? NaN, field(f, "s")[0] ?? NaN, 1e-6, "S");
});

await test("Given the circle data, when ODR_CIRCLE runs, then the circle matches the reference", (): void => {
  const f = reference("circle");
  const x = field(f, "x");
  const rows = (v: number[]): number[][] =>
    Array.from({ length: v.length / 2 }, (_: unknown, i: number): number[] => [
      v[2 * i] ?? NaN,
      v[2 * i + 1] ?? NaN,
    ]);
  const r = odr.odr_circle(rows(x), rows(field(f, "sx"))).flat();
  field(f, "beta").forEach((e: number, k: number): void => {
    assert.ok(Math.abs((r[k] ?? NaN) - e) <= 1e-6 * Math.max(Math.abs(e), 1), `beta ${String(k)}`);
  });
  close(r[6] ?? NaN, field(f, "s")[0] ?? NaN, 1e-6, "S");
  assert.equal(r[7], x.length / 2 - 3);
});

await test("Given exact data of a quadratic and a power law, when fitted, then the parameters are found", (): void => {
  const x = [1, 2, 3, 4, 5, 6];
  const s = x.map((): number => 0.01);
  const quad = odr
    .odr_polynomial(
      2,
      col(x),
      col(x.map((v: number): number => 1 + 2 * v + 0.5 * v * v)),
      col(s),
      col(s),
    )
    .flat();
  assert.ok(
    Math.abs((quad[0] ?? NaN) - 1) < 1e-6 &&
      Math.abs((quad[1] ?? NaN) - 2) < 1e-6 &&
      Math.abs((quad[2] ?? NaN) - 0.5) < 1e-6,
  );
  const power = odr
    .odr_power(col(x), col(x.map((v: number): number => 3 * v ** 1.5)), col(s), col(s))
    .flat();
  assert.ok(Math.abs((power[0] ?? NaN) - 3) < 1e-6 && Math.abs((power[1] ?? NaN) - 1.5) < 1e-6);
});

await test("Given invalid input, when an ODR function runs, then #NUM! names the input", (): void => {
  const x = col([0, 1, 2]);
  const s = col([0.1, 0.1, 0.1]);
  assert.throws((): unknown => odr.odr_line(x, col([1, 2]), s, s), /#NUM!.*y/);
  assert.throws((): unknown => odr.odr_line(x, x, col([0.1]), s), /#NUM!.*sigma_x/);
  assert.throws((): unknown => odr.odr_polynomial(6, x, x, s, s), /#NUM!.*degree/);
  assert.throws((): unknown => odr.odr_exponential(x, col([1, 0, 2]), s, s), /#NUM!.*y/);
  assert.throws((): unknown => odr.odr_power(col([0, 1, 2]), col([1, 2, 3]), s, s), /#NUM!.*x/);
  assert.throws((): unknown => odr.odr_circle([[1, 2]], [[1, 1]]), /#NUM!.*points/);
});
