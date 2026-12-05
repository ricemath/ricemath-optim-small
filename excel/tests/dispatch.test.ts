import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, OptimSmallError, STATUS } from "../../wasm/js/optim-small.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_OPTIM_SMALL_WASM;
assert.ok(path, "RICEMATH_OPTIM_SMALL_WASM must name the wasm module");
const module = await load(await readFile(path));
setEngine(module);

await test("four custom functions preserve wrapper f64 bits and input ranges", (): void => {
  for (const a of [
    [
      [4, 2],
      [2, 3],
    ],
    [[9]],
  ]) {
    const n = a.length;
    const flat = a.flat();
    const l = module.f64.choleskyFactor(n, flat);
    const range = Array.from({ length: n }, (_: unknown, i: number): number[] =>
      l.slice(i * n, (i + 1) * n),
    );
    const b = Array.from({ length: n }, (_: unknown, i: number): number[] => [i + 1]);
    const column = (values: readonly number[]): number[][] =>
      values.map((x: number): number[] => [x]);
    assert.deepEqual(functions.cholesky_factor(a, n), column(l));
    assert.deepEqual(
      functions.cholesky_solve(range, n, b),
      column(module.f64.choleskySolve(n, l, b.flat())),
    );
    assert.equal(functions.cholesky_logdet(range, n), module.f64.choleskyLogdet(n, l));
    assert.deepEqual(
      functions.cholesky_inverse(range, n, a),
      column(module.f64.choleskyInverse(n, l)),
    );
    assert.deepEqual(a.flat(), flat);
  }
});

await test("invalid dimensions and short ranges name their input with NUM", (): void => {
  for (const n of [0, -1, 1.5, NaN, Infinity, 2 ** 32]) {
    assert.throws((): unknown => functions.cholesky_factor([[4]], n), /#NUM!.*n/);
  }
  assert.throws((): unknown => functions.cholesky_factor([[4]], 2), /#NUM!.*a/);
  assert.throws((): unknown => functions.cholesky_solve([[2]], 1, []), /#NUM!.*b/);
  assert.throws((): unknown => functions.cholesky_logdet([[0]], 1), /#NUM!.*l/);
  assert.throws((): unknown => functions.cholesky_inverse([[2]], 1, []), /#NUM!.*out/);
  assert.throws((): unknown => functions.cholesky_factor([[-1]], 1), /#VALUE!/);
});

await test("error factory maps wrapper errors and preserves other exceptions", (): void => {
  const other = new Error("host failure");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    (e: unknown): boolean => e === other,
  );
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const status of [
    STATUS.INVALID_INPUT,
    769,
    STATUS.NON_FINITE_VALUE,
    770,
    STATUS.PANIC,
    1030,
  ]) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new OptimSmallError(status, "kind", "a", "reason");
        }),
      (status & 255) === STATUS.PANIC ? /#VALUE!.*a/ : /#NUM!.*a/,
    );
  }
});
