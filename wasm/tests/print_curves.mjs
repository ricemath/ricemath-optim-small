// Prints the results that the curve examples of wasm/js/README.md show.
import { readFile } from 'node:fs/promises';
import { load } from '../js/optim-small.js';

const m = await load(await readFile(process.argv[2]));
const p = [0.1, 1.3, 0.7, 4.0];
const d = [0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01];
const f = (v) => v.toFixed(6);
console.log(f(m.f64.curveValue('logistic4', p, 2.5)));
const g = m.f64.curveGradient('logistic4', p, 2.5);
console.log(f(g.value), g.gradient.map(f).join(' '));
console.log(m.f64.curveStart('logistic4', [0.1, 1, 10, 100], [0.2, 0.6, 2.5, 3.9]).map(f).join(' '));
console.log(String(m.f64.curveWorkLen('logistic4', 8)));
const x = [1, 2, 4, 8];
const y = [0.9, 1.5, 2.1, 2.5];
const w = [1, 1, 1, 1];
const o = { xtol_abs: 1e-10, xtol_rel: 1e-10, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const fit = m.f64.curveFit('michaelisMenten', x, y, w, o, m.f64.curveStart('michaelisMenten', x, y));
console.log(fit.x.map(f).join(' '), f(fit.value));
console.log(m.f64.curveCovariance('michaelisMenten', x, w, fit.value, fit.x).map(f).join(' '));
const v = m.f64.curveValueU('logistic4', p, d, 2.5);
console.log(f(v.value), f(v.sd));
console.log(f(m.f64.curveInverse('logistic4', p, 2.0)));
const i = m.f64.curveInverseU('logistic4', p, d, 2.0, 0.01);
console.log(f(i.value), f(i.sd));
console.log(f(m.f64.curveHalfResponse('logistic4', p)));
const h = m.f64.curveHalfResponseU('logistic4', p, d);
console.log(f(h.value), f(h.sd));
