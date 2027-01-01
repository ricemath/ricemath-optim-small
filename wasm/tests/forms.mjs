// Number forms of the JavaScript package:
//   node --test wasm/tests/forms.mjs [WASM_FILE=path of the .wasm file]
// Reads docs/number-forms.tsv in place; the coverage test fails when a form of the list is missing.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, OptimSmallError } from '../js/optim-small.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmFile = process.env.WASM_FILE ?? `${root}target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`;
const m = await load(await readFile(wasmFile));
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const [head, ...lines] = (await readFile(`${root}docs/number-forms.tsv`, 'utf8')).split('\n').filter(Boolean).map((l) => l.split('\t'));
const rows = lines.map((cells) => Object.fromEntries(head.map((k, i) => [k, cells[i]])));
const header = await readFile(`${root}capi/include/ricemath_optimsmall.h`, 'utf8');
const readme = await readFile(`${root}wasm/js/README.md`, 'utf8');
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 0, ftol_rel: 0, gtol: 0, max_iter: 200, max_evals: 2000 };
const loose = { ...options, xtol_abs: 1e-3, xtol_rel: 1e-3 };
const quad = (x) => (x - 2) * (x - 2);

test('Given a form in docs/number-forms.tsv, when the coverage test runs, then this language has it or its page says why not', () => {
  for (const row of rows) {
    const name = camel(row.function);
    if (row.f32 !== '-') assert.equal(typeof m.f64[`${name}F32`], 'function', `${name}F32`);
    else assert.equal(m.f64[`${name}F32`], undefined, `${name}F32 must not exist`);
    if (row.ratio !== '-') {
      if (header.includes(`rm_optimsmall_${row.function}_ratio(`)) assert.equal(typeof m.f64[`${name}Ratio`], 'function', `${name}Ratio`);
      else {
        assert.equal(m.f64[`${name}Ratio`], undefined, `${name}Ratio must not exist`);
        assert.ok(readme.includes(`\`${name}\``) && /not in the C library/.test(readme), `${name} is named on the page`);
      }
    } else assert.equal(m.f64[`${name}Ratio`], undefined, `${name}Ratio must not exist`);
  }
});

test('Given the example of each form, when it runs, then it equals the plain function', () => {
  const plain = m.f64.golden(quad, 0, 5, options);
  const single = m.f64.goldenF32(quad, 0, 5, loose);
  assert.equal(single.x, Math.fround(single.x));
  assert.ok(Math.abs(single.x - 2) < 1e-3);
  const exact = m.f64.goldenRatio(quad, 0n, { num: 5n, den: 1n }, options);
  assert.deepEqual(exact, plain);
  assert.deepEqual(m.f64.goldenRatio(quad, { num: 0n, den: 3n }, 5n, options), plain);
  assert.deepEqual(m.f64.brentMinRatio(quad, 0n, 5n, options), m.f64.brentMin(quad, 0, 5, options));
  assert.deepEqual(m.f64.bracketMinRatio(quad, 5n, 4n, options), m.f64.bracketMin(quad, 5, 4, options));
  assert.deepEqual(m.f64.derivativeRichardsonRatio((x) => x * x, { num: 4n, den: 2n }), m.f64.derivativeRichardson((x) => x * x, 2));
  assert.deepEqual(m.f64.brentMinF32(quad, 0, 5, loose), m.f32.brentMin(quad, Math.fround(0), Math.fround(5), loose));
  assert.equal(m.f64.derivativeRichardsonF32((x) => x * x, 2).derivative, Math.fround(m.f64.derivativeRichardsonF32((x) => x * x, 2).derivative));
  assert.equal(m.f64.choleskyLogdetF32(1, [4]), m.f32.choleskyLogdet(1, [4]));
  assert.equal(m.f64.curveValueF32('michaelisMenten', [2, 0], 1), m.f32.curveValue('michaelisMenten', [2, 0], 1));
  assert.deepEqual(m.f64.standardErrorsF32(1, [4]), m.f32.standardErrors(1, [4]));
});

test('Given the integer 2^53 + 1, when a ratio form gets it, then the result is an error', () => {
  const big = 2n ** 53n + 1n;
  assert.throws(() => m.f64.goldenRatio(quad, 0n, big, options), OptimSmallError);
  assert.throws(() => m.f64.goldenRatio(quad, 0n, { num: big, den: 1n }, options), OptimSmallError);
  assert.throws(() => m.f64.goldenRatio(quad, 0n, 2n ** 64n, options), /64-bit/);
  assert.equal(m.f64.derivativeRichardsonRatio((x) => x, 2n ** 53n).derivative, 1);
});

test('Given a denominator of 0, when a ratio form gets it, then the result is an error', () => {
  assert.throws(() => m.f64.derivativeRichardsonRatio((x) => x, { num: 1n, den: 0n }), /denominator of 0/);
  assert.throws(() => m.f64.derivativeRichardsonRatio((x) => x, 2), OptimSmallError);
});

test('Given a value above the range of f32, when an f32 form gets it, then it is not a finite single-precision number', () => {
  assert.equal(Math.fround(1e39), Infinity);
  // The module rounds the input to infinity: the call is an error or gives no finite number.
  let finite = false;
  try {
    finite = Number.isFinite(m.f64.derivativeRichardsonF32((x) => x, 1e39).derivative);
  } catch (error) {
    assert.ok(error instanceof OptimSmallError);
  }
  assert.equal(finite, false);
});
