# @ricemath/optim-small, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it. They use it when they must tune a design or fit a model to measurements.
Example: you measure how fast a cup of tea cools, at ten times. You want the cooling rate that matches your ten readings best. You give the library a rule that shows how far a guess is from the readings. The library returns the best rate and tells you how sure it is.
The library is small. It does not use extra memory by itself, so it also runs on small devices.

This package is the JavaScript and TypeScript form of the Rust crate `ricemath-optim-small`. The JavaScript code computes nothing. Every number comes from the packaged `.wasm` file (WebAssembly, a compact code format that Node and browsers run).

## Install

```sh
npm install @ricemath/optim-small
```

- Supported: Node 22 or later, and current browsers that run WebAssembly.
- The package is an ES module only. Use `import`. It has type declarations for TypeScript.
- Release 0.1.1 is on npm (2026-12-10).

```js
import { load, OptimSmallError, STATUS } from '@ricemath/optim-small';
```

## Quick start

### Node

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

### Browser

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

`load(source)` is asynchronous. It returns `version`, `exports`, `functionNames`, `f64` and `f32`. The package also exports `STATUS` and `OptimSmallError`. `f64` and `f32` each have the members in this table.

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
| `curveValue`, `curveGradient`, `curveInverse` | `curve, p, x` (`y` for `curveInverse`) | Calibration curve: response, slopes, or the concentration for a reading. |
| `curveValueBatch`, `curveInverseBatch` | `curve, p, x` (`y` for `curveInverseBatch`) | Calibration curve: the same as `curveValue` or `curveInverse` for a list of values. |
| `curveStart`, `curveFit`, `curveCovariance` | see the sections below | Calibration curve: start values, weighted fit, error bars of the fit. |
| `curveValueU`, `curveInverseU`, `curveHalfResponse`, `curveHalfResponseU`, `curveWorkLen` | see the sections below | Calibration curve: values with uncertainty, half response, work length. |
| `covariance` | `m, n, cost, jac` | Calculate the covariance of fitted parameters. |
| `covarianceUnscaled` | `m, n, jac` | Calculate the covariance without the residual variance factor. |
| `standardErrors`, `correlation` | `n, cov` | Calculate standard errors or correlations from a covariance matrix. |
| `nelderMeadWorkLen`, `powellWorkLen` | `n` | Give the work length of the Rust function. |
| `lmWorkLen`, `lmRobustWorkLen` | `m, n` | Give the work length of the Rust function. |
| `odrFit`, `odrFitCov`, `odrFitFd`, `odrFitImplicit`, `odrFixed` | see the sections below | Fit a model with errors in x and in y (orthogonal distance regression). |
| `odrWorkLen` | `n, p, m, q` | Give the work length of the Rust function. |
| `call` | `name, args, callbacks?` | Make a raw call by function name. |

Matrices are row-major lists (row after row in one list). `options` has seven fields, and all are required: `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol`, `max_iter` and `max_evals`. `loss` is `linear`, `softL1`, `huber`, `cauchy`, `arctan` or its number. The functions `residual` and `jacobian` get `(x, out)`. They must fill `out`.

The members `golden`, `brentMin`, `bracketMin`, `nelderMead`, `powell`, `levenbergMarquardt`, `levenbergMarquardtFd`, `covariance`, `gradientFd`, `jacobianFd`, `choleskyFactor`, `choleskySolve` and the three `...WorkLen` members have their own section below. The other members work in the same way. They are `nelderMeadBounded`, `powellBounded`, `levenbergMarquardtWeighted`, `levenbergMarquardtRobust`, `lmRobustWorkLen`, `gradientRichardson`, `derivativeRichardson`, `hessianFd`, `choleskyLogdet`, `choleskyInverse`, `choleskyRank1Update`, `covarianceUnscaled`, `standardErrors`, `correlation` and `call`. Their arguments are in the table above and in `optim-small.d.ts`.

In the sections below, `m` is the loaded module. Each example starts with the lines `import { load } from '@ricemath/optim-small'; const m = await load();`. The text block after each example is its printed result.

