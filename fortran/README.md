# ricemath_optimsmall: the library for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it when they must tune a design or fit a model to measurements.

This package is for people who write Fortran. You need no knowledge of Rust. The calculations run in the library `ricemath-optim-small`, which you call through the module `ricemath_optimsmall`.

## Install

You need a Fortran 2018 compiler (for example gfortran), the Fortran package manager `fpm`, and Rust to build the C library once.

```sh
git clone https://github.com/ricemath/ricemath-optim-small
cd ricemath-optim-small
cargo build --release -p ricemath-optim-small-capi
mkdir -p lib
cp target/release/libricemath_optim_small_capi.a lib/
```

In the `fpm.toml` of your program, name the folder `fortran` of your copy:

```toml
[dependencies]
ricemath_optimsmall = { path = "ricemath-optim-small/fortran" }
```

Then run your program and say where the library is:

```sh
fpm run --link-flag "-L/full/path/to/ricemath-optim-small/lib"
```

## Example

Find the lowest point of a rule with two inputs. The lowest point is at 1 and -2. Then make one wrong call to see an error.

```fortran
module my_rule
  use, intrinsic :: iso_c_binding
  implicit none
contains
  ! the rule: its lowest point is at x = 1, y = -2
  function bowl(x, n, ctx) bind(C) result(r)
    real(c_double), intent(in) :: x(*)
    integer(c_size_t), value :: n
    type(c_ptr), value :: ctx
    real(c_double) :: r
    r = (x(1) - 1.0_c_double)**2 + (x(2) + 2.0_c_double)**2
  end function bowl
end module my_rule

program example
  use, intrinsic :: iso_c_binding
  use ricemath_optimsmall
  use my_rule
  implicit none
  type(rm_options) :: options
  type(rm_minimum) :: best
  type(rm_error_detail) :: detail
  real(c_double) :: x(2), work(64)
  integer(c_size_t) :: n
  integer(c_int32_t) :: status

  n = 2
  status = rm_options_default(options, detail)
  x = 0.0_c_double
  status = rm_powell(c_funloc(bowl), c_null_ptr, x, n, options, &
    work, rm_powell_work_len(n), best, detail)
  if (status /= RM_OK) then
    print '(2a)', 'error: ', rm_error_kind_name(status)
  else
    print '(a,2f8.4)', 'best point:', x
    print '(a,f8.4)', 'value:     ', best%value
  end if

  ! a wrong call: the work array is said to be too short
  status = rm_powell(c_funloc(bowl), c_null_ptr, x, n, options, &
    work, 1_c_size_t, best, detail)
  print '(a,i0,2a)', 'kind ', rm_optimsmall_error_kind(status), ': ', rm_error_kind_name(status)
end program example
```

Output:

```
best point:  1.0000 -2.0000
value:       0.0000
kind 1: invalid_input
```

## Errors

Every call gives back a status. `RM_OK` (0) means success. Your program does not stop when the library rejects an input, so test the status after each call.

`rm_optimsmall_error_kind(status)` gives the kind of fault: 1 bad input, 2 value not finite, 3 limit of iterations reached, 4 matrix not positive definite, 5 missing pointer, 6 internal fault, 7 unknown fault. `rm_error_kind_name(status)` gives its name. The status itself also tells which input is at fault, so compare the kind, not the status.

The argument `detail` (`rm_error_detail`) holds more about the fault. Its fields `field` and `reason` are C texts that end at the first null character.

## Functions

Your rule is a procedure with `bind(C)` in a module. Give it to a function with `c_funloc`. The argument `ctx` is passed to your rule unchanged; use `c_null_ptr` if you do not need it. The abstract interfaces `rm_fn1` (one number), `rm_fn_n` (several numbers) and `rm_fn_vec` (several results) show the shape of a rule.

Get the default settings with `rm_options_default(options, detail)`, then change `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol`, `max_iter` or `max_evals`. Sizes have the kind `c_size_t`. Numbers have the kind `c_double`. Each function and type also has a 32-bit form with `_f32` at the end of its name, which uses `c_float`. `rm_version()` gives the version of the library.

