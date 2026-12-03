# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: crate and numbered calls | Implemented; native parity tests cover 29 functions in both precisions. |
| 2: JavaScript wrapper | Pending. |
| 3: types and fixture replay gate | Pending. |
| 4: wrapper guide and example | Pending. |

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
| `function_count` | `() -> u32`: 29. |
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
