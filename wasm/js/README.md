# @ricemath/optim-small

Small optimizers (golden section, Brent, Nelder-Mead, Powell, Levenberg-Marquardt, Cholesky and
finite differences) of the Rust crate `ricemath-optim-small`, as a WebAssembly module with a
JavaScript wrapper. The wrapper computes nothing: every number comes from the module. Node 22 or later,
or a browser.

```sh
npm install @ricemath/optim-small
```

```js
import { load } from '@ricemath/optim-small';

// load() with no argument loads optim-small.wasm from this package.
const m = await load();
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const r = m.f64.brentMin((x) => (x - 1) * (x - 1) + 2, -4, 5, options);
console.log(r.x, r.value, r.iterations);
// load(bytes) also accepts the module bytes or a compiled WebAssembly.Module.
```

All functions, the status codes and the rules are in
[docs/wasm.md](https://github.com/ricemath/ricemath-optim-small-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your choice: see LICENSE-MIT, LICENSE-APACHE and NOTICE in this package.