### `golden`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

```fortran
status = rm_golden(c_funloc(f), ctx, a, b, options, out, detail)
```

Inputs: `f` is your rule: one number in, one number out. `a` and `b` are the limits of the search, in the units of your input.

Result: `out` (`rm_scalar`): `x` (the lowest point), `value`, `lo` and `hi` (the interval that holds `x`), `iterations`, `evaluations` and `stop`.

### `brent_min`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

```fortran
status = rm_brent_min(c_funloc(f), ctx, a, b, options, out, detail)
```

Inputs: The same as `rm_golden`.

Result: The same as `rm_golden`.

### `bracket_min`

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

```fortran
status = rm_bracket_min(c_funloc(f), ctx, a, b, options, out, detail)
```

Inputs: `f` is your rule. `a` and `b` are two start points.

Result: `out` (`rm_bracket`): the points `a`, `b`, `c`, the values `fa`, `fb`, `fc` of your rule at them, and `evaluations`. `fb` is the lowest.

### `nelder_mead`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

```fortran
status = rm_nelder_mead(c_funloc(f), ctx, x, n, options, work, work_len, out, detail)
```

Inputs: `f` is your rule of `n` numbers. `x` is the start point. `work` is scratch space of size `rm_nelder_mead_work_len(n)`. `rm_nelder_mead_bounded` also takes `lower, n, upper, n` after `n`, and keeps each input between them.

Result: `x` holds the best point. `out` (`rm_minimum`): `value`, `iterations`, `evaluations`, `jacobians` and `stop`.

### `nelder_mead_work_len`

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

```fortran
size = rm_nelder_mead_work_len(n)
```

Inputs: `n` is the number of inputs.

Result: The number of items that `work` needs.

### `powell`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

```fortran
status = rm_powell(c_funloc(f), ctx, x, n, options, work, work_len, out, detail)
```

Inputs: The same as `rm_nelder_mead`, with `work` of size `rm_powell_work_len(n)`. `rm_powell_bounded` adds limits.

Result: The same as `rm_nelder_mead`.

### `powell_work_len`

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

```fortran
size = rm_powell_work_len(n)
```

Inputs: `n` is the number of inputs.

Result: The number of items that `work` needs.

### `levenberg_marquardt`

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

```fortran
status = rm_levenberg_marquardt(c_funloc(residual), c_funloc(jacobian), ctx, x, n, m, options, work, work_len, out, detail)
```

Inputs: `residual` gives the `m` differences between model and measurement. `jacobian` gives their `m` by `n` slopes, row 1 first. `x` is the start values. `work` has size `rm_lm_work_len(m, n)`. `rm_levenberg_marquardt_weighted` also takes `weights, m` after `ctx`. `rm_levenberg_marquardt_robust` takes `loss, f_scale` after `ctx` (loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan) and `work` of size `rm_lm_robust_work_len(m, n)`.

Result: `x` holds the fitted values. `out` (`rm_minimum`): `value` (the final cost), counts and `stop`.

### `levenberg_marquardt_fd`

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

```fortran
status = rm_levenberg_marquardt_fd(c_funloc(residual), ctx, x, n, m, options, work, work_len, out, detail)
```

Inputs: The same as `rm_levenberg_marquardt`, without `jacobian`.

Result: The same as `rm_levenberg_marquardt`.

### `lm_work_len`

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

```fortran
size = rm_lm_work_len(m, n)
```

Inputs: `m` differences and `n` values.

Result: The number of items that `work` needs.

### `covariance`

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

```fortran
status = rm_covariance(jac, m*n, m, n, cost, cov, n*n, work, work_len, detail)
```

Inputs: `jac` is the `m` by `n` slopes at the fit, row 1 first. `cost` is the final cost. `rm_covariance_unscaled` has no `cost`. `rm_standard_errors(cov, n*n, n, se, n, detail)` and `rm_correlation(cov, n*n, n, corr, n*n, detail)` use the result.

