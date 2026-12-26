// Fits with errors in x and in y through the WebAssembly module:
//   node --test wasm/tests/odr.mjs [WASM_FILE=path of the .wasm file]
// Replays tests/data/odr.tsv (read in place) with the bounds of the Rust tests, and tests invalid inputs.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, OptimSmallError, STATUS } from '../js/optim-small.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmFile = process.env.WASM_FILE ?? `${root}target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`;
const m = await load(await readFile(wasmFile));
const lines = (await readFile(`${root}tests/data/odr.tsv`, 'utf8')).split('\n').map((l) => l.split('\t'));

/** The fields of a case; the case york fills the gaps. @param {string} name */
const reference = (name) => {
  /** @type {Record<string, number[]>} */
  const out = {};
  for (const base of ['york', name]) {
    for (const [c, field, values] of lines) {
      if (c === base && values !== undefined && field !== 'field') out[field] = values.split(',').map(Number);
    }
  }
  return out;
};
const tight = { xtol_abs: 1e-14, xtol_rel: 1e-14, ftol_abs: 0, ftol_rel: 1e-15, gtol: 0, max_iter: 10000, max_evals: 100000 };
const close = (a, b, rel, label = '') => assert.ok(Math.abs(a - b) <= rel * Math.max(Math.abs(b), 1e-300), `${label} ${a} vs ${b}`);
const line = (x, b, o) => { o[0] = b[0] + b[1] * x[0]; };
const lineD = (x, b, g, xd) => { g[0] = 1; g[1] = x[0]; xd[0] = b[1]; };
const data = (f) => [f.x.length, 1, 1, f.x, f.y, f.sx, f.sy];

test('Given the York data, when odrFit and odrFitFd run, then beta, S and dof match the reference', () => {
  const f = reference('york');
  const r = m.f64.odrFit(line, lineD, ...data(f), tight, f.start);
  close(r.beta[0], f.beta[0], 1e-9); close(r.beta[1], f.beta[1], 1e-9); close(r.s, f.s[0], 1e-9);
  assert.equal(r.dof, 8);
  assert.equal(r.delta.length, 10);
  assert.equal(r.cov.length, 4);
  const fd = m.f64.odrFitFd(line, ...data(f), tight, f.start);
  close(fd.beta[0], f.beta[0], 1e-6); close(fd.beta[1], f.beta[1], 1e-6); close(fd.s, f.s[0], 1e-6);
});

test('Given the exponential data, when odrFit runs, then beta, S and the corrections match the reference', () => {
  const f = reference('expo');
  const model = (x, b, o) => { o[0] = b[0] * Math.exp(b[1] * x[0]); };
  const deriv = (x, b, g, xd) => {
    const e = Math.exp(b[1] * x[0]);
    g[0] = e; g[1] = b[0] * x[0] * e; xd[0] = b[0] * b[1] * e;
  };
  const r = m.f64.odrFit(model, deriv, ...data(f), tight, f.start);
  close(r.beta[0], f.beta[0], 1e-7); close(r.beta[1], f.beta[1], 1e-7); close(r.s, f.s[0], 1e-7);
  f.delta.forEach((e, i) => assert.ok(Math.abs(r.delta[i] - e) <= 1e-7, `delta ${i}`));
});

test('Given the circle data, when odrFitImplicit runs, then beta and S match the reference', () => {
  const f = reference('circle');
  const n = f.x.length / 2;
  const model = (x, b, o) => { o[0] = (x[0] - b[0]) ** 2 + (x[1] - b[1]) ** 2 - b[2] ** 2; };
  const deriv = (x, b, g, xd) => {
    g[0] = -2 * (x[0] - b[0]); g[1] = -2 * (x[1] - b[1]); g[2] = -2 * b[2];
    xd[0] = 2 * (x[0] - b[0]); xd[1] = 2 * (x[1] - b[1]);
  };
  const r = m.f64.odrFitImplicit(model, deriv, n, 2, 1, f.x, [], f.sx, [], tight, f.start);
  f.beta.forEach((e, k) => assert.ok(Math.abs(r.beta[k] - e) <= 1e-6 * Math.max(Math.abs(e), 1), `beta ${k}`));
  close(r.s, f.s[0], 1e-6);
  assert.equal(r.dof, n - 3);
});

test('Given the York data with full covariance blocks, when odrFitCov and odrFixed run, then S matches and the fixed beta stays', () => {
  const f = reference('york');
  const n = f.x.length;
  const cov = [];
  for (let i = 0; i < n; i += 1) cov.push(f.sx[i] ** 2, 0, 0, f.sy[i] ** 2);
  const r = m.f64.odrFitCov(line, lineD, n, 1, 1, f.x, f.y, cov, tight, f.start);
  close(r.s, f.s[0], 1e-9);
  const g = m.f64.odrFixed(line, lineD, ...data(f), [false, true], [], [], tight, f.start);
  assert.equal(g.beta[1], f.start[1]);
  assert.equal(g.dof, 9);
  const bound = reference('york_bound');
  const b = m.f64.odrFixed(line, lineD, ...data(f), [], [], bound.upper, tight, bound.start);
  close(b.beta[1], bound.beta[1], 1e-7); close(b.s, bound.s[0], 1e-7);
});

test('Given the sizes, when odrWorkLen runs, then it gives the length of the Rust function', () => {
  assert.equal(m.f64.odrWorkLen(10, 2, 1, 1), 41);
});

test('Given a sigma list that is too short, when odrFit runs, then it throws invalid_input for sigma_x', () => {
  const f = reference('york');
  const args = data(f);
  args[5] = f.sx.slice(0, 3);
  assert.throws(() => m.f64.odrFit(line, lineD, ...args, tight, f.start), (e) => e instanceof OptimSmallError && e.code === 'invalid_input' && (e.status & 255) === STATUS.INVALID_INPUT);
});

test('Given a model that throws, when odrFit runs, then the error reaches the caller and not the module', () => {
  const f = reference('york');
  const boom = new Error('boom');
  assert.throws(() => m.f64.odrFit(() => { throw boom; }, lineD, ...data(f), tight, f.start), (e) => e === boom);
  assert.equal(m.f64.odrWorkLen(10, 2, 1, 1), 41);
});

test('Given the single precision module, when odrFit runs, then beta is close to the f64 result', () => {
  const f = reference('york');
  const r = m.f32.odrFit(line, lineD, ...data(f), { ...tight, xtol_abs: 1e-6, xtol_rel: 1e-6, ftol_rel: 1e-6 }, f.start);
  close(r.beta[1], f.beta[1], 1e-3);
});
