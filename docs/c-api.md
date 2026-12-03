# C library

`capi/` is a thin C layer over the Rust crate, with no formula of its own.
Results preserve the bits of the corresponding Rust result. The library has no
shared mutable state and is not published. It provides static and shared libraries.

## Build and link

From the checkout root, build the host libraries:

```sh
cargo build --release -p ricemath-optim-small-capi
```

The gate builds the `no_std` static library for an installed microcontroller target:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-optim-small-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

Link a C99 program on Linux against the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link against the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_optim_small_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

Include `ricemath_optimsmall.h`. The header is generated from `capi/src/lib.rs`;
the gate checks that it is current. To regenerate it:

```sh
python3 -I tools/gen_capi.py
```

## Names, callbacks and storage

`rm_optimsmall_<function>` uses `double`; the `_f32` suffix uses `float`.
The three work-length helpers are shared by both precisions. Arguments follow
the Rust function order, with `ctx` following the callback(s), each slice expanded
to its pointer and `_len`, then any `out` (or `out_evaluations`) and `detail`.
The header gives the complete declarations and the required integer types.

| Callback | Contract |
|---|---|
| `rm_optimsmall_fn1` | Returns the objective at scalar `x`. |
| `rm_optimsmall_fn_n` | Returns the objective at `x`, a read-only array of `n` parameters. |
| `rm_optimsmall_fn_vec` | Fills every element of `out[0..out_len]` with residuals or a row-major Jacobian. |

Each callback has an `_f32` version. `ctx` is passed unchanged, may be NULL,
and must remain valid for the call. Callbacks run synchronously on the calling
thread. They must not unwind, throw across the boundary, or retain the supplied
slice pointers. A Jacobian callback writes `m * n` entries in residual-major order.

Lengths are `size_t` element counts, not byte counts. Required pointers, including
callbacks and slice pointers with length zero, must be non-NULL. Storage must be
aligned and valid for the stated lengths; mutable storage must be writable and
uniquely borrowed. Slices and output structs must not overlap. These validity and
overlap requirements are caller obligations, not runtime checks. `detail` must
also be disjoint from every other argument. The library allocates no work memory.

## Options and results

Initialize `rm_optimsmall_options` with `rm_optimsmall_options_default(&options, detail)`;
use the `_f32` variants for float. Defaults depend on the precision:
`xtol_abs` and `xtol_rel` are the square root of epsilon, `ftol_abs` and
`ftol_rel` are epsilon, `gtol` is zero, `max_iter` is 10000 and `max_evals` is 100000.
Tolerances must be finite and nonnegative; limits must be positive. Position and
objective absolute tolerances use the caller’s units; relative tolerances are
dimensionless. Least-squares cost is half the sum of squared residuals.

`rm_optimsmall_scalar` contains `x`, `value`, bracket endpoints `lo`, `hi`,
`iterations`, `evaluations`, and `stop`. `rm_optimsmall_bracket` contains
`a`, `b`, `c`, `fa`, `fb`, `fc`, and `evaluations`. `rm_optimsmall_minimum`
contains `value`, `iterations`, `evaluations`, `jacobians`, and `stop`; its point
is in the mutable `x` slice. Each result also has an `_f32` layout.
Counts are `uint32_t`, and `stop` is `int32_t`:

| Stop macro suffix (`RM_OPTIMSMALL_STOP_`) | Code | Meaning |
|---|---|---|
| `TOLERANCE` | 0 | Method tolerance met. |
| `GRADIENT` | 1 | Gradient tolerance met. |
| `SMALL_STEP` | 2 | Step small enough. |
| `NO_PROGRESS` | 3 | No new point can be made. |
| `UNKNOWN` | 4 | Unrecognized or unavailable stop reason. |

Status 0 writes results and evaluation outputs. Status 3 (`IterationLimit`) also
writes the best point, value and counts: scalar `lo` and `hi` are NaN and `stop`
is 4; bracket `b`, `fb`, and `evaluations` are filled, while `a`, `c`, `fa`, and
`fc` are NaN. Slice minimizers leave the best point in `x`, write the best value,
iterations and evaluations to `out`, set `jacobians` to `UINT32_MAX`, and `stop`
to 4. Other errors leave output structs and `out_evaluations` unchanged.
Slices retain the core’s mutations on every status: finite differences restore
`x` even on errors; minimizers keep the best point according to their core rules;
a failed Cholesky factorization may have overwritten earlier columns. Work and
partially filled derivative or covariance slices are not error results.

## Functions and work lengths

All names below have the `rm_optimsmall_` prefix. In the table, a slice name
stands for its pointer immediately followed by `<name>_len`. Fallible functions
return `int32_t` status and take optional `detail` last; work-length helpers return
`size_t` directly, without `detail` or a precision suffix.

