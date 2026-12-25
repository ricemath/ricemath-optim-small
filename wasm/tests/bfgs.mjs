// BFGS and L-BFGS through the WebAssembly module:
//   node --test wasm/tests/bfgs.mjs [WASM_FILE=path of the .wasm file]
// Replays tests/data/bfgs.tsv (read in place) with the bounds of the Rust tests, and tests invalid inputs.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, OptimSmallError } from '../js/optim-small.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmFile = process.env.WASM_FILE ?? `${root}target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`;
const m = await load(await readFile(wasmFile));
const rows = (await readFile(`${root}tests/data/bfgs.tsv`, 'utf8')).split('\n').map((l) => l.split('\t')).filter((r) => r[0] === 'bfgs');
const options = (gtol) => ({ xtolAbs: 0, xtolRel: 0, ftolAbs: 0, ftolRel: 0, gtol, maxIter: 10000, maxEvals: 100000 });

// The generator problem: A_ii = 10 + i, A_ij = 1 / (1 + |i - j|), b_i = (-1)^i (i + 1) / 3.
const quad = (n) => (v, g) => {
  let value = 0;
  for (let i = 0; i < n; i += 1) {
    let ax = 0;
    for (let j = 0; j < v.length; j += 1) ax += (i === j ? 10 + i : 1 / (1 + Math.abs(i - j))) * v[j];
    const b = ((i % 2 === 0 ? 1 : -1) * (i + 1)) / 3;
    g[i] = ax - b;
    value += v[i] * (0.5 * ax - b);
  }
  return value;
};
const rosen = (v, g) => {
  g.fill(0);
  let value = 0;
  for (let i = 0; i + 1 < v.length; i += 1) {
    const t = v[i + 1] - v[i] * v[i];
    value += 100 * t * t + (1 - v[i]) * (1 - v[i]);
    g[i] += -400 * v[i] * t - 2 * (1 - v[i]);
    g[i + 1] += 200 * t;
  }
  return value;
};
const start = (problem, n) => Array.from({ length: n }, (_, i) => (problem === 'rosenbrock' && i % 2 === 0 ? -1.2 : problem === 'rosenbrock' ? 1 : 0));

test('Given the reference minimizers, then bfgs and lbfgs agree within the bounds of the Rust tests', () => {
  for (const c of rows) {
    const n = Number(c[2]);
    const want = c[3].split(',').map(Number);
    const rosenbrock = c[1] === 'rosenbrock';
    const f = rosenbrock ? rosen : quad(n);
    const [gtol, tol, history] = rosenbrock ? [1e-8, 1e-5, 10] : [1e-11, 1e-9, 40];
    const a = m.f64.bfgs(f, options(gtol), start(c[1], n));
    const b = m.f64.lbfgs(f, history, options(gtol), start(c[1], n));
    assert.equal(a.jacobians, a.evaluations);
    for (let i = 0; i < n; i += 1) {
      assert.ok(Math.abs(a.x[i] - want[i]) < tol, `${c[1]} ${n} bfgs x[${i}]`);
      assert.ok(Math.abs(b.x[i] - want[i]) < tol, `${c[1]} ${n} lbfgs x[${i}]`);
    }
  }
  assert.ok(rows.length >= 20);
});

test('Given no gradient, then bfgsFd finds the n = 5 minimizer and counts 2 n + 1 evaluations per gradient', () => {
  const c = rows.find((r) => r[1] === 'quadratic' && r[2] === '5');
  const g = new Float64Array(5);
  const f = quad(5);
  const r = m.f64.bfgsFd((v) => f(v, g), options(1e-6), start('quadratic', 5));
  c[3].split(',').forEach((w, i) => assert.ok(Math.abs(r.x[i] - Number(w)) < 1e-6));
  assert.equal(r.evaluations, r.jacobians * 11);
});

test('Given the work lengths, then they match the Rust formulas', () => {
  assert.equal(m.f64.bfgsWorkLen(2), 18);
  assert.equal(m.f64.bfgsFdWorkLen(2), 20);
  assert.equal(m.f64.lbfgsWorkLen(3, 5), 58);
});

test('Given invalid inputs, then an error with the name of the input is thrown', () => {
  const f = (v, g) => { g[0] = 2 * v[0]; return v[0] * v[0]; };
  assert.throws(() => m.f64.bfgs(f, options(0), []), (e) => e instanceof OptimSmallError && e.input === 'x');
  assert.throws(() => m.f64.bfgs(f, options(-1), [1]), (e) => e instanceof OptimSmallError && e.input === 'gtol');
  assert.throws(() => m.f64.lbfgs(f, 0, options(0), [1]), (e) => e instanceof OptimSmallError && e.input === 'history');
});

test('Given a callback that throws, then the error reaches the caller and not the module', () => {
  assert.throws(() => m.f64.bfgs(() => { throw new RangeError('stop'); }, options(0), [1]), RangeError);
  assert.throws(() => m.f64.bfgsFd(() => { throw new RangeError('stop'); }, options(0), [1]), RangeError);
});

test('Given a function without a lower limit, then the iteration limit error is thrown', () => {
  assert.throws(() => m.f64.bfgs((v, g) => { g[0] = 1; return v[0]; }, { ...options(0), gtol: 0 }, [0]), (e) => e instanceof OptimSmallError && e.code === 'iteration_limit');
});
