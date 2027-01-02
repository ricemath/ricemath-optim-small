// Calibration curves through the WebAssembly module:
//   node --test wasm/tests/calibration.mjs [WASM_FILE=path of the .wasm file]
// Replays tests/data/calibration_curves.tsv (read in place) with the bounds of the Rust tests, and
// tests invalid inputs. The module comes from `cargo build --release --target wasm32-unknown-unknown
// -p ricemath-optim-small-wasm` (the gate builds it first).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, OptimSmallError } from '../js/optim-small.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmFile = process.env.WASM_FILE ?? `${root}target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`;
const m = await load(await readFile(wasmFile));
const list = (text) => (text === '' ? [] : text.split(',').map(Number));
const NAMES = { logistic4: 'logistic4', logistic5: 'logistic5', michaelis_menten: 'michaelisMenten' };

const text = await readFile(`${root}tests/data/calibration_curves.tsv`, 'utf8');
const rows = text.split('\n').filter((l) => l !== '' && !l.startsWith('#') && !l.startsWith('kind\t')).map((line) => {
  const c = line.split('\t');
  assert.equal(c.length, 9, line.slice(0, 60));
  assert.ok(c[1] in NAMES, `unknown curve ${c[1]}`);
  return { kind: c[0], curve: NAMES[c[1]], p: list(c[2]), xs: list(c[3]), ys: list(c[4]), w: list(c[5]), cov: list(c[6]), extra: list(c[7]), e: list(c[8]) };
});
const of = (kind) => {
  const found = rows.filter((r) => r.kind === kind);
  assert.ok(found.length > 0, `no rows of kind ${kind}`);
  return found;
};
const close = (got, want, rel, floor, what) => {
  assert.ok(Math.abs(got - want) <= rel * Math.abs(want) + floor, `${what}: ${got} vs ${want}`);
};
const peak = (values) => values.reduce((a, v) => Math.max(a, Math.abs(v)), 0);
const options = { xtol_abs: 1e-13, xtol_rel: 1e-13, ftol_abs: 2 ** -52, ftol_rel: 2 ** -52, gtol: 0, max_iter: 2000, max_evals: 20000 };

test('Given the reference rows, when value and gradient run, then they match the bounds of the Rust test', () => {
  for (const r of of('value')) {
    const f = m.f64.curveValue(r.curve, r.p, r.xs[0]);
    close(f, r.e[0], 1e-13, 1e-14, 'value');
    const g = m.f64.curveGradient(r.curve, r.p, r.xs[0]);
    assert.equal(g.value, f);
    const scale = peak(r.e.slice(1));
    g.gradient.forEach((v, i) => close(v, r.e[1 + i], 1e-11, 1e-13 * scale, 'gradient'));
  }
  for (const r of of('value_u')) {
    const v = m.f64.curveValueU(r.curve, r.p, r.cov, r.xs[0]);
    close(v.value, r.e[0], 1e-13, 1e-14, 'value');
    close(v.sd, r.e[1], 1e-9, 1e-14, 'sd');
  }
});

test('Given the reference rows, when inverse and half response run, then they match the bounds of the Rust test', () => {
  for (const r of of('inverse')) close(m.f64.curveInverse(r.curve, r.p, r.ys[0]), r.e[0], 1e-9, 0, 'inverse');
  for (const r of of('inverse_u')) {
    const v = m.f64.curveInverseU(r.curve, r.p, r.cov, r.ys[0], r.extra[0]);
    close(v.value, r.e[0], 1e-9, 0, 'x');
    close(v.sd, r.e[1], 1e-7, 0, 'sd');
  }
  for (const r of of('half')) close(m.f64.curveHalfResponse(r.curve, r.p), r.e[0], 1e-10, 0, 'half');
  for (const r of of('half_u')) {
    const v = m.f64.curveHalfResponseU(r.curve, r.p, r.cov);
    close(v.value, r.e[0], 1e-10, 0, 'half');
    close(v.sd, r.e[1], 1e-7, 0, 'half sd');
  }
});

test('Given the reference rows, when a fit runs from the start values, then parameters, cost and covariance match', () => {
  for (const [kind, tolP] of [['fit_exact', 1e-6], ['fit_noise', 1e-5]]) {
    for (const r of of(kind)) {
      const n = r.p.length;
      const start = m.f64.curveStart(r.curve, r.xs, r.ys);
      assert.equal(start.length, n);
      assert.equal(Number(m.f64.curveWorkLen(r.curve, r.xs.length)) > 0, true);
      const fit = m.f64.curveFit(r.curve, r.xs, r.ys, r.w, options, start);
      fit.x.forEach((v, i) => close(v, r.e[i], tolP, tolP, 'parameter'));
      close(fit.value, r.e[n], 1e-6, 1e-12, 'cost');
      const cov = m.f64.curveCovariance(r.curve, r.xs, r.w, fit.value, fit.x);
      const scale = peak(r.e.slice(n + 1));
      cov.forEach((v, i) => close(v, r.e[n + 1 + i], 1e-3, 1e-3 * scale + 1e-14, 'covariance'));
    }
  }
});

test('Given inputs that are not valid, then the call throws an OptimSmallError that names the input', () => {
  const p = [0.1, 1.3, 0.7, 4.0];
  assert.throws(() => m.f64.curveInverse('logistic4', p, 5.0), (e) => e instanceof OptimSmallError && e.input === 'y');
  assert.throws(() => m.f64.curveValue('logistic4', p, -1), (e) => e instanceof OptimSmallError);
  assert.throws(() => m.f64.curveValue('logistic5', [0, 1, 0, 1, -1], 1), (e) => e instanceof OptimSmallError);
  assert.throws(() => m.f64.curveValue('cubic', p, 1), (e) => e instanceof OptimSmallError && e.status === 100);
  for (const r of of('no_curve')) {
    assert.throws(() => m.f64.curveStart(r.curve, r.xs, r.ys), (e) => e instanceof OptimSmallError && e.input === 'y');
  }
});

test('Given f32, when a value and its inverse run, then the round trip holds to 1e-3', () => {
  const p = [0.1, 1.3, 0.7, 4.0];
  const y = m.f32.curveValue('logistic4', p, 2.5);
  close(m.f32.curveInverse('logistic4', p, y), 2.5, 1e-3, 0, 'round trip');
});

test('Given a list of values, when the batch calls run, then each entry equals the scalar call and a bad entry names its index', () => {
  const p = [2, 0];
  const batch = m.f64.curveValueBatch('michaelisMenten', p, [1, 2, 3]);
  assert.deepEqual(batch, [1, 2, 3].map((x) => m.f64.curveValue('michaelisMenten', p, x)));
  assert.deepEqual(m.f64.curveInverseBatch('michaelisMenten', p, [1, 0.5]), [1, 0.5].map((y) => m.f64.curveInverse('michaelisMenten', p, y)));
  assert.deepEqual(m.f64.curveValueBatchF32('michaelisMenten', p, [1, 2]), m.f32.curveValueBatch('michaelisMenten', p, [1, 2]));
  assert.throws(() => m.f64.curveInverseBatch('michaelisMenten', p, [1, 5, 0.5]), (error) => error instanceof OptimSmallError && error.index === 1);
  assert.throws(() => m.f64.curveValue('michaelisMenten', [2], 1), (error) => error instanceof OptimSmallError && error.index === undefined);
});
