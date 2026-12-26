# ricemath.optimsmall, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)



## Install

This package is in this repository only. It is in no package registry and has no File Exchange upload. Build it from a checkout.

- Versions: Octave 8.0 or newer (the gate tests with Octave), or MATLAB with a C compiler for `mex`. The gate has no MATLAB licence, so MATLAB is not tested here.
- Platform: Linux. You also need Rust (`cargo`) to build the C library.

Build with Octave. From the checkout root:

```sh
cargo build --offline --locked --release -p ricemath-optim-small-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_optimsmall_mex.mex
```

Then, in Octave, set the path. This is the import line:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab')
```

To make an Octave package instead, add `matlab/pkg` to the path, run `build_pkg(out_dir, 'target/matlab/ricemath_optimsmall_mex.mex')`, then run `pkg install -local <out_dir>/ricemath-optimsmall-<version>.tar.gz`. `build_pkg` writes only under `out_dir`.

Build with MATLAB: compile the same file with `mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_optim_small_capi.a`, then use the same `addpath` line.

Call every function with the package name `ricemath.optimsmall`, for example `ricemath.optimsmall.version()`.

## Quick start

One complete program. It gets several results and shows errors. It is the file `matlab/examples/example.m`. The printed output follows it.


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
p = [2; 1.5; log(10); 0.1];
v = ricemath.optimsmall.curve_value(0, p, 10);
fprintf('curve_value = %.12g\n', v);
x = ricemath.optimsmall.curve_inverse(0, p, 1.05);
fprintf('curve_inverse = %.12g\n', x);
h = ricemath.optimsmall.curve_half_response(0, p);
fprintf('curve_half_response = %.12g\n', h);
[r, err] = ricemath.optimsmall.curve_value(9, p, 10);
fprintf('curve error: empty = %d, kind = %s\n', isempty(r), err.kind_name);
n = ricemath.optimsmall.nnls([1; 0; 1; 1; 1; 2], 3, 2, [4; 2; 1]);
fprintf('nnls x = %.12g %.12g\n', n.x);
fprintf('nnls free_count = %d\n', n.free_count);
[r, err] = ricemath.optimsmall.nnls([1; 0; 1; 1; 1; 2], 3, 2, [4; 2]);
fprintf('nnls error: empty = %d, kind = %s\n', isempty(r), err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->
```text
golden x = 0.999999998574
cholesky_factor = 2 2 1 1.41421356237
cholesky_solve = -0.5 2
gradient_fd = 1.99999999998 3.99999999996
error: empty = 1, kind = not_positive_definite
curve_value = 1.05
curve_inverse = 10
curve_half_response = 10
curve error: empty = 1, kind = invalid_input
nnls x = 2.33333333333 0
nnls free_count = 1
nnls error: empty = 1, kind = invalid_input
```

To catch an error, use the one-output form. It raises an error with an identifier:

```matlab
try
    ricemath.optimsmall.cholesky_factor(-1, 1);
catch e
    disp(e.identifier)
