# @ricemath/optim-small

This package calculates minima of functions and fits nonlinear least-squares models. It has golden section, Brent, Nelder-Mead, Powell, Levenberg-Marquardt, Cholesky and finite-difference functions. The code is the Rust crate `ricemath-optim-small`. The JavaScript wrapper computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/optim-small
```

Use Node 22 or later, or a browser. The package is an ES module only. Use `import`.

## Example (Node)

Save this program as `example.mjs`. Run it with `node example.mjs`.

```js
import { load, OptimSmallError } from '@ricemath/optim-small';

// load() with no argument loads optim-small.wasm from this package.
const m = await load();

const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const r = m.f64.brentMin((x) => (x - 1) * (x - 1) + 2, -4, 5, options);
console.log(r.x.toFixed(6), r.value.toFixed(6));
// prints: 1.000000 2.000000

const l = m.f64.choleskyFactor(2, [4, 2, 2, 3]);
console.log(m.f64.choleskySolve(2, l, [2, 1]).join(' '));
// prints: 0.5 0

try {
  m.f64.choleskyFactor(2, [1, 2, 2, 1]);
} catch (e) {
  if (!(e instanceof OptimSmallError)) throw e;
  console.log(e.status, e.code);
  // prints: 4 not_positive_definite
}
```

## Example (browser)

```js
import { load } from '@ricemath/optim-small';

const m = await load();
```

With no argument, `load()` finds `optim-small.wasm` next to `optim-small.js`. It uses the URL `new URL('optim-small.wasm', import.meta.url)`. In a browser, it gets the file with `fetch`.

A bundler can move the file. In that case, pass the bytes or a `WebAssembly.Module` to `load`. Replace `wasmUrl` with the URL that your bundler gives for the file.

```js
const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const fromBytes = await load(bytes);

const module = await WebAssembly.compileStreaming(fetch(wasmUrl));
const fromModule = await load(module);
```

## Functions

`load(source)` is asynchronous. It returns `version`, `exports`, `functionNames`, `f64` and `f32`. The package also exports `STATUS` and `OptimSmallError`.

`f64` and `f32` each have the members in this table.

| Members | Arguments | Purpose |
|---|---|---|
| `golden`, `brentMin` | `f, a, b, options` | Minimize a scalar function between two endpoints. |
| `bracketMin` | `f, a, b, options` | Find three points that bracket a minimum. |
| `nelderMead`, `powell` | `f, options, x` | Minimize a function without derivatives. |
| `nelderMeadBounded`, `powellBounded` | `f, options, x, lower, upper` | Minimize without derivatives inside bounds. |
| `levenbergMarquardt` | `residual, jacobian, m, options, x` | Fit least squares with your Jacobian. |
| `levenbergMarquardtFd` | `residual, m, options, x` | Fit least squares with a finite-difference Jacobian. |
| `levenbergMarquardtWeighted` | `residual, jacobian, m, weights, options, x` | Fit weighted least squares. |
| `levenbergMarquardtRobust` | `residual, jacobian, m, loss, fScale, options, x` | Fit least squares with a robust loss. |
| `gradientFd`, `gradientRichardson` | `f, x` | Estimate a gradient. |
| `derivativeRichardson` | `f, x` | Estimate the derivative of a scalar function. |
| `hessianFd` | `f, x` | Estimate a Hessian. |
| `jacobianFd` | `f, x, r0` | Estimate a Jacobian. |
| `choleskyFactor` | `n, a` | Factor a symmetric positive definite matrix. |
| `choleskySolve` | `n, l, b` | Solve a linear system with the factor. |
| `choleskyLogdet`, `choleskyInverse` | `n, l` | Calculate the log determinant or the inverse from the factor. |
| `choleskyRank1Update` | `n, l, v` | Update the factor with one vector. |
| `covariance` | `m, n, cost, jac` | Calculate the covariance of fitted parameters. |
| `covarianceUnscaled` | `m, n, jac` | Calculate the covariance without the residual variance factor. |
| `standardErrors`, `correlation` | `n, cov` | Calculate standard errors or correlations from a covariance matrix. |
| `nelderMeadWorkLen`, `powellWorkLen` | `n` | Give the work length of the Rust function. |
| `lmWorkLen`, `lmRobustWorkLen` | `m, n` | Give the work length of the Rust function. |
| `call` | `name, args, callbacks?` | Make a raw call by function name. |

Matrices are row-major lists. `options` has seven fields, and all are required: `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol`, `max_iter` and `max_evals`. `loss` is `linear`, `softL1`, `huber`, `cauchy`, `arctan` or its number. The functions `residual` and `jacobian` get `(x, out)`. They must fill `out`.

## Errors

A failed call throws `OptimSmallError`, which extends `Error`. It has these fields:

- `status`: the full status code.
- `code`: the name of the error kind.
- `input`: the name of the failed input, or an empty string.
- `reason`: the reason text.
- `values`: the raw result list. After an iteration limit, it holds the best result.

The low byte of `status` is the kind. Compare `status & 255` with the `STATUS` constants.

| `STATUS` | Value |
|---|---|
| `OK` | 0 |
| `INVALID_INPUT` | 1 |
| `NON_FINITE_VALUE` | 2 |
| `ITERATION_LIMIT` | 3 |
| `NOT_POSITIVE_DEFINITE` | 4 |
| `NULL_POINTER` | 5 |
| `PANIC` | 6 |
| `UNKNOWN_ERROR` | 7 |
| `BAD_CALL` | 100 |

An unknown name, a bad argument or a missing option gives `BAD_CALL`. If your callback throws, the wrapper throws the same value again after the call returns. A panic in the module gives a `WebAssembly.RuntimeError`. Do not use that instance again.

## Numbers and accuracy

- All inputs and outputs are JavaScript numbers.
- `f64` calculates in 64-bit floating point.
- `f32` calculates in 32-bit floating point. It rounds inputs and callback values to f32. It widens outputs exactly.
- A count above 2^53 is a `bigint`.
- A list can have at most 16777216 values.
- You define the units of parameters, objective values and residuals. Scale residuals to compatible units.
- Native parity tests cover 29 functions in both precisions. Equality of native and WebAssembly results is not yet proved for all fixtures.
- One module instance serves one thread. Make one instance for each worker thread.

## Documentation

Read [docs/wasm.md](https://github.com/ricemath/ricemath-optim-small/blob/HEAD/docs/wasm.md) for the full wrapper guide.

## Licence

MIT OR Apache-2.0, at your choice. See the files LICENSE-MIT, LICENSE-APACHE and NOTICE in this package.
