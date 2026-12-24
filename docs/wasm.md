# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: crate and numbered calls | done; native parity tests cover 29 functions in both precisions. |
| 2: JavaScript wrapper | done |
| 3: types and fixture replay gate | done |
| 4: wrapper guide and example | done |

## Install from npm

Install the package with this command:

```sh
npm install @ricemath/optim-small
```

Use Node 22 or later. The package is an ES module only.
Import `load` from `@ricemath/optim-small`.
Read the [npm page](https://www.npmjs.com/package/@ricemath/optim-small) for examples.

## Build

The owner installs the target once: `rustup target add wasm32-unknown-unknown`.
Then run `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-optim-small-wasm`.
The module is `target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`.

## Use from Node

Read the `.wasm` file, pass the bytes to `load` from `wasm/js/optim-small.js` and call the members of `f64` or `f32`.
The code under JavaScript wrapper below and `wasm/js/example.mjs` show the calls.
Run the example with `node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`.

## Rules

- One module instance serves one thread. Make one instance for each worker thread.
- The module imports only `env.rm_optimsmall_host_call`; `load` supplies it.
- `f32` calls round inputs and callback values to f32; the outputs are widened exactly.
- A list may have at most 16777216 values; a longer list is a bad call (status 100).
- A panic in the module is a `WebAssembly.RuntimeError`; the instance is not used after it.
- The package `@ricemath/optim-small` is public on npm.

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-optim-small-wasm`.
The intended import list is exactly `env.rm_optimsmall_host_call(slot: u32, x: f64) -> f64`.
The target was unavailable on the implementation host; module size and actual imports remain to be measured.
No wasm-bindgen, external allocator crate, or build script is used.

Every export below has the prefix `rm_optimsmall_wasm_`. Addresses are unsigned wasm32 byte offsets.

| Export | Signature and purpose |
|---|---|
| `args` | `(count: u32) -> u32`: resize the f64 argument list, clear results, return its address. Above 16777216 elements returns zero and marks the next call bad. |
| `call`, `call_f32` | `(function: u32) -> i32`: execute with f64 or f32 arithmetic. |
| `result_ptr`, `result_len` | `() -> u32`: f64 result address and element count. |
| `error_ptr` | `() -> u32`: address of the 208-byte C error detail record. |
| `function_count` | `() -> u32`: 40. |
| `function_name` | `(function: u32) -> u32`: static NUL-terminated name, zero for an unknown number. |
| `status_name` | `(status: i32) -> u32`: static C error-kind name, or `bad_call` for 100. |
| `version` | `() -> u32`: static NUL-terminated core version. |

Call order: reserve args, refresh memory views, write arguments, call, refresh views again, read results and detail.
Allocation and callbacks can grow memory; refresh JavaScript views after either. Buffer addresses remain valid until the next reserve/call on this thread.
State is one thread-local RefCell. Nested calls are rejected with 100; hosts must not overwrite active buffers or retain callback frames.
Status is 0 on success, 100 for unknown functions, wrong counts, invalid integer slots, or oversized lists, otherwise the C code (`kind + 256 * (C argument position + 1)` for input errors).
The detail layout and presence bits are exactly [the C layout](c-api.md#status-and-error-details); success clears all fields. Bad calls set code 100 and a reason.
Iteration limit (3) returns the best scalar/bracket/minimum with the C sentinel fields. Other errors leave an empty result list.

All lists use f64 slots. f32 calls round float inputs and callback values to f32, then widen outputs exactly; integer slots do not round.
`O` expands to `xtol_abs, xtol_rel, ftol_abs, ftol_rel, gtol, max_iter, max_evals` (all seven required).
`S` is the scalar record `x, value, lo, hi, iterations, evaluations, stop`; `B` is `a, b, c, fa, fb, fc, evaluations`.
`M` is `value, iterations, evaluations, jacobians, stop` followed by best `x`. Stop codes are the C codes 0 through 4.
A final slice consumes the remaining arguments; `[v]` below means a length prefix followed by that many values.
Output and work slices are allocated internally. Matrices are row-major. Counts through 53 bits are numeric; larger integers use `f64::from_bits`, to be decoded as BigInt by the future wrapper.

Scalar callbacks receive the scalar directly. Other callbacks receive a frame address transported as the **bit pattern** of the f64 `x` import argument.
Reinterpret that f64 as an unsigned 64-bit integer, then use its low 32 bits as the address. The frame is `n, k, x[0..n], out[0..k]`, all f64.
The host returns the objective for objective callbacks (`k=0`); residual/Jacobian callbacks fill all k output slots and their return is ignored.
Slots identify callback kinds; residuals have k=m, Jacobians k=m*n. Frames exist only during the synchronous import; callbacks must not throw across it.

The current C library has 15 scoped functions, although the task names 29. Numbers 0–14 preserve its export order; 15–28 append the remaining core functions in task order.

| # | Function | Argument slots | Result slots |
|---|---|---|---|
| 0 | golden | slot, a, b, O | S |
| 1 | brent_min | slot, a, b, O | S |
| 2 | bracket_min | slot, a, b, O | B |
| 3 | cholesky_factor | n, a… | factor… |
| 4 | cholesky_solve | n, [l], b… | b… |
| 5 | covariance | m, n, cost, jac… | cov… |
| 6 | gradient_fd | slot, x… | evaluations, g… |
| 7 | jacobian_fd | slot, [x], r0… | evaluations, jac… |
| 8 | nelder_mead | slot, O, x… | M |
| 9 | powell | slot, O, x… | M |
| 10 | levenberg_marquardt | residual_slot, jacobian_slot, m, O, x… | M |
| 11 | levenberg_marquardt_fd | residual_slot, m, O, x… | M |
| 12 | nelder_mead_work_len | n | length |
| 13 | powell_work_len | n | length |
| 14 | lm_work_len | m, n | length |
| 15 | gradient_richardson | slot, x… | evaluations, g… |
| 16 | derivative_richardson | slot, x | derivative, evaluations |
| 17 | hessian_fd | slot, x… | evaluations, hess… |
| 18 | cholesky_logdet | n, l… | logdet |
| 19 | cholesky_inverse | n, l… | inverse… |
| 20 | cholesky_rank1_update | n, [l], v… | factor…, modified v… |
| 21 | covariance_unscaled | m, n, jac… | cov… |
| 22 | standard_errors | n, cov… | se… |
| 23 | correlation | n, cov… | corr… |
| 24 | levenberg_marquardt_weighted | residual_slot, jacobian_slot, m, [weights], O, x… | M |
| 25 | lm_robust_work_len | m, n | length |
| 26 | levenberg_marquardt_robust | residual_slot, jacobian_slot, m, loss, f_scale, O, x… | M |
| 27 | nelder_mead_bounded | slot, O, [x], [lower], upper… | M |
| 28 | powell_bounded | slot, O, [x], [lower], upper… | M |

Loss numbers are Linear=0, SoftL1=1, Huber=2, Cauchy=3, Arctan=4. Unknown losses are bad calls.

## JavaScript wrapper

Files: `wasm/js/optim-small.js` (ES module, JSDoc types, no import, no network), `optim-small.d.ts` (hand-written declarations) and `package.json` (`@ricemath/optim-small`, public).
The wrapper computes nothing: it writes the argument list, calls the module and decodes the result list.

| Export | Purpose |
|---|---|
| `STATUS` | Frozen codes: the C kinds (`OK` 0 to `UNKNOWN_ERROR` 7) and `BAD_CALL: 100`. |
| `OptimSmallError` | `extends Error`; `status` (full code), `code` (kind name), `input` (detail field), `reason`, `values` (raw result list, the best point after an iteration limit). |
| `load(source)` | Async. `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. Returns `version`, `exports`, `functionNames`, `f64`, `f32`. |

A function number is found by its name in `functionNames`; the wrapper has no table of numbers.
`f64` and `f32` each have `call(name, args, callbacks?)` and one member per function. `call` takes the flat list of this document and returns the raw result list;
it re-reads the memory views after each export call, because the memory can grow. An unknown name, a bad argument or a missing option throws status 100 and makes no call.
A non-zero status from the module throws `OptimSmallError`. A callback that throws is rethrown after the call returns.

The members come from one table in the module (member, function name, argument names and kinds):

The function name is the member in snake_case (`lmWorkLen` is `lm_work_len`, `brentMin` is `brent_min`).

| Members | Arguments |
|---|---|
| `golden`, `brentMin`, `bracketMin` | `f, a, b, options` |
| `choleskyFactor` | `n, a` |
| `choleskySolve` | `n, l, b` |
| `covariance` | `m, n, cost, jac` |
| `gradientFd`, `gradientRichardson`, `hessianFd`, `derivativeRichardson` | `f, x` |
| `jacobianFd` | `f, x, r0` |
| `nelderMead`, `powell` | `f, options, x` |
| `levenbergMarquardt` | `residual, jacobian, m, options, x` |
| `levenbergMarquardtFd` | `residual, m, options, x` |
| `nelderMeadWorkLen`, `powellWorkLen` | `n` |
| `lmWorkLen`, `lmRobustWorkLen` | `m, n` |
| `choleskyLogdet`, `choleskyInverse` | `n, l` |
| `choleskyRank1Update` | `n, l, v` |
| `covarianceUnscaled` | `m, n, jac` |
| `standardErrors`, `correlation` | `n, cov` |
| `levenbergMarquardtWeighted` | `residual, jacobian, m, weights, options, x` |
| `levenbergMarquardtRobust` | `residual, jacobian, m, loss, fScale, options, x` |
| `nelderMeadBounded`, `powellBounded` | `f, options, x, lower, upper` |
| `curveValue`, `curveInverse` | `curve, p, x` or `curve, p, y` |
| `curveGradient` | `curve, p, x` |
| `curveStart` | `curve, x, y` |
| `curveWorkLen` | `curve, m` |
| `curveFit` | `curve, x, y, weights, options, p` |
| `curveCovariance` | `curve, x, weights, cost, p` |
| `curveValueU` | `curve, p, cov, x` |
| `curveInverseU` | `curve, p, cov, y, sigmaY` |
| `curveHalfResponse` | `curve, p` |
| `curveHalfResponseU` | `curve, p, cov` |

`curve` is `'logistic4'`, `'logistic5'`, `'michaelisMenten'` or the number 0, 1 or 2 (kind `C`). The parameters are `p = [a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`. The 11 `curve...` members are the calibration curve functions of the Rust module `calibration`: functions 29 to 39 of the module. A result with a standard uncertainty is `{value, sd}`; `curveGradient` gives `{value, gradient}`; `curveFit` gives a `Minimum` whose `x` holds the fitted parameters. These functions take no callback, so no callback error can cross the call. The test `wasm/tests/calibration.mjs` replays the reference rows of `tests/data/calibration_curves.tsv` with the bounds of the Rust tests. The npm page `wasm/js/README.md` has a section and a checked example for each of them.

Results: `Scalar`, `Bracket` and `Minimum` objects, `{evaluations, gradient}`, `{evaluations, jacobian}`, `{evaluations, hessian}`, `{derivative, evaluations}`, `{factor, v}`; lists and numbers otherwise.

`options` is an object with the seven fields of `O`, all required. `loss` is a name (`linear`, `softL1`, `huber`, `cauchy`, `arctan`) or a number.
`f` of the scalar functions takes a number; other objective callbacks take an array. `residual` and `jacobian` are called as `fn(x, out)` and fill the `out` array.
Result objects are frozen and use the field names of the Rust structs; counts above 2^53 are `bigint`.

```js
import { readFile } from 'node:fs/promises';
import { load, OptimSmallError } from './wasm/js/optim-small.js';

const m = await load(await readFile('ricemath_optim_small_wasm.wasm'));
const options = { xtol_abs: 1e-3, xtol_rel: 1e-3, ftol_abs: 1e-4, ftol_rel: 1e-4, gtol: 0, max_iter: 10000, max_evals: 100000 };
console.log(m.f64.golden((x) => x * x, -1, 2, options).x);
try { m.f64.call('unknown', []); } catch (e) { if (e instanceof OptimSmallError) console.log(e.status, e.code); } // 100 bad_call
```

## Example

`wasm/js/example.mjs` prints one line each for `golden`, `brentMin`, `nelderMead`, `choleskyFactor` and `gradientFd`, and one line for an error.
The gate runs it and compares its output with the text block that follows the marker line.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
golden 0.9999999853489232 2 0
brentMin 0.9999999937803851 2 28
nelderMead [ 0.9999999998844291, 0.999999999820673 ] 2.8183371738512944e-19 0
choleskyFactor [ 2, 2, 1, 1.4142135623730951 ]
gradientFd [ 1.4667356107431148e-8, -1.110223928097441e-14 ]
error 4 not_positive_definite  
```

## Tests and proof of equal bits

Run `cargo test --offline --locked -j 2 -p ricemath-optim-small-wasm --example fixture_results` for the residual-dimension regression.
The native example currently emits 888 supported base and matrix rows, ending with `END 888`; it omits rows requiring caller buffer lengths.
Continuation under the 400-line limit: extend the wire with optional buffer lengths and test both forms; cover remaining fixture families and exact error fields; add Node type checks, bit replay, gate integration and both mutation checks. Native/WebAssembly fixture equality is not yet proved.