Result: `cov`, the `n` by `n` covariance matrix, row 1 first.

### `gradient_fd`

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

```fortran
status = rm_gradient_fd(c_funloc(f), ctx, x, n, g, n, evals, detail)
```

Inputs: `f` is your rule of `n` numbers. `x` is the point. `rm_gradient_richardson` has the same inputs. `rm_derivative_richardson(c_funloc(f), ctx, x, slope, evals, detail)` works on one number. `rm_hessian_fd(c_funloc(f), ctx, x, n, hess, n*n, evals, detail)` gives the second slopes.

Result: `g`, one slope for each input, and `evals`, the number of calls of your rule.

### `jacobian_fd`

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

```fortran
status = rm_jacobian_fd(c_funloc(residual), ctx, x, n, r0, m, jac, m*n, work, work_len, evals, detail)
```

Inputs: `x` is the point and `r0` is the value of `residual` there. `work_len` is at least `m`.

Result: `jac`, the slopes, row 1 first, and `evals`.

### `cholesky_factor`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

```fortran
status = rm_cholesky_factor(a, n*n, n, detail)
```

Inputs: `a` is a symmetric `n` by `n` matrix, row 1 first.

Result: `a` is replaced by the factor in its lower triangle. `rm_cholesky_logdet`, `rm_cholesky_inverse` and `rm_cholesky_rank1_update` use the factor.

### `cholesky_solve`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

```fortran
status = rm_cholesky_solve(l, n*n, n, b, n, detail)
```

Inputs: `l` is the factor from `rm_cholesky_factor`. `b` is the right side.

Result: `b` is replaced by the solution.

### `bfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

```fortran
status = rm_bfgs(c_funloc(f), ctx, x, n, options, work, work_len, out, detail)
```

Inputs: `x` is the start point. Your rule `f(x, n, g, ctx)` writes the `n` slopes into `g` and returns the value. Set `gtol` in `options`: the default is 0. `work` is scratch space of size `rm_bfgs_work_len(n)`. The 32-bit form is `rm_bfgs_f32`.

Result: `x` holds the best point. `out` (`rm_minimum`): `value`, `iterations`, `evaluations`, `jacobians` and `stop`. The status is not 0 for a bad input, a `work` that is too short, or a value that is not finite. An error in your rule cannot cross the call.

### `bfgs_work_len`

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

```fortran
size = rm_bfgs_work_len(n)
```

Inputs: `n` is the number of inputs.

Result: The number of items that `work` needs.

### `bfgs_fd`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

```fortran
status = rm_bfgs_fd(c_funloc(f), ctx, x, n, options, work, work_len, out, detail)
```

Inputs: As `rm_bfgs`, but your rule `f(x, n, g, ctx)` only returns the value. The library finds the slopes. `work` is of size `rm_bfgs_fd_work_len(n)`. The 32-bit form is `rm_bfgs_fd_f32`.

Result: `x` holds the best point. `out` (`rm_minimum`): `value`, `iterations`, `evaluations`, `jacobians` and `stop`. The status is not 0 for a bad input, a `work` that is too short, or a value that is not finite. An error in your rule cannot cross the call. `evaluations` is `jacobians` times (2 n + 1).

### `bfgs_fd_work_len`

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

```fortran
size = rm_bfgs_fd_work_len(n)
```

Inputs: `n` is the number of inputs.

Result: The number of items that `work` needs.

### `lbfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

```fortran
status = rm_lbfgs(c_funloc(f), ctx, x, n, history, options, work, work_len, out, detail)
```

Inputs: As `rm_bfgs`, plus `history`: how many past steps to keep, at least 1 (5 to 20 is usual). `work` is of size `rm_lbfgs_work_len(n, history)`. The 32-bit form is `rm_lbfgs_f32`.

