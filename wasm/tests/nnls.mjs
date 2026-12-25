// NNLS and bounded least squares through the WebAssembly module:
//   node --test wasm/tests/nnls.mjs [WASM_FILE=path of the .wasm file]
// Replays tests/data/nnls.tsv (read in place) with the bounds of the Rust tests, and tests invalid inputs.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, OptimSmallError } from '../js/optim-small.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmFile = process.env.WASM_FILE ?? `${root}target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`;
const m = await load(await readFile(wasmFile));
const list = (t) => t.split(',').map(Number);
const rows = (await readFile(`${root}tests/data/nnls.tsv`, 'utf8')).split('\n').map((l) => l.split('\t'));
const scale = (a, mm, n, b) => {
  let n1 = 0;
  for (let j = 0; j < n; j += 1) {
    let s = 0;
    for (let i = 0; i < mm; i += 1) s += Math.abs(a[i * n + j]);
    n1 = Math.max(n1, s);
  }
  return n1 * Math.max(1, ...b.map(Math.abs));
};

test('Given the 80 generated NNLS problems, then x, w and the residual match the reference', () => {
  let seen = 0;
  for (const c of rows.filter((r) => r[0] === 'nnls')) {
    const mm = Number(c[2]); const n = Number(c[3]); const a = list(c[4]); const b = list(c[5]);
    const wx = list(c[7]); const ww = list(c[8]); const wr = Number(c[9]);
    const r = m.f64.nnls(mm, n, a, b);
    const sc = scale(a, mm, n, b);
    const mx = Math.max(1, ...wx.map(Math.abs));
    for (let j = 0; j < n; j += 1) {
      assert.ok(Math.abs(r.x[j] - wx[j]) <= 1e-10 * (Math.abs(wx[j]) + 1e-10 * mx), `${c[1]} x[${j}]`);
      assert.ok(Math.abs(r.dual[j] - ww[j]) <= 1e-9 * sc, `${c[1]} w[${j}]`);
    }
    assert.ok(Math.abs(r.residualNorm - wr) <= 1e-10 * wr + 1e-13 * sc, `${c[1]} residual`);
    seen += 1;
  }
  assert.equal(seen, 80);
});

test('Given the generated bounded problems, then x and the residual match the reference', () => {
  let seen = 0;
  for (const c of rows.filter((r) => r[0] === 'bounded')) {
    const mm = Number(c[2]); const n = Number(c[3]); const a = list(c[4]); const b = list(c[5]);
    const [lo, hi] = c[6].split(';').map(list);
    const wx = list(c[7]); const wr = Number(c[9]);
    const r = m.f64.boundedLeastSquares(mm, n, a, b, lo, hi);
    for (let j = 0; j < n; j += 1) {
      assert.ok(r.x[j] >= lo[j] && r.x[j] <= hi[j], `${c[1]} bounds`);
      assert.ok(Math.abs(r.x[j] - wx[j]) <= 1e-9 * (1 + Math.abs(wx[j])), `${c[1]} x[${j}]`);
    }
    assert.ok(Math.abs(r.residualNorm - wr) <= 1e-9 * (Math.abs(wr) + 1e-12), `${c[1]} residual`);
    seen += 1;
  }
  assert.equal(seen, 363);
});

test('Given the small problems, then work length, weights, covariance and the sum rule hold', () => {
  const a = [1, 0, 1, 1, 1, 2];
  const r = m.f64.nnls(3, 2, a, [4, 2, 1]);
  assert.ok(Math.abs(r.x[0] - 7 / 3) < 1e-12 && r.x[1] === 0 && r.freeCount === 1);
  assert.equal(Number(m.f64.nnlsWorkLen(3, 2)), 20);
  const w = m.f64.nnlsWeighted(3, 2, a, [4, 2, 1], [1, 2, 4]);
  assert.ok(w.residualNorm > 0);
  const cov = m.f64.nnlsCovariance(3, 2, [1, 0, 0, 1, 1, 1], [1, 0], 2);
  assert.ok(Math.abs(cov[0] - 1) < 1e-13 && cov[1] === 0 && cov[3] === 0);
  const s = m.f64.nnlsWithSumConstraint(3, 2, [1, 0, 0, 1, 1, 1], [0.9, 0.5, 1.2], 1);
  assert.ok(Math.abs(s.x[0] + s.x[1] - 1) < 1e-6);
});

test('Given inputs that are not valid, then the call throws an OptimSmallError that names the input', () => {
  const a = [1, 0, 0, 1];
  assert.throws(() => m.f64.nnls(0, 2, a, [1, 1]), (e) => e instanceof OptimSmallError && e.input === 'm');
  assert.throws(() => m.f64.nnls(2, 2, [Number.NaN, 0, 0, 1], [1, 1]), (e) => e instanceof OptimSmallError && e.input === 'a');
  assert.throws(() => m.f64.nnlsWeighted(2, 2, a, [1, 1], [1, 0]), (e) => e instanceof OptimSmallError && e.input === 'sigma');
  assert.throws(() => m.f64.boundedLeastSquares(2, 2, a, [1, 1], [0, 2], [1, 1]), (e) => e instanceof OptimSmallError && e.input === 'lower');
});
