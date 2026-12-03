// Example of docs/wasm.md: node wasm/js/example.mjs <path of the .wasm file>
import { readFile } from 'node:fs/promises';
import { load, OptimSmallError } from './optim-small.js';

const m = await load(await readFile(process.argv[2]));
const o = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const sq = (x) => (x - 1) * (x - 1) + 2;
const rosen = (x) => 100 * (x[1] - x[0] * x[0]) ** 2 + (1 - x[0]) ** 2;

console.log('version', m.version);
const g = m.f64.golden(sq, -4, 5, o);
console.log('golden', g.x, g.value, g.stop);
const b = m.f64.brentMin(sq, -4, 5, o);
console.log('brentMin', b.x, b.value, b.iterations);
const n = m.f64.nelderMead(rosen, o, [-1.2, 1]);
console.log('nelderMead', n.x, n.value, n.stop);
console.log('choleskyFactor', m.f64.choleskyFactor(2, [4, 2, 2, 3]));
console.log('gradientFd', m.f64.gradientFd(rosen, [1, 1]).gradient);
console.log('nelderMeadWorkLen', m.f64.nelderMeadWorkLen(3));
try {
  m.f64.choleskyFactor(2, [1, 2, 2, 1]);
} catch (e) {
  if (!(e instanceof OptimSmallError)) throw e;
  console.log('error', e.status, e.code, e.input, e.reason);
}