Result: `x` holds the best point. `out` (`rm_minimum`): `value`, `iterations`, `evaluations`, `jacobians` and `stop`. The status is not 0 for a bad input, a `work` that is too short, or a value that is not finite. An error in your rule cannot cross the call. A `history` of 0 gives an invalid input status.

### `lbfgs_work_len`

**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

```fortran
size = rm_lbfgs_work_len(n, history)
```

Inputs: `n` is the number of inputs. `history` is the number of past steps.

Result: The number of items that `work` needs.



### `nnls`

**In plain words:** Finds the amounts that fit your measurements best, when no amount may be below zero. Use it to split a mixture into its parts.

```fortran
st = rm_nnls(a, a_len, m, n, b, b_len, x, n, work, rm_nnls_work_len(m, n), norm, passes, free_count, detail)
```

Inputs: `a` is the `m` by `n` matrix, row by row. `b` is the `m` measurements. `work` has `rm_nnls_work_len(m, n)` items.

Result: `x` holds the `n` amounts and `norm` the size of the remaining error. An invalid input (for example `m` = 0) gives the kind `RM_INVALID_INPUT`.

### `nnls_weighted`

**In plain words:** The same as `nnls`, but each row has its own standard deviation (`sigma`, each more than 0).

```fortran
st = rm_nnls_weighted(a, a_len, m, n, b, b_len, sigma, m, x, n, work, work_len, norm, passes, free_count, detail)
```

### `nnls_with_sum_constraint`

**In plain words:** The same as `nnls`, but the amounts must add up to `total` (0 or more). `work` has `rm_nnls_work_len(m + 1, n)` items.

```fortran
st = rm_nnls_with_sum_constraint(a, a_len, m, n, b, b_len, total, x, n, work, work_len, norm, passes, free_count, detail)
```

### `bounded_least_squares`

**In plain words:** The same as `nnls`, but each amount has a lower and an upper limit. A lower limit above its upper limit gives `RM_INVALID_INPUT`.

```fortran
st = rm_bounded_least_squares(a, a_len, m, n, b, b_len, lower, n, upper, n, x, n, work, work_len, norm, passes, free_count, detail)
```

### `nnls_covariance`

**In plain words:** Tells you how sure the amounts of `nnls` are. `work` has `2 * n * n` items.

```fortran
st = rm_nnls_covariance(a, a_len, m, n, x, n, norm, cov, n * n, work, work_len, detail)
```




### `odr_fit`

**In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.

`x`, `y`, `sigma_x` and `sigma_y` hold one row for each point, in the units of x and y. `beta` is the start value and receives the result; `delta` has `n * m` items and `cov` has `p * p` items. The result `out` is an `rm_odr` with `s` (the sum of squares), `scale`, `dof`, `iterations`, `evaluations` and `stop`. A bad input gives `RM_INVALID_INPUT` (the argument number is the status divided by 256). The model and its slopes are `bind(C)` procedures given with `c_funloc`; no error crosses the call. Each has an `_f32` form.

```fortran
st = rm_odr_fit(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, beta, p, delta, delta_len, cov, cov_len, options, work, work_len, out, detail)
```

### `odr_fit_cov`

**In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.

`err_cov` holds one matrix of side `m + q` for each point (squared units); `x` and `y` hold one row for each point, in the units of x and y. `beta` is the start value and receives the result; `delta` has `n * m` items and `cov` has `p * p` items. The result `out` is an `rm_odr` with `s` (the sum of squares), `scale`, `dof`, `iterations`, `evaluations` and `stop`. A bad input gives `RM_INVALID_INPUT` (the argument number is the status divided by 256). The model and its slopes are `bind(C)` procedures given with `c_funloc`; no error crosses the call. Each has an `_f32` form.

```fortran
st = rm_odr_fit_cov(model, deriv, ctx, n, m, q, x, x_len, y, y_len, err_cov, err_cov_len, beta, p, delta, delta_len, cov, cov_len, options, work, work_len, out, detail)
```

### `odr_fit_fd`

**In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.