end
```

This prints `ricemath:optimsmall:not_positive_definite`.

## Functions

Each function is in the package `ricemath.optimsmall`. Click a name to go to its section.

**Matrices.** Pass a matrix as a column vector in row order, for example `reshape(A.', [], 1)`. The library reads the first `n` values as row 1. A table result has the same row order.

**Callbacks.** A callback is a function handle. If it raises an error or returns a value of the wrong size, the call ends with `ricemath:optimsmall:callback` after the native call returns.

**Two outputs.** `[r, err] = f(...)` never raises for a C status. Then `r` is empty and `err` describes the error.

| Function | What it does |
|---|---|
| [`bracket_min`](#bracket_min) | Finds an interval that surely holds a valley, when you only know two start points. |
| [`golden`](#golden) | Finds the lowest point of a curve with one valley, between two known limits. |
| [`brent_min`](#brent_min) | Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. |
| [`nelder_mead`](#nelder_mead) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`nelder_mead_bounded`](#nelder_mead_bounded) | Does the same as `nelder_mead` and keeps every point between a lower and an upper limit. |
| [`nelder_mead_work_len`](#nelder_mead_work_len) | Tells you how many spare numbers `nelder_mead` needs. |
| [`powell`](#powell) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`powell_bounded`](#powell_bounded) | Does the same as `powell` and keeps every point between a lower and an upper limit. |
| [`powell_work_len`](#powell_work_len) | Tells you how many spare numbers `powell` needs. |
| [`bfgs`](#bfgs) | Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. |
| [`bfgs_work_len`](#bfgs_work_len) | Tells you how many spare numbers `bfgs` needs. |
| [`bfgs_fd`](#bfgs_fd) | Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. |
| [`bfgs_fd_work_len`](#bfgs_fd_work_len) | Tells you how many spare numbers `bfgs_fd` needs. |
| [`lbfgs`](#lbfgs) | Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. |
| [`lbfgs_work_len`](#lbfgs_work_len) | Tells you how many spare numbers `lbfgs` needs. |
| [`levenberg_marquardt`](#levenberg_marquardt) | Fits a model to your measurements, when you can give the slopes of the model. |
| [`levenberg_marquardt_fd`](#levenberg_marquardt_fd) | Fits a model to your measurements, when you cannot give the slopes of the model. |
| [`levenberg_marquardt_weighted`](#levenberg_marquardt_weighted) | Fits a model to your measurements and gives each residual a weight. |
| [`levenberg_marquardt_robust`](#levenberg_marquardt_robust) | Fits a model to your measurements and limits the effect of wild measurements (outliers). |
| [`lm_work_len`](#lm_work_len) | Tells you how many spare numbers the two fitting functions need. |
| [`lm_robust_work_len`](#lm_robust_work_len) | Tells you how many spare numbers `levenberg_marquardt_robust` needs. |
| [`covariance`](#covariance) | Tells you how uncertain your fitted values are. |
| [`covariance_unscaled`](#covariance_unscaled) | Gives the table of uncertainty of the model values without the scale of the residual variance. |
| [`standard_errors`](#standard_errors) | Gives the error bar of each model value from a covariance table. |
| [`correlation`](#correlation) | Turns a covariance table into a table of correlations. |
| [`gradient_fd`](#gradient_fd) | Finds the slopes of a rule with several inputs, at one point. |
| [`gradient_richardson`](#gradient_richardson) | Finds slopes like `gradient_fd` with more exact results, using Richardson extrapolation. |
| [`derivative_richardson`](#derivative_richardson) | Finds the slope of a rule with one input, at one point, with Richardson extrapolation. |
| [`hessian_fd`](#hessian_fd) | Finds the table of second slopes of a rule with several inputs, at one point. |
| [`jacobian_fd`](#jacobian_fd) | Finds the table of slopes of a rule that gives several results, at one point. |
| [`cholesky_factor`](#cholesky_factor) | Splits a symmetric matrix into a triangle that you can reuse. |
| [`cholesky_solve`](#cholesky_solve) | Solves a set of equations that has a symmetric matrix, after you have split the matrix. |
| [`cholesky_inverse`](#cholesky_inverse) | Gives the inverse of a matrix from its factor. |
| [`cholesky_logdet`](#cholesky_logdet) | Gives the logarithm of the determinant of a matrix from its factor. |
| [`cholesky_rank1_update`](#cholesky_rank1_update) | Changes a factor when you add a rank-one term to its matrix. |
| [`nnls`](#nnls) | Fits non-negative amounts to your measurements: every unknown is zero or above. |
| [`nnls_weighted`](#nnls_weighted) | Does the same as `nnls` and gives each measurement a weight from its error `sigma`. |
| [`bounded_least_squares`](#bounded_least_squares) | Fits unknowns that must stay between a lower and an upper limit. |
| [`nnls_covariance`](#nnls_covariance) | Tells you how uncertain the amounts left above zero by `nnls` are. |
| [`nnls_with_sum_constraint`](#nnls_with_sum_constraint) | Finds non-negative shares that add up to `total`. |
| [`nnls_work_len`](#nnls_work_len) | Tells you how many spare numbers `nnls` needs. |
| [`odr_fit_model`](#odr_fit_model) | Fits a fixed model to points that have an error in x and in y. |
| [`odr_work_len`](#odr_work_len) | Tells you how many spare numbers the ODR fits need. |
| [`options_default`](#options_default) | Gives the default search settings. |
| [`error_kind`](#error_kind) | Gives the kind number of an error code. |
| [`error_kind_name`](#error_kind_name) | Gives the name of the error kind of an error code. |
| [`version`](#version) | Tells you the version of the library. |

### `bracket_min`

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

- **Call:** `r = ricemath.optimsmall.bracket_min(f, a, b, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes one real number, returns one real number. | Finite scalar. |
| a, b | real scalars | unit of the input | The two limits (or start points). | Finite and different. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `a`, `b`, `c`, `fa`, `fb`, `fc` and `evaluations`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.bracket_min(f, a, b, options)` with the arguments above. See Quick start for a full program.
- **Method:** Walks downhill with golden-ratio steps.

### `golden`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

- **Call:** `r = ricemath.optimsmall.golden(f, a, b, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes one real number, returns one real number. | Finite scalar. |
| a, b | real scalars | unit of the input | The two limits (or start points). | Finite and different. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x`, `value`, `lo`, `hi`, `iterations`, `evaluations` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
g = ricemath.optimsmall.golden(@(x) (x - 1)^2, -3, 4, ricemath.optimsmall.options_default());
```

```text
golden x = 0.999999998574
```
- **Method:** Golden-section search.

### `brent_min`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

- **Call:** `r = ricemath.optimsmall.brent_min(f, a, b, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes one real number, returns one real number. | Finite scalar. |
| a, b | real scalars | unit of the input | The two limits (or start points). | Finite and different. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x`, `value`, `lo`, `hi`, `iterations`, `evaluations` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.brent_min(f, a, b, options)` with the arguments above. See Quick start for a full program.
- **Method:** Brent's method: parabola steps, with golden-ratio steps as fallback.

### `nelder_mead`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

- **Call:** `r = ricemath.optimsmall.nelder_mead(f, x, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector, returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.nelder_mead(f, x, options)` with the arguments above. See Quick start for a full program.
- **Method:** Nelder-Mead simplex search.

### `nelder_mead_bounded`

**In plain words:** Does the same as `nelder_mead` and keeps every point between a lower and an upper limit. Use it when each input has a range.

- **Call:** `r = ricemath.optimsmall.nelder_mead_bounded(f, x, lower, upper, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector, returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| lower, upper | real column vectors | unit of the input | The limits of each input. | Same length as `x`; `lower` not above `upper`. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.nelder_mead_bounded(f, x, lower, upper, options)` with the arguments above. See Quick start for a full program.
- **Method:** Nelder-Mead search with the points held between the limits.

### `nelder_mead_work_len`

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

- **Call:** `k = ricemath.optimsmall.nelder_mead_work_len(n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A real scalar: the work length of `nelder_mead`. MATLAB makes the work space for you. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `k = ricemath.optimsmall.nelder_mead_work_len(n)` with the arguments above. See Quick start for a full program.
- **Method:** Adds the sizes of the simplex, its values, the centre and two trial points.

### `powell`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

- **Call:** `r = ricemath.optimsmall.powell(f, x, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector, returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.powell(f, x, options)` with the arguments above. See Quick start for a full program.
- **Method:** Powell's direction-set search.

### `powell_bounded`

**In plain words:** Does the same as `powell` and keeps every point between a lower and an upper limit. Use it when each input has a range.

- **Call:** `r = ricemath.optimsmall.powell_bounded(f, x, lower, upper, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector, returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| lower, upper | real column vectors | unit of the input | The limits of each input. | Same length as `x`; `lower` not above `upper`. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.powell_bounded(f, x, lower, upper, options)` with the arguments above. See Quick start for a full program.
- **Method:** Powell's search with the points held between the limits.

### `powell_work_len`

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

- **Call:** `k = ricemath.optimsmall.powell_work_len(n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A real scalar: the work length of `powell`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `k = ricemath.optimsmall.powell_work_len(n)` with the arguments above. See Quick start for a full program.
- **Method:** Adds the sizes of the direction table, the start point, the new direction and a trial point.

### `bfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

- **Call:** `r = ricemath.optimsmall.bfgs(f, x, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector `x` and returns the value and the slope column `g`: `[v, g] = f(x)`. | Finite value and `g` of the size of `x`. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| options | struct | none | Search settings. Set `gtol`: the default 0 is not useful. | Tolerances finite, at least 0. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: `x` is empty or not finite, an option is not valid, or `history` is 0. Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: the value or a slope at the start is not finite. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`, or the line search failed. Raise the limit or move the start. The best result is in `err.best` (two-output form).
  - An error in your rule is raised again after the native call returns.
- **Example:** `r = ricemath.optimsmall.bfgs(f, x, options)` with the arguments above. See Quick start for a full program.
- **Method:** Quasi-Newton search with a line search that keeps the strong Wolfe conditions.

### `bfgs_work_len`

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

- **Call:** `k = ricemath.optimsmall.bfgs_work_len(n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A real scalar: the work length of `bfgs`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid. Correct the argument.
- **Example:** `k = ricemath.optimsmall.bfgs_work_len(n)` with the arguments above. See Quick start for a full program.
- **Method:** Quasi-Newton search with a line search that keeps the strong Wolfe conditions.

### `bfgs_fd`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

- **Call:** `r = ricemath.optimsmall.bfgs_fd(f, x, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector and returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| options | struct | none | Search settings. Set `gtol` to about 1e-6, not lower. | Tolerances finite, at least 0. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: `x` is empty or not finite, an option is not valid, or `history` is 0. Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: the value or a slope at the start is not finite. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`, or the line search failed. Raise the limit or move the start. The best result is in `err.best` (two-output form).
  - An error in your rule is raised again after the native call returns.
- **Example:** `r = ricemath.optimsmall.bfgs_fd(f, x, options)` with the arguments above. See Quick start for a full program.
- **Method:** Quasi-Newton search with a line search that keeps the strong Wolfe conditions.

### `bfgs_fd_work_len`

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

- **Call:** `k = ricemath.optimsmall.bfgs_fd_work_len(n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A real scalar: the work length of `bfgs_fd`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid. Correct the argument.
- **Example:** `k = ricemath.optimsmall.bfgs_fd_work_len(n)` with the arguments above. See Quick start for a full program.
- **Method:** Quasi-Newton search with a line search that keeps the strong Wolfe conditions.

### `lbfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

- **Call:** `r = ricemath.optimsmall.lbfgs(f, x, history, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | As for `bfgs`: `[v, g] = f(x)`. | Finite value and `g` of the size of `x`. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| history | real scalar | count | How many past steps to keep. | Whole number, at least 1. |
| options | struct | none | Search settings. Set `gtol`. | Tolerances finite, at least 0. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: `x` is empty or not finite, an option is not valid, or `history` is 0. Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: the value or a slope at the start is not finite. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`, or the line search failed. Raise the limit or move the start. The best result is in `err.best` (two-output form).
  - An error in your rule is raised again after the native call returns.
- **Example:** `r = ricemath.optimsmall.lbfgs(f, x, history, options)` with the arguments above. See Quick start for a full program.
- **Method:** Quasi-Newton search with a line search that keeps the strong Wolfe conditions.

### `lbfgs_work_len`

**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

- **Call:** `k = ricemath.optimsmall.lbfgs_work_len(n, history)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n, history | real scalars | count | The size and the number of past steps. | Whole numbers, at least 1. |

- **Result:** A real scalar: the work length of `lbfgs`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid. Correct the argument.
- **Example:** `k = ricemath.optimsmall.lbfgs_work_len(n, history)` with the arguments above. See Quick start for a full program.
- **Method:** Quasi-Newton search with a line search that keeps the strong Wolfe conditions.

### `levenberg_marquardt`

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

- **Call:** `r = ricemath.optimsmall.levenberg_marquardt(residual, jacobian, x, m, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| residual | function handle | residual unit | Your rule: takes a column vector, returns a column vector of `m` residuals. | Length `m`, finite. |
| jacobian | function handle | residual unit per parameter unit | Your rule: returns the `m` by `n` slopes as a vector in row order. | Length `m*n`, finite. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| m | real scalar | count | The number of residuals. | Whole number, at least the length of `x`. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). `value` is half the sum of the squared residuals. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.levenberg_marquardt(residual, jacobian, x, m, options)` with the arguments above. See Quick start for a full program.
- **Method:** Levenberg-Marquardt steps, each solved with a Cholesky factorization.

### `levenberg_marquardt_fd`

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

- **Call:** `r = ricemath.optimsmall.levenberg_marquardt_fd(residual, x, m, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| residual | function handle | residual unit | Your rule: takes a column vector, returns a column vector of `m` residuals. | Length `m`, finite. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| m | real scalar | count | The number of residuals. | Whole number, at least the length of `x`. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). `value` is half the sum of the squared residuals. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.levenberg_marquardt_fd(residual, x, m, options)` with the arguments above. See Quick start for a full program.
- **Method:** The same method, with slopes from forward finite differences.

### `levenberg_marquardt_weighted`

**In plain words:** Fits a model to your measurements and gives each residual a weight. Use it when some measurements are more certain than others.

- **Call:** `r = ricemath.optimsmall.levenberg_marquardt_weighted(residual, jacobian, weights, x, m, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| residual | function handle | residual unit | Your rule: takes a column vector, returns a column vector of `m` residuals. | Length `m`, finite. |
| jacobian | function handle | residual unit per parameter unit | Your rule: returns the `m` by `n` slopes as a vector in row order. | Length `m*n`, finite. |
| weights | real vector | none | One weight for each residual. | Length `m`, finite, above 0. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| m | real scalar | count | The number of residuals. | Whole number, at least the length of `x`. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). `value` is half the sum of the squared residuals. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.levenberg_marquardt_weighted(residual, jacobian, weights, x, m, options)` with the arguments above. See Quick start for a full program.
- **Method:** Levenberg-Marquardt on residuals scaled by the square roots of the weights.

### `levenberg_marquardt_robust`

**In plain words:** Fits a model to your measurements and limits the effect of wild measurements (outliers). Use it when some data may be wrong.

- **Call:** `r = ricemath.optimsmall.levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| residual | function handle | residual unit | Your rule: takes a column vector, returns a column vector of `m` residuals. | Length `m`, finite. |
| jacobian | function handle | residual unit per parameter unit | Your rule: returns the `m` by `n` slopes as a vector in row order. | Length `m*n`, finite. |
| loss | real scalar | none | The code of the loss function. | A code that the C library accepts. |
| f_scale | real scalar | residual unit | The size of a residual that counts as large. | Finite, above 0. |
| x | real column vector | unit of the input | The start point. | At least 1 element, all finite. |
| m | real scalar | count | The number of residuals. | Whole number, at least the length of `x`. |
| options | struct | none | Search settings. Get defaults from `options_default`. | Tolerances finite, at least 0. `max_iter`, `max_evals` at least 1. |

- **Result:** A struct with the fields `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop` (a code for the stop reason). `value` is half the sum of the squared residuals. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
  - `ricemath:optimsmall:iteration_limit`: the search used all `max_iter` or `max_evals`. Raise the limit or move the start. The best result is in `err.best` (two-output form).
- **Example:** `r = ricemath.optimsmall.levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options)` with the arguments above. See Quick start for a full program.
- **Method:** Levenberg-Marquardt on loss-reduced residuals.

### `lm_work_len`

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

- **Call:** `k = ricemath.optimsmall.lm_work_len(m, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | real scalar | count | The number of residuals. | Whole number, at least the length of `x`. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A real scalar: the work length of the fitting functions. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `k = ricemath.optimsmall.lm_work_len(m, n)` with the arguments above. See Quick start for a full program.
- **Method:** Adds the sizes of the slope table, the residuals and the step tables.

### `lm_robust_work_len`

**In plain words:** Tells you how many spare numbers `levenberg_marquardt_robust` needs.

- **Call:** `k = ricemath.optimsmall.lm_robust_work_len(m, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m | real scalar | count | The number of residuals. | Whole number, at least the length of `x`. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A real scalar: the work length of the robust fit. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `k = ricemath.optimsmall.lm_robust_work_len(m, n)` with the arguments above. See Quick start for a full program.
- **Method:** Adds the sizes of the tables of the robust fit.

### `covariance`

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

- **Call:** `c = ricemath.optimsmall.covariance(jac, m, n, cost)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| jac | real vector | residual unit per parameter unit | The slope table, `m` rows and `n` columns, in row order. | At least `m*n` elements. |
| m | real scalar | count | The number of residuals. | Whole number, more than `n`. |
| n | real scalar | count | The size. | Whole number, at least 1. |
| cost | real scalar | residual unit squared | Half the sum of the squared residuals. | Finite, at least 0. |

- **Result:** A column vector of `n*n` numbers in row order. The square roots of its diagonal are the error bars. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:not_positive_definite`: the matrix is not positive definite. Make it symmetric with pivots above zero.
- **Example:** `c = ricemath.optimsmall.covariance(jac, m, n, cost)` with the arguments above. See Quick start for a full program.
- **Method:** Inverts the product of the slope table with itself by Cholesky factorization and scales it by the residual variance.

### `covariance_unscaled`

**In plain words:** Gives the table of uncertainty of the model values without the scale of the residual variance. Use it when you know the standard deviation of each measurement.

- **Call:** `c = ricemath.optimsmall.covariance_unscaled(jac, m, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| jac | real vector | residual unit per parameter unit | The slope table, `m` rows and `n` columns, in row order. | At least `m*n` elements. |
| m | real scalar | count | The number of residuals. | Whole number, at least `n`. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A column vector of `n*n` numbers. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:not_positive_definite`: the matrix is not positive definite. Make it symmetric with pivots above zero.
- **Example:** `c = ricemath.optimsmall.covariance_unscaled(jac, m, n)` with the arguments above. See Quick start for a full program.
- **Method:** Inverts the product of the slope table with itself by Cholesky factorization.

### `standard_errors`

**In plain words:** Gives the error bar of each model value from a covariance table.

- **Call:** `se = ricemath.optimsmall.standard_errors(cov, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| cov | real vector | parameter unit squared | A covariance table in row order. | At least `n*n` elements. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A column vector of `n` numbers, in parameter units. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `se = ricemath.optimsmall.standard_errors(cov, n)` with the arguments above. See Quick start for a full program.
- **Method:** Takes the square roots of the diagonal.

### `correlation`

**In plain words:** Turns a covariance table into a table of correlations. Use it to see which model values depend on each other.

- **Call:** `c = ricemath.optimsmall.correlation(cov, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| cov | real vector | parameter unit squared | A covariance table in row order. | At least `n*n` elements. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A column vector of `n*n` numbers with 1 on the diagonal. No unit. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `c = ricemath.optimsmall.correlation(cov, n)` with the arguments above. See Quick start for a full program.
- **Method:** Divides each entry by the square roots of the two diagonal entries.

### `gradient_fd`

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

- **Call:** `g = ricemath.optimsmall.gradient_fd(f, x)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector, returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The point. | At least 1 element, all finite. |

- **Result:** A column vector with one slope for each input. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
d = ricemath.optimsmall.gradient_fd(@(x) sum(x .* x), [1; 2]);
```

```text
gradient_fd = 1.99999999998 3.99999999996
```
- **Method:** Central finite differences.

### `gradient_richardson`

**In plain words:** Finds slopes like `gradient_fd` with more exact results, using Richardson extrapolation. It calls your rule more often.

- **Call:** `g = ricemath.optimsmall.gradient_richardson(f, x)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector, returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The point. | At least 1 element, all finite. |

- **Result:** A column vector with one slope for each input. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
- **Example:** `g = ricemath.optimsmall.gradient_richardson(f, x)` with the arguments above. See Quick start for a full program.
- **Method:** Central differences with Richardson extrapolation.

### `derivative_richardson`

**In plain words:** Finds the slope of a rule with one input, at one point, with Richardson extrapolation.

- **Call:** `d = ricemath.optimsmall.derivative_richardson(f, x)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes one real number, returns one real number. | Finite scalar. |
| x | real scalar | unit of the input | The point. | Finite. |

- **Result:** A real scalar: the slope. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
- **Example:** `d = ricemath.optimsmall.derivative_richardson(f, x)` with the arguments above. See Quick start for a full program.
- **Method:** Central differences with Richardson extrapolation.

### `hessian_fd`

**In plain words:** Finds the table of second slopes of a rule with several inputs, at one point. Use it to see how curved the rule is.

- **Call:** `h = ricemath.optimsmall.hessian_fd(f, x)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: takes a column vector, returns one real number. | Finite scalar. |
| x | real column vector | unit of the input | The point. | At least 1 element, all finite. |

- **Result:** A column vector of `n*n` numbers in row order. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
- **Example:** `h = ricemath.optimsmall.hessian_fd(f, x)` with the arguments above. See Quick start for a full program.
- **Method:** Finite differences.

### `jacobian_fd`

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

- **Call:** `j = ricemath.optimsmall.jacobian_fd(f, x, r0)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | function handle | result unit | Your rule: returns a column vector of results. | Finite values. |
| x | real column vector | unit of the input | The point. | At least 1 element, all finite. |
| r0 | real vector | result unit | The results of `f` at `x`. | Not empty, up to date. |

- **Result:** A column vector of `m*n` numbers in row order. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:non_finite_value`: your rule gave a value that is not finite at the start. Check the rule and the start point.
- **Example:** `j = ricemath.optimsmall.jacobian_fd(f, x, r0)` with the arguments above. See Quick start for a full program.
- **Method:** Forward finite differences.

### `cholesky_factor`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

- **Call:** `l = ricemath.optimsmall.cholesky_factor(a, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | real vector | matrix unit | The matrix in row order. | At least `n*n` elements. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A column vector of `n*n` numbers: the lower triangle holds the factor, the upper triangle is as given. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:not_positive_definite`: the matrix is not positive definite. Make it symmetric with pivots above zero.
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
l = ricemath.optimsmall.cholesky_factor([4; 2; 2; 3], 2);
```

```text
cholesky_factor = 2 2 1 1.41421356237
```
- **Method:** Writes the matrix as L times the mirror of L, column by column.

### `cholesky_solve`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

- **Call:** `x = ricemath.optimsmall.cholesky_solve(l, n, b)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | real vector | square root of the matrix unit | The factor from `cholesky_factor`. | At least `n*n` elements. Not checked. |
| n | real scalar | count | The size. | Whole number, at least 1. |
| b | real vector | right-hand side unit | The right-hand side. | At least `n` elements. |

- **Result:** A column vector: the answer, in right-hand side units divided by matrix units. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
s = ricemath.optimsmall.cholesky_solve(l, 2, [2; 5]);
```

```text
cholesky_solve = -0.5 2
```
- **Method:** Solves forward with the triangle, then backward with its mirror.

### `cholesky_inverse`

**In plain words:** Gives the inverse of a matrix from its factor. Use it only when you need the whole inverse.

- **Call:** `inv = ricemath.optimsmall.cholesky_inverse(l, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | real vector | square root of the matrix unit | The factor from `cholesky_factor`. | At least `n*n` elements. Not checked. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A column vector of `n*n` numbers in row order. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `inv = ricemath.optimsmall.cholesky_inverse(l, n)` with the arguments above. See Quick start for a full program.
- **Method:** Inverts the triangle and multiplies it with its mirror.

### `cholesky_logdet`

**In plain words:** Gives the logarithm of the determinant of a matrix from its factor. Use it for likelihood sums.

- **Call:** `v = ricemath.optimsmall.cholesky_logdet(l, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | real vector | square root of the matrix unit | The factor from `cholesky_factor`. | At least `n*n` elements. Not checked. |
| n | real scalar | count | The size. | Whole number, at least 1. |

- **Result:** A real scalar, with no unit. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `v = ricemath.optimsmall.cholesky_logdet(l, n)` with the arguments above. See Quick start for a full program.
- **Method:** Sums the logarithms of the diagonal of the factor.

### `cholesky_rank1_update`

**In plain words:** Changes a factor when you add a rank-one term to its matrix. Use it to avoid a new factorization.

- **Call:** `r = ricemath.optimsmall.cholesky_rank1_update(l, n, v)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | real vector | square root of the matrix unit | The factor from `cholesky_factor`. | At least `n*n` elements. Not checked. |
| n | real scalar | count | The size. | Whole number, at least 1. |
| v | real vector | square root of the matrix unit | The vector of the update. | At least `n` elements, finite. |

- **Result:** A column vector: the new factor, then the changed `v`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
  - `ricemath:optimsmall:not_positive_definite`: the matrix is not positive definite. Make it symmetric with pivots above zero.
- **Example:** `r = ricemath.optimsmall.cholesky_rank1_update(l, n, v)` with the arguments above. See Quick start for a full program.
- **Method:** A rank-one update of the factor.

### `nnls`

**In plain words:** Fits non-negative amounts to your measurements. Use it when an unknown cannot be below zero, for example a mass or a share.

- **Call:** `r = ricemath.optimsmall.nnls(a, m, n, b)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | real vector | matrix unit | The matrix in row order, `m` rows and `n` columns. | `m*n` finite elements. |
| m, n | real scalars | count | Rows and columns. | Whole numbers, at least 1. |
| b | real vector | result unit | The `m` measurements. | `m` finite elements. |

- **Result:** A struct with the fields `x` (`n` amounts), `residual_norm` (the 2-norm of `a*x - b`, in the unit of `b`), `iterations` and `free_count` (the number of unknowns above zero). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a size that differs from `m` and `n`, or a value that is not finite). Correct the argument.
  - `ricemath:optimsmall:iteration_limit`: the search used all its iterations. Raise the limit or scale the data.
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
n = ricemath.optimsmall.nnls([1; 0; 1; 1; 1; 2], 3, 2, [4; 2; 1]);
```

```text
nnls free_count = 1
```
- **Method:** Lawson and Hanson active-set method.

### `nnls_weighted`

**In plain words:** Does the same as `nnls` and divides each row by its error `sigma`. Use it when the measurements have unequal errors.

- **Call:** `r = ricemath.optimsmall.nnls_weighted(a, m, n, b, sigma)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | real vector | matrix unit | The matrix in row order, `m` rows and `n` columns. | `m*n` finite elements. |
| m, n | real scalars | count | Rows and columns. | Whole numbers, at least 1. |
| b | real vector | result unit | The `m` measurements. | `m` finite elements. |
| sigma | real vector | result unit | The error of each measurement. | `m` elements, above 0. |

- **Result:** A struct with the fields `x` (`n` amounts), `residual_norm` (the 2-norm of `a*x - b`, in the unit of `b`), `iterations` and `free_count` (the number of unknowns above zero). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a size that differs from `m` and `n`, or a value that is not finite). Correct the argument.
  - `ricemath:optimsmall:iteration_limit`: the search used all its iterations. Raise the limit or scale the data.
- **Example:** `r = ricemath.optimsmall.nnls_weighted([1; 0; 0; 1], 2, 2, [2; -1], [1; 2]);` gives `r.x` equal to `[2; 0]`.
- **Method:** The same active-set method on rows divided by `sigma`.

### `bounded_least_squares`

**In plain words:** Fits unknowns that must stay between a lower and an upper limit.

- **Call:** `r = ricemath.optimsmall.bounded_least_squares(a, m, n, b, lower, upper)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | real vector | matrix unit | The matrix in row order, `m` rows and `n` columns. | `m*n` finite elements. |
| m, n | real scalars | count | Rows and columns. | Whole numbers, at least 1. |
| b | real vector | result unit | The `m` measurements. | `m` finite elements. |
| lower, upper | real vectors | unknown unit | The limits of each unknown. | `n` elements, `lower` not above `upper`. |

- **Result:** A struct with the fields `x` (`n` amounts), `residual_norm` (the 2-norm of `a*x - b`, in the unit of `b`), `iterations` and `free_count` (the number of unknowns above zero). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a size that differs from `m` and `n`, or a value that is not finite). Correct the argument.
  - `ricemath:optimsmall:iteration_limit`: the search used all its iterations. Raise the limit or scale the data.
- **Example:** `r = ricemath.optimsmall.bounded_least_squares([1; 0; 0; 1], 2, 2, [3; 3], [0; 0], [2; 5]);` gives `r.x` equal to `[2; 3]`.
- **Method:** Active-set method with a free, lower or upper state for each unknown.

### `nnls_covariance`

**In plain words:** Gives the uncertainty of the amounts that `nnls` left above zero, for a fixed free set. An unknown held at zero has no symmetric uncertainty.

- **Call:** `c = ricemath.optimsmall.nnls_covariance(a, m, n, x, residual_norm)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | real vector | matrix unit | The matrix in row order, `m` rows and `n` columns. | `m*n` finite elements. |
| m, n | real scalars | count | Rows and columns. | Whole numbers, at least 1. |
| x | real vector | unknown unit | The result of `nnls`. | `n` elements. |
| residual_norm | real scalar | result unit | From the `nnls` result. | Finite, not negative. |

- **Result:** A column vector of `n*n` numbers in row order. Rows and columns of unknowns at zero are 0. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a size that differs from `m` and `n`, or a value that is not finite). Correct the argument.
- **Example:** `c = ricemath.optimsmall.nnls_covariance([1; 0; 0; 1; 1; 1], 3, 2, [1; 0], 2);` gives `c(1)` equal to 1.
- **Method:** Inverse of the normal matrix of the free columns, scaled by the residual variance.

### `nnls_with_sum_constraint`

**In plain words:** Finds non-negative shares that add up to `total`.

- **Call:** `r = ricemath.optimsmall.nnls_with_sum_constraint(a, m, n, b, total)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | real vector | matrix unit | The matrix in row order, `m` rows and `n` columns. | `m*n` finite elements. |
| m, n | real scalars | count | Rows and columns. | Whole numbers, at least 1. |
| b | real vector | result unit | The `m` measurements. | `m` finite elements. |
| total | real scalar | unknown unit | The sum of the shares. | Finite, above 0. |

- **Result:** A struct with the fields `x` (`n` amounts), `residual_norm` (the 2-norm of `a*x - b`, in the unit of `b`), `iterations` and `free_count` (the number of unknowns above zero). The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a size that differs from `m` and `n`, or a value that is not finite). Correct the argument.
  - `ricemath:optimsmall:iteration_limit`: the search used all its iterations. Raise the limit or scale the data.
- **Example:** `r = ricemath.optimsmall.nnls_with_sum_constraint([1; 0; 0; 1], 2, 2, [1; 1], 2);` gives `r.x` equal to `[1; 1]`.
- **Method:** NNLS on the table with one added heavy row for the sum.

### `nnls_work_len`

**In plain words:** Tells you how many spare numbers `nnls` needs. The MATLAB calls make their own work space, so you rarely call it.

- **Call:** `k = ricemath.optimsmall.nnls_work_len(m, n)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m, n | real scalars | count | Rows and columns. | Whole numbers, at least 1. |

- **Result:** A number: `m*n + 2*m + 4*n`.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a size that differs from `m` and `n`, or a value that is not finite). Correct the argument.
- **Example:** `k = ricemath.optimsmall.nnls_work_len(3, 2);` gives 20.
- **Method:** A formula.

### `options_default`

**In plain words:** Gives the default search settings.

- **Call:** `o = ricemath.optimsmall.options_default(cls)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| cls | character vector | none | `'double'` (default) or `'single'`. | One of the two words. |

- **Result:** A struct with the fields `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol`, `max_iter` and `max_evals`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `o = ricemath.optimsmall.options_default(cls)` with the arguments above. See Quick start for a full program.
- **Method:** Reads the defaults from the C library.

### `error_kind`

**In plain words:** Gives the kind number of an error code.

- **Call:** `k = ricemath.optimsmall.error_kind(code)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| code | real scalar | none | A status code from an error struct. | Whole number. |

- **Result:** A real scalar: the kind number. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `k = ricemath.optimsmall.error_kind(code)` with the arguments above. See Quick start for a full program.
- **Method:** Takes the low byte of the code.

### `error_kind_name`

**In plain words:** Gives the name of the error kind of an error code.

- **Call:** `s = ricemath.optimsmall.error_kind_name(code)`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| code | real scalar | none | A status code from an error struct. | Whole number. |

- **Result:** A character vector, for example `'invalid_input'`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example `a` equals `b`). Correct the argument.
- **Example:** `s = ricemath.optimsmall.error_kind_name(code)` with the arguments above. See Quick start for a full program.
- **Method:** Looks the kind up in the table of kind names.

### `version`

**In plain words:** Tells you the version of the library.

- **Call:** `s = ricemath.optimsmall.version()`. For `single` (`f32`), pass `single` inputs or add `'single'` as the last argument.
- **Inputs:**

None.

- **Result:** A character vector, for example `'0.1.2'`. The class is `double`, or `single` for `single` inputs.
- **Errors:**
  - none.
- **Example:** `s = ricemath.optimsmall.version()` with the arguments above. See Quick start for a full program.
- **Method:** Reads the version of the C library.

### `curve_value`

**In plain words:** Finds the response of a calibration curve at one concentration. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `v = ricemath.optimsmall.curve_value(curve, p, x)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; p parameters [a, b, ln c, d] (4PL), [a, b, ln c, d, g] (5PL) or [vmax, ln km]; x concentration, above 0. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** One real number: the response.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
v = ricemath.optimsmall.curve_value(0, p, 10);
```

```text
curve_value = 1.05
```
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_gradient`

**In plain words:** Finds the slopes of the response with respect to each parameter, at one concentration. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `g = ricemath.optimsmall.curve_gradient(curve, p, x, grad)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; p parameters; x concentration; grad a vector with one slot for each parameter. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** A column vector of slopes, one for each parameter.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `g = ricemath.optimsmall.curve_gradient(curve, p, x, grad)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_start`

**In plain words:** Makes a start guess for a fit from your data. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `p = ricemath.optimsmall.curve_start(curve, x, y, p)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; x concentrations; y responses; p a vector with one slot for each parameter. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** A column vector: the start parameters.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `p = ricemath.optimsmall.curve_start(curve, x, y, p)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_fit`

**In plain words:** Fits a calibration curve to your data with weights, starting from `p`. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `r = ricemath.optimsmall.curve_fit(curve, x, y, weights, p, options)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; x concentrations; y responses; weights (1 / s^2); p start parameters; options from `options_default`. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** A struct with the fitted parameters `x`, the cost and the counts.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `r = ricemath.optimsmall.curve_fit(curve, x, y, weights, p, options)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_covariance`

**In plain words:** Finds the covariance of the fitted parameters. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `c = ricemath.optimsmall.curve_covariance(curve, x, weights, p, cost, cov)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; x concentrations; weights; p fitted parameters; cost of the fit; cov a vector with n*n slots. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** A column vector of n*n numbers in row order. There must be more points than parameters.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `c = ricemath.optimsmall.curve_covariance(curve, x, weights, p, cost, cov)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_value_u`

**In plain words:** Finds the response and its uncertainty at one concentration. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `r = ricemath.optimsmall.curve_value_u(curve, p, cov, x)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; p parameters; cov covariance from `curve_covariance`; x concentration. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** A column vector: the response and its standard uncertainty.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `r = ricemath.optimsmall.curve_value_u(curve, p, cov, x)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_inverse`

**In plain words:** Finds the concentration that gives a measured signal. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `x = ricemath.optimsmall.curve_inverse(curve, p, y)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; p parameters; y signal, inside the plateaus. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** One real number: the concentration.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
x = ricemath.optimsmall.curve_inverse(0, p, 1.05);
```

```text
curve_inverse = 10
```
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_inverse_u`

**In plain words:** Finds the concentration for a signal and its uncertainty. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `r = ricemath.optimsmall.curve_inverse_u(curve, p, cov, y, sigma_y)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; p parameters; cov covariance; y signal; sigma_y standard uncertainty of the signal. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** A column vector: the concentration and its standard uncertainty.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `r = ricemath.optimsmall.curve_inverse_u(curve, p, cov, y, sigma_y)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_half_response`

**In plain words:** Finds the concentration at the half response. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `h = ricemath.optimsmall.curve_half_response(curve, p)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; p parameters. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** One real number: the concentration.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** a call and its printed result (checked by `matlab/tests/test_docs.m`):

```matlab
h = ricemath.optimsmall.curve_half_response(0, p);
```

```text
curve_half_response = 10
```
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_half_response_u`

**In plain words:** Finds the concentration at the half response and its uncertainty. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `r = ricemath.optimsmall.curve_half_response_u(curve, p, cov)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; p parameters; cov covariance. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** A column vector: the concentration and its standard uncertainty.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `r = ricemath.optimsmall.curve_half_response_u(curve, p, cov)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

### `curve_work_len`

**In plain words:** Tells how many work numbers a fit of `m` points needs. It is for 4-parameter and 5-parameter logistic curves and the Michaelis-Menten curve.

- **Call:** `n = ricemath.optimsmall.curve_work_len(curve, m)`. The curve code is 0, 1 or 2.
- **Inputs:** curve code; m number of points. The code 0 is the 4-parameter logistic, 1 the 5-parameter logistic, 2 Michaelis-Menten. Parameters hold ln c, not c.
- **Result:** One real number: the count.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid (for example a curve code above 2, or a signal outside the plateaus). Correct the argument.
- **Example:** `n = ricemath.optimsmall.curve_work_len(curve, m)` with the arguments above.
- **Method:** Closed forms for the curve; the fit is a weighted Levenberg-Marquardt search.

## Errors

A C status gives the identifier `ricemath:optimsmall:<kind name>`. A bad argument (wrong class, complex value, sizes that differ) gives `ricemath:optimsmall:invalid_input`.

| Identifier | Cause |
|---|---|
| `ricemath:optimsmall:invalid_input` | An argument is not valid. |
| `ricemath:optimsmall:non_finite_value` | Your rule gave a value that is not finite. |
| `ricemath:optimsmall:iteration_limit` | The search used all its iterations or evaluations. |
| `ricemath:optimsmall:not_positive_definite` | The matrix is not positive definite. |
| `ricemath:optimsmall:callback` | A callback gave an error or a result of the wrong shape. |

Catch an error with `try ... catch e ... end` and read `e.identifier` and `e.message`. In the two-output form, `err` has `kind_name`, `status`, `message` and detail fields (`field`, `found`, `index` and `best`, when they apply). On success `err` is `[]`.

## Number types

Pass `double` or `single` real arrays. If one input is `single`, or the last argument is `'single'`, the library uses its `f32` export and results are `single`. The last argument `'double'` selects `f64`. Other classes and complex values give `invalid_input`.

## Accuracy

The test data holds 1,014 rows: 545 for `f64` and 469 for `f32`, with 120 rows that expect an error. The expected values come from an independent calculation with 70 digits. The MATLAB tests replay every row through this binding and compare the bits of each result, the error codes and the detail fields with the Rust core. The largest difference from the Rust core is 0 bits. See the [validation report](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/validation-report.json).

## Differences between MATLAB and Octave

- Octave builds the MEX file with `mkoctfile --mex`. MATLAB uses `mex`.
- The gate runs the tests with Octave only.
- An Octave package needs Octave 8.0 or newer.
- The calls, the arguments and the error identifiers are the same.


### `odr_fit_model`

**In plain words:** Fits a straight line, a polynomial, an exponential, a power law or a circle to points that have an error in x and in y (orthogonal distance regression).

- **Call:** `r = ricemath.optimsmall.odr_fit_model(model, n, x, y, sigma_x, sigma_y, beta, delta, cov, options)`. The model number is 0 for the line, 1 for the polynomial (degree 0 to 5), 2 for `a exp(b x)`, 3 for `a x^b` and 4 for the circle.
- **Inputs:** `n` is the number of points. `x` and `y` hold the points. `sigma_x` and `sigma_y` are the errors, in the units of x and y. `beta` holds the start values. `delta` (`n` times the x dimension) and `cov` (`p` times `p`) are lists of the size of the result. `options` comes from `options_default`.
- **Result:** A struct with `s`, `scale`, `dof`, `iterations`, `evaluations`, `stop`, and the lists `beta` (fitted values), `delta` (corrections of x) and `cov` (covariance of `beta`).
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: a size does not fit or there are too many parameters. Correct the argument.
- **Example:** `r = ricemath.optimsmall.odr_fit_model(0, 10, x, y, sx, sy, [5; -0.5], zeros(10, 1), zeros(4, 1), o)` gives `beta` near `[5.4799; -0.4805]` for the york case of `tests/data/odr.tsv`; `matlab/tests/test_odr.m` checks it.
- **Method:** Orthogonal distance regression by the Rust core.

### `odr_work_len`

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need.

- **Call:** `k = ricemath.optimsmall.odr_work_len(n, p, m, q)`.
- **Inputs:** `n` points, `p` parameters, `m` x values and `q` y values for each point. All are whole numbers, at least 1.
- **Result:** A real scalar: the work length.
- **Errors:**
  - `ricemath:optimsmall:invalid_input`: an argument is not valid. Correct the argument.
- **Example:** `k = ricemath.optimsmall.odr_work_len(10, 2, 1, 1)` gives a positive number.
- **Method:** Adds the sizes of the work tables.

## Release notes

Newest first. Only changes that a user of this page can see.

- **Unreleased:** the MATLAB and Octave package, built from a checkout, with every function of the C library in `f64` and `f32`.
- **0.1.1:** the version of the Rust core that this page calls.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-optim-small/issues).


## Technical notes

The binding is a MEX gateway, `matlab/src/mex_core.c`, that calls the C library. `tools/matlab/gen_mex.py` makes the `+ricemath/+optimsmall` wrappers; `gen_mex.py --check` checks them.
The gate runs `mh_style`, `mh_lint` and `mh_metric --ci` on `matlab/`, the C lint of the gateway (gcc, clang-tidy, cppcheck), and every `matlab/tests/test_*.m` through `run_tests.m`. `checkcode` is an owner step (D54). A lint exception needs a reason: `mh:ignore_style -- <reason>`.
`test_replay.m` replays every row and compares the bits. `test_docs.m` runs `matlab/examples/example.m`, compares its output with the text block, and checks each example of a function section against that output.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: odr_fit, odr_fit_cov, odr_fit_fd, odr_fit_implicit, odr_fixed. The model of these functions is a callback that returns a vector and takes two arguments, and the MEX gateway adapts only scalar and vector callbacks. Use `odr_fit_model` for the fixed models.