| Function | Arguments before `detail` | Result or slice written |
|---|---|---|
| `golden` | `f, ctx, a, b, options, out` | Scalar minimum on the interval. |
| `brent_min` | `f, ctx, a, b, options, out` | Scalar minimum on the interval. |
| `bracket_min` | `f, ctx, a, b, options, out` | Downhill bracket from two starts. |
| `nelder_mead` | `f, ctx, x, options, work, out` | Minimum and best `x`. |
| `nelder_mead_work_len` | `n` | `(n + 1)n + (n + 1) + 3n` elements. |
| `powell` | `f, ctx, x, options, work, out` | Minimum and best `x`. |
| `powell_work_len` | `n` | `n*n + 3n` elements. |
| `levenberg_marquardt` | `residual, jacobian, ctx, x, m, options, work, out` | Minimum cost and best `x`. |
| `levenberg_marquardt_fd` | `residual, ctx, x, m, options, work, out` | Minimum cost and best `x`, using finite differences. |
| `lm_work_len` | `m, n` | `m*n + 2m + 2n*n + 3n` elements for either LM method. |
| `covariance` | `jac, m, n, cost, cov, work` | Row-major `n*n` covariance; requires `m > n`, work `n*n + n`. |
| `covariance_unscaled` | `jac, m, n, cov, work` | Row-major `n*n` covariance with unit cost; work `n*n + n`. |
| `standard_errors` | `cov, n, se` | Square roots of the covariance diagonal, `n` entries. |
| `correlation` | `cov, n, corr` | Row-major `n*n` correlation matrix. |
| `levenberg_marquardt_weighted` | `residual, jacobian, ctx, weights, x, m, options, work, out` | Minimum weighted cost and best `x`. |
| `levenberg_marquardt_robust` | `residual, jacobian, ctx, loss, f_scale, x, m, options, work, out` | Robust minimum; `loss` 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan. |
| `lm_robust_work_len` | `m, n` | Weighted LM work length plus `2m + n` elements. |
| `nelder_mead_bounded` | `f, ctx, x, lower, upper, options, work, out` | Minimum and best `x` inside the bounds. |
| `powell_bounded` | `f, ctx, x, lower, upper, options, work, out` | Minimum and best `x` inside the bounds. |
| `gradient_fd` | `f, ctx, x, g, out_evaluations` | Central-difference gradient, `n` entries. |
| `jacobian_fd` | `f, ctx, x, r0, jac, work, out_evaluations` | Forward-difference `m*n` Jacobian; baseline `r0` has `m` entries, work `m`. |
| `cholesky_factor` | `a, n` | Lower triangle of row-major `n*n` matrix, in place. |
| `cholesky_solve` | `l, n, b` | Solves with the lower factor, replacing `b` (`n` entries). |
| `gradient_richardson` | `f, ctx, x, g, out_evaluations` | Richardson gradient, restoring `x`. |
| `derivative_richardson` | `f, ctx, x, out, out_evaluations` | Scalar Richardson derivative. |
| `hessian_fd` | `f, ctx, x, hess, out_evaluations` | Row-major Hessian, restoring `x`. |
| `cholesky_logdet` | `l, n, out` | Log determinant from a lower factor. |
| `cholesky_inverse` | `l, n, out` | Row-major inverse from a lower factor. |
| `cholesky_rank1_update` | `l, n, v` | Updates lower factor in place; `v` is scratch. |

For slice methods `n = x_len`; matrices are row-major. Length helpers do not
validate dimensions. Reserve their returned count in elements of the selected
precision, with valid small dimensions whose arithmetic fits `size_t`.
Covariance uses the final Jacobian and the fitted cost, not the residual sum of squares.

## Status and error details

Success is 0. An error associated with an argument uses
`kind + 256 * (position + 1)`, where `position` is the zero-based C argument
position, including `ctx` and length arguments. Errors without an argument use
just `kind`. An option field identifies the position of `options`, while `field`
keeps the core option name, such as `xtol_abs`. These codes are stable for the
.NET, Java, Perl and Ada bindings.

| Kind | Name from `rm_optimsmall_error_kind_name` |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `non_finite_value` |
| 3 | `iteration_limit` |
| 4 | `not_positive_definite` |
| 5 | `null_pointer` |
| 6 | `panic` |
| 7 | `unknown_error` |

`rm_optimsmall_error_kind(status)` extracts the low byte. Pass the full status
to `rm_optimsmall_error_kind_name`; unrecognized kinds return `unknown`.
`rm_optimsmall_version()` returns the Rust crate version. These three fixed
functions return static data or values, take no detail argument, and their strings
must not be freed.

The shared `rm_optimsmall_error_detail` serves both precisions. Every fallible
call writes it when non-NULL, clearing all fields to zero on success. NULL is
allowed and does not change the status. Use one caller-owned struct for each
call in progress, including concurrent or nested calls; no library error state
is stored. Its size is 208 bytes, with this layout:

| Field | C type | Offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` is the returned status. `field` and `reason` are NUL-terminated with
zero-filled tails. Numeric presence is determined by `set`, even when a present
value is zero. The `RM_OPTIMSMALL_DETAIL_` bits are `EXPECTED` (1), `FOUND` (2),
`INDEX` (4), `EXPECTED_VALUE` (8), and `FOUND_VALUE` (16), respectively.
Absent fields are zero; do not use an index sentinel to determine presence.

`InvalidInput` fills the core name in `field` and the core reason in `reason`,
with `set = 0`. `NonFiniteValue` fills evaluations in `found`; `IterationLimit`
fills iterations in `found`, both with the `FOUND` bit. `NotPositiveDefinite`
fills the failed column in `index` with the `INDEX` bit. A required NULL pointer
fills the C argument name and `the pointer is null`, with `set = 0`.
Panic fills the reason `the library had an internal error`; unknown errors
have no additional metadata. Unused strings and numeric fields remain zero.

The std build catches internal Rust panics and returns kind 6. Callback unwinding
is forbidden and cannot be made safe by this catch. The no_std firmware build
has no unwind catch and its panic handler spins. Independent calls may run on
separate threads with disjoint storage and suitable callback contexts.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
The gate builds it against both libraries and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
brent_min: 2 1 5 6 0
nelder_mead: 1.00000000000832 1.00000000001815 2.99557203642417e-22 306
levenberg_marquardt_fd: 0.900000025528889 1.89999998903121 0.35
covariance: 0.244999992951577 -0.104999994802894 -0.104999994802894 0.0699999970080039
brent_min_f32: 2 1 5 6 0
golden: 3 3 iteration_limit 1.90983005625053 3 1
```