`x`, `y`, `sigma_x` and `sigma_y` hold one row for each point, in the units of x and y. `beta` is the start value and receives the result; `delta` has `n * m` items and `cov` has `p * p` items. The result `out` is an `rm_odr` with `s` (the sum of squares), `scale`, `dof`, `iterations`, `evaluations` and `stop`. A bad input gives `RM_INVALID_INPUT` (the argument number is the status divided by 256). The model and its slopes are `bind(C)` procedures given with `c_funloc`; no error crosses the call. Each has an `_f32` form.

```fortran
st = rm_odr_fit_fd(model, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, beta, p, delta, delta_len, cov, cov_len, options, work, work_len, out, detail)
```

### `odr_fit_implicit`

**In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.

`x`, `y`, `sigma_x` and `sigma_y` hold one row for each point, in the units of x and y. `beta` is the start value and receives the result; `delta` has `n * m` items and `cov` has `p * p` items. The result `out` is an `rm_odr` with `s` (the sum of squares), `scale`, `dof`, `iterations`, `evaluations` and `stop`. A bad input gives `RM_INVALID_INPUT` (the argument number is the status divided by 256). The model and its slopes are `bind(C)` procedures given with `c_funloc`; no error crosses the call. Each has an `_f32` form.

```fortran
st = rm_odr_fit_implicit(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, beta, p, delta, delta_len, cov, cov_len, options, work, work_len, out, detail)
```

### `odr_fixed`

**In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.

`x`, `y`, `sigma_x` and `sigma_y` hold one row for each point, in the units of x and y. `beta` is the start value and receives the result; `delta` has `n * m` items and `cov` has `p * p` items. The result `out` is an `rm_odr` with `s` (the sum of squares), `scale`, `dof`, `iterations`, `evaluations` and `stop`. A bad input gives `RM_INVALID_INPUT` (the argument number is the status divided by 256). The model and its slopes are `bind(C)` procedures given with `c_funloc`; no error crosses the call. Each has an `_f32` form.

```fortran
st = rm_odr_fixed(model, deriv, ctx, n, m, q, x, x_len, y, y_len, sigma_x, sigma_x_len, sigma_y, sigma_y_len, fixed, fixed_len, lower, lower_len, upper, upper_len, beta, p, delta, delta_len, cov, cov_len, options, work, work_len, out, detail)
```

### `odr_work_len`

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need.

```fortran
wl = rm_odr_work_len(n, p, m, q)
```

`rm_odr_fit_model` uses a fixed model by number (0 line, 1 polynomial, 2 `a exp(b x)`, 3 `a x^b`, 4 circle) and needs no procedure.

## Release notes

Newest first. Only changes that a Fortran user can see.

### Unreleased

- The functions `bfgs`, `bfgs_fd`, `lbfgs` and their work length functions, in 64-bit and 32-bit forms.

### 0.1.1 (2026-12-17)

- First release of the Fortran module `ricemath_optimsmall`.
- It has the searches, the model fitting, the slopes and the Cholesky tools of the library.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Source

The source is in the folder [fortran](https://github.com/ricemath/ricemath-optim-small/tree/main/fortran).

## Technical notes

### Tests

Tests: `fortran/test/check.f90` replays the quadratic rows of `tests/data/bfgs.tsv` in place with the bound 1e-9 of `tests/bfgs.rs` (1e-6 for `bfgs_fd`), and tests a short `work` table.

Tests: `fortran/test/nnls.f90` replays the 80 `nnls` rows and the 363 `bounded` rows of `tests/data/nnls.tsv` in place, with the bounds of `tests/nnls.rs`. It checks `nnls_weighted` against the scaled problem, `nnls_with_sum_constraint` against its total, `nnls_covariance` for a positive diagonal, and one invalid input for each function.

Tests: `fortran/test/odr.f90` replays the york case of `tests/data/odr.tsv` in place with the tolerances of `tests/odr.rs`, and calls `rm_odr_fit_model` with an invalid model number.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