- [`bracketMin`](#bracketmin)
- [`golden`](#golden)
- [`brentMin`](#brentmin)
- [`nelderMead`](#neldermead)
- [`nelderMeadWorkLen`](#neldermeadworklen)
- [`powell`](#powell)
- [`powellWorkLen`](#powellworklen)
- [`levenbergMarquardt`](#levenbergmarquardt)
- [`levenbergMarquardtFd`](#levenbergmarquardtfd)
- [`lmWorkLen`](#lmworklen)
- [`covariance`](#covariance)
- [`gradientFd`](#gradientfd)
- [`jacobianFd`](#jacobianfd)
- [`choleskyFactor`](#choleskyfactor)
- [`choleskySolve`](#choleskysolve)
- [`odrFit`](#odrfit)
- [`odrFitCov`](#odrfitcov)
- [`odrFitFd`](#odrfitfd)
- [`odrFitImplicit`](#odrfitimplicit)
- [`odrFixed`](#odrfixed)
- [`odrWorkLen`](#odrworklen)

### `bracketMin`

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

- **Call:** `m.f64.bracketMin(f, a, b, options)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | your units | Your rule. It gets one number and returns one number. | Must return a finite number at the start points. |
| `a` | `number` | your units | First start point. | Finite. Not equal to `b`. |
| `b` | `number` | your units | Second start point. | Finite. Not equal to `a`. |
| `options` | `Options` | see text | The search settings. All seven fields are required. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |

- **Result:** An object `Bracket`: three points `a`, `b`, `c` (your units), their values `fa`, `fb`, `fc` and `evaluations`. The value `fb` is not above `fa` and `fc`.
- **Errors:**
  - `invalid_input` (status 1): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): `f(a)` is not finite. Make the rule return a finite number.
  - `iteration_limit` (status 3): the search used all `max_evals` calls, for example when the curve only goes down. `e.values` holds the best point. `e.values` holds the best result. Raise the limit or loosen a tolerance.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const r = m.f64.bracketMin((x) => (x - 1) * (x - 1) + 2, 5, 4, options);
console.log(r.a, r.b, r.c, r.evaluations);
```

```text
2.381966011250105 -0.2360679774997898 -4.47213595499958 5
```

- **Method:** It walks downhill with steps that grow by the golden ratio, until the curve goes up again.
- **Single precision:** use `m.f32.bracketMin`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `golden`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

- **Call:** `m.f64.golden(f, a, b, options)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | your units | Your rule. It gets one number and returns one number. | Must return a finite number at the start points. |
| `a` | `number` | your units | First limit of the interval. | Finite. Not equal to `b`. |
| `b` | `number` | your units | Second limit of the interval. | Finite. Not equal to `a`. |
| `options` | `Options` | see text | The search settings. All seven fields are required. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |

- **Result:** An object `Scalar`: `x` (the best input), `value` (the function value at `x`), `bracket` (`[lo, hi]`, the last interval), `iterations`, `evaluations` (counts) and `stop` (reason code: 0 tolerance, 1 gradient, 2 small step, 3 no progress, 4 unknown).
- **Errors:**
  - `invalid_input` (status 1): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): both first values are not finite. Make the rule return a finite number.
  - `iteration_limit` (status 3): the search reached `max_iter` or `max_evals`. `e.values` holds the best result. Raise the limit or loosen a tolerance.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const r = m.f64.golden((x) => (x - 1) * (x - 1) + 2, -4, 5, options);
console.log(r.x.toFixed(6), r.value.toFixed(6), r.stop);
```

```text
1.000000 2.000000 0
```

- **Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.
- **Single precision:** use `m.f32.golden`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `brentMin`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

- **Call:** `m.f64.brentMin(f, a, b, options)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | your units | Your rule. It gets one number and returns one number. | Must return a finite number at the start points. |
| `a` | `number` | your units | First limit of the interval. | Finite. Not equal to `b`. |
| `b` | `number` | your units | Second limit of the interval. | Finite. Not equal to `a`. |
| `options` | `Options` | see text | The search settings. All seven fields are required. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |

- **Result:** An object `Scalar`: `x` (the best input), `value` (the function value at `x`), `bracket` (`[lo, hi]`, the last interval), `iterations`, `evaluations` (counts) and `stop` (reason code: 0 tolerance, 1 gradient, 2 small step, 3 no progress, 4 unknown).
- **Errors:**
  - `invalid_input` (status 1): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): the first value is not finite. Make the rule return a finite number.
  - `iteration_limit` (status 3): the search reached `max_iter` or `max_evals`. `e.values` holds the best result. Raise the limit or loosen a tolerance.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const r = m.f64.brentMin((x) => (x - 1) * (x - 1) + 2, -4, 5, options);
console.log(r.x.toFixed(6), r.value.toFixed(6), r.stop);
```

```text
1.000000 2.000000 0
```

- **Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.
- **Single precision:** use `m.f32.brentMin`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `nelderMead`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

- **Call:** `m.f64.nelderMead(f, options, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number[]) => number` | your units | Your rule. It gets a list and returns one number. | Must return a finite number. |
| `options` | `Options` | see text | The search settings. All seven fields are required. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
| `x` | `ArrayLike<number>` | your units | The start point. | At least 1 number. Each number finite. |

- **Result:** An object `Minimum`: `x` (the best point, a list), `value` (the best value), `iterations`, `evaluations`, `jacobians` and `stop` (reason code: 0 tolerance, 1 gradient, 2 small step, 3 no progress, 4 unknown). The wrapper makes the work list itself. The jacobians count is the largest 32-bit value (4294967295) because this method has no Jacobian.
- **Errors:**
  - `invalid_input` (status 1): `x` is empty or holds a number that is not finite, or an option is not valid. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): the value at the start is not finite. Make the rule return a finite number.
  - `iteration_limit` (status 3): the search reached `max_iter` or `max_evals`. `e.values` holds the best point. `e.values` holds the best result. Raise the limit or loosen a tolerance.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const rosenbrock = (x) => (1 - x[0]) ** 2 + 100 * (x[1] - x[0] ** 2) ** 2;
const r = m.f64.nelderMead(rosenbrock, options, [-1.2, 1]);
console.log(r.x.map((v) => v.toFixed(4)).join(' '), r.stop);
```

```text
1.0000 1.0000 0
```

- **Method:** It moves a small shape of n+1 points (a simplex) downhill by reflection, expansion, contraction and shrink.
- **Single precision:** use `m.f32.nelderMead`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `nelderMeadWorkLen`

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

- **Call:** `m.f64.nelderMeadWorkLen(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | The number of inputs. | A whole number. |

- **Result:** `number` (a `bigint` above 2^53): the length of the work list, a count of numbers. The JavaScript functions make this list for you.
- **Errors:**
  - None. It does not fail.
- **Example:**

```js
console.log(m.f64.nelderMeadWorkLen(2));
```

```text
15
```

- **Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.
- **Single precision:** use `m.f32.nelderMeadWorkLen`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `powell`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

- **Call:** `m.f64.powell(f, options, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number[]) => number` | your units | Your rule. It gets a list and returns one number. | Must return a finite number. |
| `options` | `Options` | see text | The search settings. All seven fields are required. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
| `x` | `ArrayLike<number>` | your units | The start point. | At least 1 number. Each number finite. |

- **Result:** An object `Minimum`: `x` (the best point, a list), `value` (the best value), `iterations`, `evaluations`, `jacobians` and `stop` (reason code: 0 tolerance, 1 gradient, 2 small step, 3 no progress, 4 unknown). The wrapper makes the work list itself. The jacobians count is the largest 32-bit value (4294967295) because this method has no Jacobian.
- **Errors:**
  - `invalid_input` (status 1): `x` is empty or holds a number that is not finite, or an option is not valid. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): the value at the start is not finite. Make the rule return a finite number.
  - `iteration_limit` (status 3): the search reached `max_iter` or `max_evals`, or a line search fails. `e.values` holds the best point. `e.values` holds the best result. Raise the limit or loosen a tolerance.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const rosenbrock = (x) => (1 - x[0]) ** 2 + 100 * (x[1] - x[0] ** 2) ** 2;
const r = m.f64.powell(rosenbrock, options, [-1.2, 1]);
console.log(r.x.map((v) => v.toFixed(4)).join(' '), r.stop);
```

```text
1.0000 1.0000 0
```

- **Method:** It searches for the lowest point along one direction at a time, and then replaces a direction by the net move.
- **Single precision:** use `m.f32.powell`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `powellWorkLen`

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

- **Call:** `m.f64.powellWorkLen(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | The number of inputs. | A whole number. |

- **Result:** `number` (a `bigint` above 2^53): the length of the work list, a count of numbers.
- **Errors:**
  - None. It does not fail.
- **Example:**

```js
console.log(m.f64.powellWorkLen(2));
```

```text
10
```

- **Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.
- **Single precision:** use `m.f32.powellWorkLen`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `levenbergMarquardt`

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

- **Call:** `m.f64.levenbergMarquardt(residual, jacobian, m, options, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `residual` | `(x: number[], out: Float64Array) => void` | your units | Your rule. It writes the `m` residuals into `out`. | Must fill every place of `out`. |
| `jacobian` | `(x: number[], out: Float64Array) => void` | residual units per model unit | Your rule. It writes the `m` by `n` table of slopes into `out`, row by row. | Must fill every place of `out`. |
| `m` | `number` | count | The number of residuals. | At least the length of `x`. |
| `options` | `Options` | see text | The search settings. All seven fields are required. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
| `x` | `ArrayLike<number>` | your units | The start values of the model. | At least 1 number. Each number finite. |

- **Result:** An object `Minimum`: `x` (the best point, a list), `value` (the best value), `iterations`, `evaluations`, `jacobians` and `stop` (reason code: 0 tolerance, 1 gradient, 2 small step, 3 no progress, 4 unknown). `value` is the final cost: half the sum of the squared residuals.
- **Errors:**
  - `invalid_input` (status 1): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, or an option is not valid. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): the first residuals are not finite. Make the rule return a finite number.
  - `iteration_limit` (status 3): the search reached `max_iter` or `max_evals`. `e.values` holds the best values. `e.values` holds the best result. Raise the limit or loosen a tolerance.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const t = [0, 1, 2, 3];
const y = [1.0, 0.6, 0.37, 0.22];
const residual = (p, out) => { for (let i = 0; i < 4; i++) out[i] = p[0] * Math.exp(-p[1] * t[i]) - y[i]; };
const jacobian = (p, out) => { for (let i = 0; i < 4; i++) { const e = Math.exp(-p[1] * t[i]); out[2 * i] = e; out[2 * i + 1] = -p[0] * t[i] * e; } };
const r = m.f64.levenbergMarquardt(residual, jacobian, 4, options, [1, 0.1]);
console.log(r.x.map((v) => v.toFixed(4)).join(' '), r.value.toFixed(6));
```

```text
0.9988 0.5027 0.000020
```

- **Method:** It takes steps that blend the Gauss-Newton step and the steepest descent step, and it solves each step with a Cholesky factorization.
- **Single precision:** use `m.f32.levenbergMarquardt`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `levenbergMarquardtFd`

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

- **Call:** `m.f64.levenbergMarquardtFd(residual, m, options, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `residual` | `(x: number[], out: Float64Array) => void` | your units | Your rule. It writes the `m` residuals into `out`. | Must fill every place of `out`. |
| `m` | `number` | count | The number of residuals. | At least the length of `x`. |
| `options` | `Options` | see text | The search settings. All seven fields are required. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
| `x` | `ArrayLike<number>` | your units | The start values of the model. | At least 1 number. Each number finite. |

- **Result:** An object `Minimum`: `x` (the best point, a list), `value` (the best value), `iterations`, `evaluations`, `jacobians` and `stop` (reason code: 0 tolerance, 1 gradient, 2 small step, 3 no progress, 4 unknown). `value` is the final cost: half the sum of the squared residuals.
- **Errors:**
  - `invalid_input` (status 1): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, or an option is not valid. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): a residual is not finite. Make the rule return a finite number.
  - `iteration_limit` (status 3): the search reached `max_iter` or `max_evals`. `e.values` holds the best values. `e.values` holds the best result. Raise the limit or loosen a tolerance.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const t = [0, 1, 2, 3];
const y = [1.0, 0.6, 0.37, 0.22];
const residual = (p, out) => { for (let i = 0; i < 4; i++) out[i] = p[0] * Math.exp(-p[1] * t[i]) - y[i]; };
const jacobian = (p, out) => { for (let i = 0; i < 4; i++) { const e = Math.exp(-p[1] * t[i]); out[2 * i] = e; out[2 * i + 1] = -p[0] * t[i] * e; } };
const r = m.f64.levenbergMarquardtFd(residual, 4, options, [1, 0.1]);
console.log(r.x.map((v) => v.toFixed(4)).join(' '), r.value.toFixed(6));
```

```text
0.9988 0.5027 0.000020
```

- **Method:** It is the same method as `levenberg_marquardt`, with slopes from forward finite differences.
- **Single precision:** use `m.f32.levenbergMarquardtFd`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `lmWorkLen`

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

- **Call:** `m.f64.lmWorkLen(m, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | count | The number of residuals. | A whole number. |
| `n` | `number` | count | The number of model values. | A whole number. |

- **Result:** `number` (a `bigint` above 2^53): the length of the work list, a count of numbers.
- **Errors:**
  - None. It does not fail.
- **Example:**

```js
console.log(m.f64.lmWorkLen(4, 2));
```

```text
30
```

- **Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.
- **Single precision:** use `m.f32.lmWorkLen`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `covariance`

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

- **Call:** `m.f64.covariance(m, n, cost, jac)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | count | The number of residuals. | More than `n`. |
| `n` | `number` | count | The number of model values. | At least 1. |
| `cost` | `number` | residual units squared | Half the sum of the squared residuals at the fit. | Finite and at least 0. |
| `jac` | `ArrayLike<number>` | residual units per model unit | The table of slopes at the fitted values, `m` rows and `n` columns, row by row. | At least `m` times `n` numbers. |

- **Result:** `readonly number[]`: the `n` by `n` covariance table, row by row. The square roots of its diagonal are the error bars, in the units of the model values.
- **Errors:**
  - `invalid_input` (status 1): `n` is 0, `m` is not more than `n`, `jac` is too short, or `cost` is not finite or is below 0. `input` names the failed argument. Correct that argument.
  - `not_positive_definite` (status 4): the slope table is singular, for example when a column is all zeros. Give a symmetric positive definite matrix.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const t = [0, 1, 2, 3];
const y = [1.0, 0.6, 0.37, 0.22];
const residual = (p, out) => { for (let i = 0; i < 4; i++) out[i] = p[0] * Math.exp(-p[1] * t[i]) - y[i]; };
const jacobian = (p, out) => { for (let i = 0; i < 4; i++) { const e = Math.exp(-p[1] * t[i]); out[2 * i] = e; out[2 * i + 1] = -p[0] * t[i] * e; } };
const fit = m.f64.levenbergMarquardt(residual, jacobian, 4, options, [1, 0.1]);
const jac = new Float64Array(8);
jacobian(fit.x, jac);
const cov = m.f64.covariance(4, 2, fit.value, jac);
console.log(cov.map((v) => v.toExponential(3)).join(' '));
```

```text
1.853e-5 1.079e-5 1.079e-5 2.142e-5
```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and scales it by the residual variance.
- **Single precision:** use `m.f32.covariance`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `gradientFd`

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

- **Call:** `m.f64.gradientFd(f, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number[]) => number` | your units | Your rule. It gets a list and returns one number. | Must return a finite number. |
| `x` | `ArrayLike<number>` | your units | The start point. | At least 1 number. Each number finite. |

- **Result:** An object `Gradient`: `gradient` (the slopes, one for each input, in result units per input unit) and `evaluations` (2 for each input).
- **Errors:**
  - `invalid_input` (status 1): `x` is empty or holds a number that is not finite. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): a value of `f` is not finite. Make the rule return a finite number.
- **Example:**

```js
const g = m.f64.gradientFd((x) => x[0] * x[0] + 3 * x[1], [1, 2]);
console.log(g.gradient.map((v) => v.toFixed(6)).join(' '), g.evaluations);
```

```text
2.000000 3.000000 4
```

- **Method:** It uses central finite differences with a step of about the cube root of the machine precision times the input.
- **Single precision:** use `m.f32.gradientFd`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `jacobianFd`

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

- **Call:** `m.f64.jacobianFd(f, x, r0)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number[], out: Float64Array) => void` | your units | Your rule. It writes its results into `out`. | Must fill every place of `out`. |
| `x` | `ArrayLike<number>` | your units | The start point. | At least 1 number. Each number finite. |
| `r0` | `ArrayLike<number>` | result units | The results of `f` at `x`. | Not empty. Up to date. |

- **Result:** An object `JacobianResult`: `jacobian` (`m` by `n` slopes, row by row, `m` is the length of `r0`) and `evaluations` (1 for each input).
- **Errors:**
  - `invalid_input` (status 1): `x` is empty or holds a number that is not finite, or `r0` is empty. `input` names the failed argument. Correct that argument.
  - `non_finite_value` (status 2): a result of `f` is not finite. Make the rule return a finite number.
- **Example:**

```js
const f = (x, out) => { out[0] = x[0] * x[1]; out[1] = x[0] + x[1]; };
const r0 = new Float64Array(2);
f([1, 2], r0);
const r = m.f64.jacobianFd(f, [1, 2], r0);
console.log(r.jacobian.map((v) => v.toFixed(4)).join(' '), r.evaluations);
```

```text
2.0000 1.0000 1.0000 1.0000 2
```

- **Method:** It uses forward finite differences with a step of about the square root of the machine precision times the input.
- **Single precision:** use `m.f32.jacobianFd`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `choleskyFactor`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

- **Call:** `m.f64.choleskyFactor(n, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | The size of the matrix. | At least 1. |
| `a` | `ArrayLike<number>` | your units | The matrix, row by row. Only the lower triangle counts. | At least `n` times `n` numbers. |

- **Result:** `readonly number[]`: the `n` by `n` list, row by row. Its lower triangle holds the factor. The input `a` is not changed.
- **Errors:**
  - `invalid_input` (status 1): `n` is 0 or `a` is too short. `input` names the failed argument. Correct that argument.
  - `not_positive_definite` (status 4): the matrix has a pivot that is not above zero. Give a symmetric positive definite matrix.
- **Example:**

```js
const l = m.f64.choleskyFactor(2, [4, 2, 2, 3]);
console.log(l.map((v) => v.toFixed(6)).join(' '));
```

```text
2.000000 2.000000 1.000000 1.414214
```

- **Method:** It writes the matrix A as L times the mirror of L, column by column.
- **Single precision:** use `m.f32.choleskyFactor`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `choleskySolve`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

- **Call:** `m.f64.choleskySolve(n, l, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | The size of the matrix. | At least 1. |
| `l` | `ArrayLike<number>` | your units | The factor from `choleskyFactor`, row by row. | At least `n` times `n` numbers. |
| `b` | `ArrayLike<number>` | your units | The right-hand side. | At least `n` numbers. |

- **Result:** `readonly number[]`: the answer, `n` numbers. Its units are the units of `b` divided by the units of the matrix.
- **Errors:**
  - `invalid_input` (status 1): `n` is 0, `l` is too short, or `b` is too short. `input` names the failed argument. Correct that argument.
- **Example:**

```js
const l = m.f64.choleskyFactor(2, [4, 2, 2, 3]);
console.log(m.f64.choleskySolve(2, l, [2, 1]).map((v) => v.toFixed(6)).join(' '));
```

```text
0.500000 0.000000
```

- **Method:** It solves with the triangle forward, and then with its mirror backward.
- **Single precision:** use `m.f32.choleskySolve`. It has the same arguments and result. It rounds inputs and callback values to 32 bits, and it widens the outputs exactly. Its results differ from `f64` in the last digits.

### `curveValue`

**In plain words:** Gives the response of a calibration curve at one concentration.

- **Call:** `m.f64.curveValue(curve, p, x)`
- **Inputs:** `curve` is `'logistic4'`, `'logistic5'` or `'michaelisMenten'`. `p` holds the parameters: `[a, b, ln c, d]`, `[a, b, ln c, d, g]` or `[vmax, ln km]`. `x` is the concentration, above 0 (0 or more for `michaelisMenten`). Units: those of your readings and your concentrations.
- **Result:** `number`, the response.
- **Errors:** `invalid_input` (status 1): `p` or `x` is not valid. `input` names it.
- **Example:**

```js
console.log(m.f64.curveValue('logistic4', [0.1, 1.3, 0.7, 4.0], 2.5).toFixed(6));
```

```text
2.322356
```

- **Method:** `f = d + (a - d) / (1 + exp(b (ln x - ln c)))`, computed as in the Rust function `curve_value`.

### `curveGradient`

**In plain words:** Gives the response and its slope with respect to each parameter.

- **Call:** `m.f64.curveGradient(curve, p, x)`
- **Inputs:** as `curveValue`.
- **Result:** `{ value, gradient }`: the response, and one slope for each parameter in the order of `p`.
- **Errors:** as `curveValue`.
- **Example:**

```js
const g = m.f64.curveGradient('logistic4', [0.1, 1.3, 0.7, 4.0], 2.5);
console.log(g.value.toFixed(6), g.gradient.map((v) => v.toFixed(6)).join(' '));
```

```text
2.322356 0.430165 0.206770 -1.242774 0.569835
```

- **Method:** The chain rule on the formula.

### `curveStart`

**In plain words:** Finds start values for a fit from the data itself.

- **Call:** `m.f64.curveStart(curve, x, y)`
- **Inputs:** `x` and `y` are the concentrations and the readings: the same length, finite, at least as many points as the curve has parameters.
- **Result:** `readonly number[]`, the start values in the order of `p`.
- **Errors:** `invalid_input` (status 1): the data is not valid, or it has no curve in it (the two end readings are equal, or all `michaelisMenten` readings are 0). `input` is `y` in that case.
- **Example:**

```js
console.log(m.f64.curveStart('logistic4', [0.1, 1, 10, 100], [0.2, 0.6, 2.5, 3.9]).map((v) => v.toFixed(6)).join(' '));
```

```text
0.200000 1.132054 1.864057 3.900000
```

- **Method:** The plateaus come from the end readings. The slope and `ln c` come from a line through the scaled readings.

### `curveWorkLen`

**In plain words:** Tells how many spare numbers a fit of `m` points needs in the Rust function.

- **Call:** `m.f64.curveWorkLen(curve, m)`
- **Inputs:** `curve`, and `m`, the number of points.
- **Result:** `number` (a `bigint` above 2^53), the work length. The wrapper makes the work list for you; the number is for your information.
- **Errors:** it does not fail for a valid `curve`.
- **Example:**

```js
console.log(String(m.f64.curveWorkLen('logistic4', 8)));
```

```text
92
```

- **Method:** The larger of the fit work length and `m n + n n + n`.

### `curveFit`

**In plain words:** Fits the curve to your readings by weighted least squares.

- **Call:** `m.f64.curveFit(curve, x, y, weights, options, p)`
- **Inputs:** `x` and `y` as `curveStart`. `weights` has one number per point, 0 or more (use `1 / s^2`). `options` has the seven fields of the other fits. `p` holds the start values (take them from `curveStart`).
- **Result:** `{ value, iterations, evaluations, jacobians, stop, x }`: half the weighted sum of squares, the counts, the stop code, and the fitted parameters in `x`.
- **Errors:** `invalid_input` (status 1) for a bad input, `non_finite_value` (status 2) when the start is not finite, and `iteration_limit` (status 3) when a limit is reached.
- **Example:**

```js
const x = [1, 2, 4, 8];
const y = [0.9, 1.5, 2.1, 2.5];
const o = { xtol_abs: 1e-10, xtol_rel: 1e-10, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const fit = m.f64.curveFit('michaelisMenten', x, y, [1, 1, 1, 1], o, m.f64.curveStart('michaelisMenten', x, y));
console.log(fit.x.map((v) => v.toFixed(6)).join(' '), fit.value.toFixed(6));
```

```text
3.317679 0.908018 0.003487
```

- **Method:** Levenberg-Marquardt with the slopes of `curveGradient`. The second parameter is `ln km`, so `km` stays above 0.

### `curveCovariance`

**In plain words:** Gives the error bars of the fitted parameters.

- **Call:** `m.f64.curveCovariance(curve, x, weights, cost, p)`
- **Inputs:** `x`, `weights`, the `value` of the fit as `cost`, and the fitted `p`. The fit needs more points than parameters.
- **Result:** `readonly number[]`, the covariance, `n` by `n` row by row.
- **Errors:** `invalid_input` (status 1) for a bad input, `not_positive_definite` (status 4) when the fit has no clear minimum.
- **Example:**

```js
const x = [1, 2, 4, 8];
const y = [0.9, 1.5, 2.1, 2.5];
const o = { xtol_abs: 1e-10, xtol_rel: 1e-10, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 0, max_iter: 1000, max_evals: 10000 };
const fit = m.f64.curveFit('michaelisMenten', x, y, [1, 1, 1, 1], o, m.f64.curveStart('michaelisMenten', x, y));
console.log(m.f64.curveCovariance('michaelisMenten', x, [1, 1, 1, 1], fit.value, fit.x).map((v) => v.toFixed(6)).join(' '));
```

```text
0.020003 0.014264 0.014264 0.011826
```

- **Method:** `s^2 (J^T W J)^-1`, with `s^2 = 2 cost / (m - n)`.

### `curveValueU`

**In plain words:** Gives the response of the fitted curve and its standard uncertainty.

- **Call:** `m.f64.curveValueU(curve, p, cov, x)`
- **Inputs:** as `curveValue`, and `cov`, the covariance of `p` from `curveCovariance` (`n` by `n`).
- **Result:** `{ value, sd }`.
- **Errors:** as `curveValue`, or `cov` has the wrong length.
- **Example:**

```js
const d = [0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01];
const r = m.f64.curveValueU('logistic4', [0.1, 1.3, 0.7, 4.0], d, 2.5);
console.log(r.value.toFixed(6), r.sd.toFixed(6));
```

```text
2.322356 0.144810
```

- **Method:** The first-order rule `sqrt(g^T cov g)` with the slopes of `curveGradient`.

### `curveInverse`

**In plain words:** Gives the concentration that makes a given reading.

- **Call:** `m.f64.curveInverse(curve, p, y)`
- **Inputs:** `y` is the reading. It must lie between the two plateaus.
- **Result:** `number`, the concentration.
- **Errors:** `invalid_input` (status 1): `p` is not valid, or `y` is on or outside a plateau. `input` is `y` in that case.
- **Example:**

```js
console.log(m.f64.curveInverse('logistic4', [0.1, 1.3, 0.7, 4.0], 2.0).toFixed(6));
```

```text
1.935844
```

- **Method:** The formula solved for `x`.

### `curveValueBatch`

**In plain words:** Gives the responses of one calibration curve at many concentrations in one call.

- **Call:** `m.f64.curveValueBatch(curve, p, x)`
- **Inputs:** as `curveValue`, but `x` is a list of concentrations.
- **Result:** `readonly number[]`, one response for each entry of `x`, in the same order.
- **Errors:** as `curveValue`. The call evaluates all entries. If one entry is not valid, the call throws an error for the first such entry, and `index` gives its position, counted from 0.
- **Example:**

```js
console.log(m.f64.curveValueBatch('michaelisMenten', [2, 0], [1, 2]).map((v) => v.toFixed(6)).join(' '));
```

```text
1.000000 1.333333
```

- **Method:** The same as `curveValue` for each entry, computed as in the Rust function `curve_value_batch`.
- **Single precision:** use `m.f32.curveValueBatch` or `m.f64.curveValueBatchF32`.

### `curveInverseBatch`

**In plain words:** Gives the concentrations that make many readings of one calibration curve in one call.

- **Call:** `m.f64.curveInverseBatch(curve, p, y)`
- **Inputs:** as `curveInverse`, but `y` is a list of readings.
- **Result:** `readonly number[]`, one concentration for each entry of `y`, in the same order.
- **Errors:** as `curveInverse`. The call evaluates all entries. If one entry is not valid, the call throws an error for the first such entry, and `index` gives its position, counted from 0.
- **Example:**

```js
console.log(m.f64.curveInverseBatch('michaelisMenten', [2, 0], [1, 0.5]).map((v) => v.toFixed(6)).join(' '));
```

```text
1.000000 0.333333
```

- **Method:** The same as `curveInverse` for each entry, computed as in the Rust function `curve_inverse_batch`.
- **Single precision:** use `m.f32.curveInverseBatch` or `m.f64.curveInverseBatchF32`.

### `curveInverseU`

**In plain words:** Gives the concentration for a reading and its standard uncertainty.

- **Call:** `m.f64.curveInverseU(curve, p, cov, y, sigmaY)`
- **Inputs:** as `curveInverse`, `cov`, and `sigmaY`, the standard uncertainty of the reading (0 or more).
- **Result:** `{ value, sd }`.
- **Errors:** as `curveInverse`, or `cov` or `sigma_y` is not valid.
- **Example:**

```js
const d = [0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01];
const r = m.f64.curveInverseU('logistic4', [0.1, 1.3, 0.7, 4.0], d, 2.0, 0.01);
console.log(r.value.toFixed(6), r.sd.toFixed(6));
```

```text
1.935844 0.222327
```

- **Method:** The first-order rule on the inverse. It is poor near a plateau.

### `curveHalfResponse`

**In plain words:** Gives the concentration where the curve is half way between its two plateaus.

- **Call:** `m.f64.curveHalfResponse(curve, p)`
- **Inputs:** `curve` and `p`.
- **Result:** `number`, the concentration.
- **Errors:** `invalid_input` (status 1): `p` is not valid.
- **Example:**

```js
console.log(m.f64.curveHalfResponse('logistic4', [0.1, 1.3, 0.7, 4.0]).toFixed(6));
```

```text
2.013753
```

- **Method:** `c` for `logistic4`, `km` for `michaelisMenten`, and a shifted point for `logistic5`.

### `curveHalfResponseU`

**In plain words:** Gives the half-response concentration and its standard uncertainty.

- **Call:** `m.f64.curveHalfResponseU(curve, p, cov)`
- **Inputs:** `curve`, `p` and `cov`.
- **Result:** `{ value, sd }`.
- **Errors:** `invalid_input` (status 1): `p` or `cov` is not valid.
- **Example:**

```js
const d = [0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01];
const r = m.f64.curveHalfResponseU('logistic4', [0.1, 1.3, 0.7, 4.0], d);
console.log(r.value.toFixed(6), r.sd.toFixed(6));
```

```text
2.013753 0.201375
```

- **Method:** The first-order rule on the half-response formula.

### Least squares with non-negative or bounded unknowns

`m.f64.nnls(m, n, a, b)` finds `x >= 0` that makes `A x` close to `b` in least squares. `a` is `m` rows and `n` columns (1 to 64), row by row, in units of `b` per unit of `x`; `b` has `m` numbers. The result has `residualNorm` (the units of `b`), `iterations`, `freeCount`, `x` and `dual` (`A'(b - A x)`). These functions have the same result and the same input rules:

| Member | Arguments | Purpose |
|---|---|---|
| `nnls` | `m, n, a, b` | Unknowns that are 0 or more. |
| `nnlsWeighted` | `m, n, a, b, sigma` | The same, with a standard deviation above 0 for each row. |
| `boundedLeastSquares` | `m, n, a, b, lower, upper` | Unknowns between bounds; a bound may be `Infinity`. |
| `nnlsWithSumConstraint` | `m, n, a, b, total` | Unknowns that are 0 or more and add up to `total` (0 or more). |
| `nnlsCovariance` | `m, n, a, x, residualNorm` | Covariance of the free unknowns, as an array of `n * n` numbers, for the fixed free set. |
| `nnlsWorkLen` | `m, n` | The work size `m*n + 2*m + 4*n` of the Rust function (the module allocates it for you). |

An invalid input throws an `OptimSmallError` whose `input` names the argument (`m`, `n`, `a`, `b`, `sigma`, `lower`, `total`). The test `wasm/tests/nnls.mjs` replays `tests/data/nnls.tsv` and checks one invalid input. Example: `m.f64.nnls(3, 2, [1, 0, 1, 1, 1, 2], [4, 2, 1])` gives `x` equal to `[2.3333, 0]` and `residualNorm` equal to `2.1602`.

### `bfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

- **Call:** `m.f64.bfgs(f, options, x)`
- **Inputs:** `f(x, g)` writes the slopes into `g` and returns the value. `options` has all seven fields; set `gtol` above 0. `x` is the start point, at least 1 finite number.
- **Result:** An object `Minimum`: `x`, `value`, `iterations`, `evaluations`, `jacobians` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value` and `iteration_limit`. An error thrown in `f` passes to your code unchanged.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 1e-8, max_iter: 1000, max_evals: 10000 };
const r = m.f64.bfgs((x, g) => { g[0] = 2 * (x[0] - 1); g[1] = 2 * (x[1] - 3); return (x[0] - 1) ** 2 + (x[1] - 3) ** 2; }, options, [0, 0]);
console.log(r.x.map((v) => v.toFixed(4)).join(' '));
```

```text
1.0000 3.0000
```

### `bfgsWorkLen`

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

- **Call:** `m.f64.bfgsWorkLen(n)`
- **Inputs:** `n`, a whole number of inputs.
- **Result:** `number`: the length of the work list, a count of numbers. The wrapper makes the work list itself.
- **Errors:** None.
- **Example:**

```js
console.log(m.f64.bfgsWorkLen(2));
```

```text
18
```

### `bfgsFd`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

- **Call:** `m.f64.bfgsFd(f, options, x)`
- **Inputs:** `f(x)` returns the value. `options` has all seven fields; set `gtol` above 0. `x` is the start point, at least 1 finite number.
- **Result:** An object `Minimum`: `x`, `value`, `iterations`, `evaluations`, `jacobians` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value` and `iteration_limit`. An error thrown in `f` passes to your code unchanged.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 1e-8, max_iter: 1000, max_evals: 10000 };
const r = m.f64.bfgsFd((x) => (x[0] - 1) ** 2 + (x[1] - 3) ** 2, options, [0, 0]);
console.log(r.x.map((v) => v.toFixed(4)).join(' '));
```

```text
1.0000 3.0000
```

### `bfgsFdWorkLen`

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

- **Call:** `m.f64.bfgsFdWorkLen(n)`
- **Inputs:** `n`, a whole number of inputs.
- **Result:** `number`: the length of the work list, a count of numbers. The wrapper makes the work list itself.
- **Errors:** None.
- **Example:**

```js
console.log(m.f64.bfgsFdWorkLen(2));
```

```text
20
```

### `lbfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

- **Call:** `m.f64.lbfgs(f, history, options, x)`
- **Inputs:** `f(x, g)` writes the slopes into `g` and returns the value. `options` has all seven fields; set `gtol` above 0. `x` is the start point, at least 1 finite number. `history` is at least 1.
- **Result:** An object `Minimum`: `x`, `value`, `iterations`, `evaluations`, `jacobians` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value` and `iteration_limit`. An error thrown in `f` passes to your code unchanged.
- **Example:**

```js
const options = { xtol_abs: 1e-9, xtol_rel: 1e-9, ftol_abs: 1e-12, ftol_rel: 1e-12, gtol: 1e-8, max_iter: 1000, max_evals: 10000 };
const r = m.f64.lbfgs((x, g) => { g[0] = 2 * (x[0] - 1); g[1] = 2 * (x[1] - 3); return (x[0] - 1) ** 2 + (x[1] - 3) ** 2; }, 5, options, [0, 0]);
console.log(r.x.map((v) => v.toFixed(4)).join(' '));
```

```text
1.0000 3.0000
```

### `lbfgsWorkLen`

**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

- **Call:** `m.f64.lbfgsWorkLen(n, history)`
- **Inputs:** `n`, a whole number of inputs, and `history`, the number of kept steps.
- **Result:** `number`: the length of the work list, a count of numbers. The wrapper makes the work list itself.
- **Errors:** None.
- **Example:**

```js
console.log(m.f64.lbfgsWorkLen(3, 5));
```

```text
58
```

### `odrFit`

**In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.

- **Call:** `m.f64.odrFit(model, deriv, n, m, q, x, y, sigmaX, sigmaY, options, beta)`
- **Inputs:** `model(x, beta, out)` writes the `q` model values at the `m` x values into `out`. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `n` is the number of points, `m` the x values and `q` the y values of a point (at most 8 each). `x` and `y` are lists of `n*m` and `n*q` numbers, row by row. `sigmaX` and `sigmaY` are the standard deviations, with the same sizes (0 is allowed). `options` has all seven fields. `beta` is the start list (1 to 32 numbers; `n*q` at least `p`). Give a good start value.
- **Result:** An object: `beta` (the best parameters), `delta` (the corrections of x, `n*m` numbers), `cov` (the first-order covariance of `beta`, `p*p` numbers), `s` (the sum of squares), `dof` (degrees of freedom), `scale` (`s/dof`; multiply `cov` by it to scale it), `iterations`, `evaluations` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value`, `not_positive_definite` (the matrix of a point is singular) and `iteration_limit` (`values` holds the best result). An error thrown in `model` or `deriv` passes to your code unchanged; it never crosses into the module.
- **Example:**

```js
const options = { xtol_abs: 1e-12, xtol_rel: 1e-12, ftol_abs: 0, ftol_rel: 1e-14, gtol: 0, max_iter: 1000, max_evals: 10000 };
const model = (x, b, out) => { out[0] = b[0] + b[1] * x[0]; };
const deriv = (x, b, g, xd) => { g[0] = 1; g[1] = x[0]; xd[0] = b[1]; };
const x = [0, 1, 2, 3, 4], y = [1, 3, 5, 7, 9], sx = [0.1, 0.1, 0.1, 0.1, 0.1], sy = [0.2, 0.2, 0.2, 0.2, 0.2];
const r = m.f64.odrFit(model, deriv, 5, 1, 1, x, y, sx, sy, options, [0, 1]);
console.log(r.beta.map((v) => v.toFixed(4)).join(' '), r.dof);
```

```text
1.0000 2.0000 3
```

### `odrFitCov`

**In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.

- **Call:** `m.f64.odrFitCov(model, deriv, n, m, q, x, y, cov, options, beta)`
- **Inputs:** As `odrFit`, but `cov` replaces `sigmaX` and `sigmaY`: for each point it holds a symmetric matrix of side `m+q` (x first, then y) in squared units, row by row. `model(x, beta, out)` writes the `q` model values at the `m` x values into `out`. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `n` is the number of points, `m` the x values and `q` the y values of a point (at most 8 each). `x` and `y` are lists of `n*m` and `n*q` numbers, row by row. `sigmaX` and `sigmaY` are the standard deviations, with the same sizes (0 is allowed). `options` has all seven fields. `beta` is the start list (1 to 32 numbers; `n*q` at least `p`).
- **Result:** An object: `beta` (the best parameters), `delta` (the corrections of x, `n*m` numbers), `cov` (the first-order covariance of `beta`, `p*p` numbers), `s` (the sum of squares), `dof` (degrees of freedom), `scale` (`s/dof`; multiply `cov` by it to scale it), `iterations`, `evaluations` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value`, `not_positive_definite` (the matrix of a point is singular) and `iteration_limit` (`values` holds the best result). An error thrown in `model` or `deriv` passes to your code unchanged; it never crosses into the module.
- **Example:**

```js
const options = { xtol_abs: 1e-12, xtol_rel: 1e-12, ftol_abs: 0, ftol_rel: 1e-14, gtol: 0, max_iter: 1000, max_evals: 10000 };
const model = (x, b, out) => { out[0] = b[0] + b[1] * x[0]; };
const deriv = (x, b, g, xd) => { g[0] = 1; g[1] = x[0]; xd[0] = b[1]; };
const x = [0, 1, 2, 3, 4], y = [1, 3, 5, 7, 9], sx = [0.1, 0.1, 0.1, 0.1, 0.1], sy = [0.2, 0.2, 0.2, 0.2, 0.2];
const cov = [];
for (let i = 0; i < 5; i += 1) cov.push(0.01, 0, 0, 0.04);
const r = m.f64.odrFitCov(model, deriv, 5, 1, 1, x, y, cov, options, [0, 1]);
console.log(r.beta.map((v) => v.toFixed(4)).join(' '));
```

```text
1.0000 2.0000
```

### `odrFitFd`

**In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.

- **Call:** `m.f64.odrFitFd(model, n, m, q, x, y, sigmaX, sigmaY, options, beta)`
- **Inputs:** As `odrFit`, without `deriv`. The model must be smooth. `model(x, beta, out)` writes the `q` model values at the `m` x values into `out`. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `n` is the number of points, `m` the x values and `q` the y values of a point (at most 8 each). `x` and `y` are lists of `n*m` and `n*q` numbers, row by row. `sigmaX` and `sigmaY` are the standard deviations, with the same sizes (0 is allowed). `options` has all seven fields. `beta` is the start list (1 to 32 numbers; `n*q` at least `p`).
- **Result:** An object: `beta` (the best parameters), `delta` (the corrections of x, `n*m` numbers), `cov` (the first-order covariance of `beta`, `p*p` numbers), `s` (the sum of squares), `dof` (degrees of freedom), `scale` (`s/dof`; multiply `cov` by it to scale it), `iterations`, `evaluations` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value`, `not_positive_definite` (the matrix of a point is singular) and `iteration_limit` (`values` holds the best result). An error thrown in `model` or `deriv` passes to your code unchanged; it never crosses into the module.
- **Example:**

```js
const options = { xtol_abs: 1e-12, xtol_rel: 1e-12, ftol_abs: 0, ftol_rel: 1e-14, gtol: 0, max_iter: 1000, max_evals: 10000 };
const model = (x, b, out) => { out[0] = b[0] + b[1] * x[0]; };
const deriv = (x, b, g, xd) => { g[0] = 1; g[1] = x[0]; xd[0] = b[1]; };
const x = [0, 1, 2, 3, 4], y = [1, 3, 5, 7, 9], sx = [0.1, 0.1, 0.1, 0.1, 0.1], sy = [0.2, 0.2, 0.2, 0.2, 0.2];
const r = m.f64.odrFitFd(model, 5, 1, 1, x, y, sx, sy, options, [0, 1]);
console.log(r.beta.map((v) => v.toFixed(4)).join(' '));
```

```text
1.0000 2.0000
```

### `odrFitImplicit`

**In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.

- **Call:** `m.f64.odrFitImplicit(model, deriv, n, m, q, x, y, sigmaX, sigmaY, options, beta)`
- **Inputs:** As `odrFit`, but `model` writes one value that is 0 on the curve, `q` is 1, and `y` and `sigmaY` are ignored (pass empty lists). Give `sigmaX` for every x value. `model(x, beta, out)` writes the `q` model values at the `m` x values into `out`. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `n` is the number of points, `m` the x values and `q` the y values of a point (at most 8 each). `x` and `y` are lists of `n*m` and `n*q` numbers, row by row. `sigmaX` and `sigmaY` are the standard deviations, with the same sizes (0 is allowed). `options` has all seven fields. `beta` is the start list (1 to 32 numbers; `n*q` at least `p`).
- **Result:** An object: `beta` (the best parameters), `delta` (the corrections of x, `n*m` numbers), `cov` (the first-order covariance of `beta`, `p*p` numbers), `s` (the sum of squares), `dof` (degrees of freedom), `scale` (`s/dof`; multiply `cov` by it to scale it), `iterations`, `evaluations` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value`, `not_positive_definite` (the matrix of a point is singular) and `iteration_limit` (`values` holds the best result). An error thrown in `model` or `deriv` passes to your code unchanged; it never crosses into the module.
- **Example:**

```js
const options = { xtol_abs: 1e-12, xtol_rel: 1e-12, ftol_abs: 0, ftol_rel: 1e-14, gtol: 0, max_iter: 1000, max_evals: 10000 };
const model = (x, b, out) => { out[0] = x[0] * x[0] + x[1] * x[1] - b[0] * b[0]; };
const deriv = (x, b, g, xd) => { g[0] = -2 * b[0]; xd[0] = 2 * x[0]; xd[1] = 2 * x[1]; };
const points = [1, 0, 0, 1.02, -0.99, 0, 0, -1.01, 0.71, 0.7];
const r = m.f64.odrFitImplicit(model, deriv, 5, 2, 1, points, [], points.map(() => 0.02), [], options, [0.8]);
console.log(r.beta[0].toFixed(3), r.dof);
```

```text
1.003 4
```

### `odrFixed`

**In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.

- **Call:** `m.f64.odrFixed(model, deriv, n, m, q, x, y, sigmaX, sigmaY, fixed, lower, upper, options, beta)`
- **Inputs:** As `odrFit`, and three lists that can be empty: `fixed` (`p` booleans; `true` keeps the start value), `lower` and `upper` (`p` numbers each, none NaN; use `-Infinity` and `Infinity` for no bound). `model(x, beta, out)` writes the `q` model values at the `m` x values into `out`. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `n` is the number of points, `m` the x values and `q` the y values of a point (at most 8 each). `x` and `y` are lists of `n*m` and `n*q` numbers, row by row. `sigmaX` and `sigmaY` are the standard deviations, with the same sizes (0 is allowed). `options` has all seven fields. `beta` is the start list (1 to 32 numbers; `n*q` at least `p`).
- **Result:** An object: `beta` (the best parameters), `delta` (the corrections of x, `n*m` numbers), `cov` (the first-order covariance of `beta`, `p*p` numbers), `s` (the sum of squares), `dof` (degrees of freedom), `scale` (`s/dof`; multiply `cov` by it to scale it), `iterations`, `evaluations` and `stop`.
- **Errors:** `invalid_input` (`input` names the argument), `non_finite_value`, `not_positive_definite` (the matrix of a point is singular) and `iteration_limit` (`values` holds the best result). An error thrown in `model` or `deriv` passes to your code unchanged; it never crosses into the module.
- **Example:**

```js
const options = { xtol_abs: 1e-12, xtol_rel: 1e-12, ftol_abs: 0, ftol_rel: 1e-14, gtol: 0, max_iter: 1000, max_evals: 10000 };
const model = (x, b, out) => { out[0] = b[0] + b[1] * x[0]; };
const deriv = (x, b, g, xd) => { g[0] = 1; g[1] = x[0]; xd[0] = b[1]; };
const x = [0, 1, 2, 3, 4], y = [1, 3, 5, 7, 9], sx = [0.1, 0.1, 0.1, 0.1, 0.1], sy = [0.2, 0.2, 0.2, 0.2, 0.2];
const r = m.f64.odrFixed(model, deriv, 5, 1, 1, x, y, sx, sy, [true, false], [], [], options, [1, 1]);
console.log(r.beta.map((v) => v.toFixed(4)).join(' '), r.dof);
```

```text
1.0000 2.0000 4
```

### `odrWorkLen`

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need. The wrapper makes the work list itself, so you rarely need this.

- **Call:** `m.f64.odrWorkLen(n, p, m, q)`
- **Inputs:** `n` points, `p` parameters, `m` x values and `q` y values of a point; whole numbers.
- **Result:** `number`: the length of the work list, a count of numbers.
- **Errors:** None.
- **Example:**

```js
console.log(m.f64.odrWorkLen(5, 2, 1, 1));
```

```text
36
```

## Errors

A failed call throws `OptimSmallError`, which extends `Error`. It has these fields:

- `status`: the full status code.
- `code`: the name of the error kind.
- `input`: the name of the failed input, or an empty string.
- `reason`: the reason text.
- `values`: the raw result list. After an iteration limit, it holds the best result.

The low byte of `status` is the kind. Compare `status & 255` with the `STATUS` constants.

| `STATUS` | Value | `code` | Cause |
|---|---|---|---|
| `OK` | 0 | `ok` | No error. |
| `INVALID_INPUT` | 1 | `invalid_input` | An argument or an option is not valid. `input` names it. |
| `NON_FINITE_VALUE` | 2 | `non_finite_value` | Your rule gave a value that is not a finite number. |
| `ITERATION_LIMIT` | 3 | `iteration_limit` | The search used all its rounds or calls. `values` holds the best result. |
| `NOT_POSITIVE_DEFINITE` | 4 | `not_positive_definite` | The matrix cannot be factored. |
| `NULL_POINTER` | 5 | `null_pointer` | A required pointer was null. |
| `PANIC` | 6 | `panic` | The module had an internal error. |
| `UNKNOWN_ERROR` | 7 | `unknown_error` | The error kind is not known. |
| `BAD_CALL` | 100 | `bad_call` | An unknown name, a bad argument or a missing option. |

If your callback throws, the wrapper throws the same value again after the call returns. A panic in the module gives a `WebAssembly.RuntimeError`. Do not use that instance again.

## Number types

- All inputs and outputs are JavaScript numbers.
- `f64` calculates in 64-bit floating point.
- `f32` calculates in 32-bit floating point. It rounds inputs and callback values to f32. It widens outputs exactly.
- A count above 2^53 is a `bigint`.
- The forms come from the list `docs/number-forms.tsv`. The generator `tools/gen_wasm_forms.py` writes them to `optim-small-forms.js`.
- `nameF32` (on `f64`) rounds each real number with `Math.fround` and calculates in single precision. Its result is a single-precision number.
- `nameRatio` (on `f64`) takes a `bigint` or `{ num, den }` with `bigint` parts for each real input, also mixed. It gives the result of the plain function, rounded to a `number`. A `bigint` outside the range of a 64-bit integer, a value above 2^53 or a denominator of 0 is an `OptimSmallError` with the status `INVALID_INPUT`.
- These functions have an `F32` form: all functions that take real numbers, except the `WorkLen` functions, which take counts only.
- These functions have a `Ratio` form: `golden`, `brentMin`, `bracketMin` and `derivativeRichardson`. The other functions have none, because their exact result is not a formula or they take lists. `jacobianFd` is not in the C library with this form (its input is a list), so it has no `Ratio` form here.

```js
m.f64.derivativeRichardsonF32((x) => x * x, 2).derivative; // 3.999997854232788
m.f64.derivativeRichardsonRatio((x) => x * x, { num: 4n, den: 2n }).derivative; // 4.000000000000015
m.f64.derivativeRichardsonRatio((x) => x * x, 2n ** 53n + 1n); // throws: INVALID_INPUT (argument 2): is above 2^53 and has no exact double
```

- A list can have at most 16777216 values.
- You define the units of parameters, objective values and residuals. Scale residuals to compatible units.
- One module instance serves one thread. Make one instance for each worker thread.

## Accuracy

The tests compare the Rust results with values that a separate program made in 70-digit arithmetic. They also compare the native results with the WebAssembly results for 29 functions, in both precisions. The bound for each function is in the function tests, and the comparison fails if an error is larger than its bound. The `f32` type has fewer digits than `f64`, so its results differ from `f64` in the last digits. This page does not state one largest error, because the error depends on the function and the problem.

## Release notes

- 0.1.1 (2026-12-10): first release of the npm package `@ricemath/optim-small`. It gives JavaScript and TypeScript programs every function of the library, in `f64` and `f32`, through WebAssembly.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-optim-small/issues).

## Technical notes

Read [docs/wasm.md](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/wasm.md) for the full wrapper guide. Equality of native and WebAssembly results is not yet proved for all fixtures. The wrapper is `optim-small.js`. It makes the work lists and copies each list into the module memory. The licence files LICENSE-MIT, LICENSE-APACHE and NOTICE are in the package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

