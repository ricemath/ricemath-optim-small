# MATLAB and Octave functions

## Status

The MATLAB/Octave binding in `matlab/` is not published: there is no File Exchange upload.
The gate builds and tests it with Octave. A MEX gateway (`matlab/src/mex_core.c`) calls the C library.

## Build with Octave

From the checkout root:

```sh
cargo build --offline --locked --release -p ricemath-optim-small-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_optimsmall_mex.mex
```

In Octave, run `addpath('matlab/src', 'matlab/generated', 'target/matlab')`.
To make a package, add `matlab/pkg` to the path, run
`build_pkg(out_dir, 'target/matlab/ricemath_optimsmall_mex.mex')`, then
`pkg install -local <out_dir>/ricemath-optimsmall-<version>.tar.gz`. `build_pkg` writes only under `out_dir`.

## Build with MATLAB

Build the same `mex_core.c` with `mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_optim_small_capi.a`.
The gate does not run this step because it has no MATLAB licence. `checkcode` is an owner step (D54).

## API

Every function is in the package `ricemath.optimsmall`. Matrices are column-major numeric arrays.
Pass `double` or `single` values (or a trailing `'single'` or `'double'`); single inputs use the `_f32` C export.
Callbacks are function handles. A result is a column vector or a struct (for example `x`, `value`, `iterations`, `evaluations`, `stop`).

| C export | MATLAB call | Arguments |
| --- | --- | --- |
| `rm_optimsmall_bracket_min` | `ricemath.optimsmall.bracket_min(f, a, b, options)` | `f, a, b, options` |
| `rm_optimsmall_brent_min` | `ricemath.optimsmall.brent_min(f, a, b, options)` | `f, a, b, options` |
| `rm_optimsmall_cholesky_factor` | `ricemath.optimsmall.cholesky_factor(a, n)` | `a, n` |
| `rm_optimsmall_cholesky_inverse` | `ricemath.optimsmall.cholesky_inverse(l, n)` | `l, n` |
| `rm_optimsmall_cholesky_logdet` | `ricemath.optimsmall.cholesky_logdet(l, n)` | `l, n` |
| `rm_optimsmall_cholesky_rank1_update` | `ricemath.optimsmall.cholesky_rank1_update(l, n, v)` | `l, n, v` |
| `rm_optimsmall_cholesky_solve` | `ricemath.optimsmall.cholesky_solve(l, n, b)` | `l, n, b` |
| `rm_optimsmall_correlation` | `ricemath.optimsmall.correlation(cov, n)` | `cov, n` |
| `rm_optimsmall_covariance` | `ricemath.optimsmall.covariance(jac, m, n, cost)` | `jac, m, n, cost` |
| `rm_optimsmall_covariance_unscaled` | `ricemath.optimsmall.covariance_unscaled(jac, m, n)` | `jac, m, n` |
| `rm_optimsmall_derivative_richardson` | `ricemath.optimsmall.derivative_richardson(f, x)` | `f, x` |
| `rm_optimsmall_error_kind` | `ricemath.optimsmall.error_kind(code)` | `code` |
| `rm_optimsmall_error_kind_name` | `ricemath.optimsmall.error_kind_name(code)` | `code` |
| `rm_optimsmall_golden` | `ricemath.optimsmall.golden(f, a, b, options)` | `f, a, b, options` |
| `rm_optimsmall_gradient_fd` | `ricemath.optimsmall.gradient_fd(f, x)` | `f, x` |
| `rm_optimsmall_gradient_richardson` | `ricemath.optimsmall.gradient_richardson(f, x)` | `f, x` |
| `rm_optimsmall_hessian_fd` | `ricemath.optimsmall.hessian_fd(f, x)` | `f, x` |
| `rm_optimsmall_jacobian_fd` | `ricemath.optimsmall.jacobian_fd(f, x, r0)` | `f, x, r0` |
| `rm_optimsmall_levenberg_marquardt` | `ricemath.optimsmall.levenberg_marquardt(residual, jacobian, x, m, options)` | `residual, jacobian, x, m, options` |
| `rm_optimsmall_levenberg_marquardt_fd` | `ricemath.optimsmall.levenberg_marquardt_fd(residual, x, m, options)` | `residual, x, m, options` |
| `rm_optimsmall_levenberg_marquardt_robust` | `ricemath.optimsmall.levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options)` | `residual, jacobian, loss, f_scale, x, m, options` |
| `rm_optimsmall_levenberg_marquardt_weighted` | `ricemath.optimsmall.levenberg_marquardt_weighted(residual, jacobian, weights, x, m, options)` | `residual, jacobian, weights, x, m, options` |
| `rm_optimsmall_lm_robust_work_len` | `ricemath.optimsmall.lm_robust_work_len(m, n)` | `m, n` |
| `rm_optimsmall_lm_work_len` | `ricemath.optimsmall.lm_work_len(m, n)` | `m, n` |
| `rm_optimsmall_nelder_mead` | `ricemath.optimsmall.nelder_mead(f, x, options)` | `f, x, options` |
| `rm_optimsmall_nelder_mead_bounded` | `ricemath.optimsmall.nelder_mead_bounded(f, x, lower, upper, options)` | `f, x, lower, upper, options` |
| `rm_optimsmall_nelder_mead_work_len` | `ricemath.optimsmall.nelder_mead_work_len(n)` | `n` |
| `rm_optimsmall_options_default` | `ricemath.optimsmall.options_default(cls)` | `cls` |
| `rm_optimsmall_powell` | `ricemath.optimsmall.powell(f, x, options)` | `f, x, options` |
| `rm_optimsmall_powell_bounded` | `ricemath.optimsmall.powell_bounded(f, x, lower, upper, options)` | `f, x, lower, upper, options` |
| `rm_optimsmall_powell_work_len` | `ricemath.optimsmall.powell_work_len(n)` | `n` |
| `rm_optimsmall_standard_errors` | `ricemath.optimsmall.standard_errors(cov, n)` | `cov, n` |
| `rm_optimsmall_version` | `ricemath.optimsmall.version()` | none |

Two output forms: `r = f(...)` raises an error with an identifier `ricemath:optimsmall:<kind name>`
(or `ricemath:optimsmall:invalid_input` for a bad argument). `[r, err] = f(...)` never raises for a C status:
`r` is empty and `err` is a struct with `kind_name` and the detail fields; `err` is `[]` on success.

## Bits

Each call returns the bits of the Rust core. `test_replay.m` replays every fixture row and compares the bits,
codes and detail fields.

## Lint and tests

The gate runs `mh_style`, `mh_lint` and `mh_metric --ci` on `matlab/`, the C lint of the gateway
(gcc, clang-tidy, cppcheck), `gen_mex.py --check` for the generated files, and every `matlab/tests/test_*.m`
through `run_tests.m` (the `%!test` blocks, the replay and the package test).
A lint exception needs a reason: `mh:ignore_style -- <reason>`.

## Example

```matlab
% EXAMPLE  Typical calls of the ricemath.optimsmall functions, with fixed output text.
%
%   Copyright (c) 2026 Kevin J. Rice
o = ricemath.optimsmall.options_default();
g = ricemath.optimsmall.golden(@(x) (x - 1)^2, -3, 4, o);
fprintf('golden x = %.12g\n', g.x);
l = ricemath.optimsmall.cholesky_factor([4; 2; 2; 3], 2);
fprintf('cholesky_factor = %.12g %.12g %.12g %.12g\n', l);
s = ricemath.optimsmall.cholesky_solve(l, 2, [2; 5]);
fprintf('cholesky_solve = %.12g %.12g\n', s);
d = ricemath.optimsmall.gradient_fd(@(x) sum(x .* x), [1; 2]);
fprintf('gradient_fd = %.12g %.12g\n', d);
[r, err] = ricemath.optimsmall.cholesky_factor(-1, 1);
fprintf('error: empty = %d, kind = %s\n', isempty(r), err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->
```text
golden x = 0.999999998574
cholesky_factor = 2 2 1 1.41421356237
cholesky_solve = -0.5 2
gradient_fd = 1.99999999998 3.99999999996
error: empty = 1, kind = not_positive_definite
```
