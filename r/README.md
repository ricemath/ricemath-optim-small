# ricemathoptimsmall: the library for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it when they must tune a design or fit a model to measurements.

This package is for people who write R. You need no knowledge of Rust. The calculations run in the library `ricemath-optim-small`, which you call through the package `ricemathoptimsmall`.

## Install

The package needs R 4.0 or newer and the C library of ricemath-optim-small (`libricemath_optim_small_capi`). Build the library once, then install the package from the `r` folder:

```sh
cargo build --release --manifest-path capi/Cargo.toml
R CMD INSTALL r
```

To use a library in another place, set `RICEMATH_OPTIMSMALL_INCLUDE` (the folder with `ricemath_optimsmall.h`) and `RICEMATH_OPTIMSMALL_LIBDIR` (the folder with the library) before you install.

```r
library(ricemathoptimsmall)
```

## Example

Find the lowest point of a curve with two inputs. The lowest point is at 1 and -2.

```r
library(ricemathoptimsmall)
f <- function(x) (x[1] - 1)^2 + (x[2] + 2)^2
fit <- powell(f, c(0, 0))
round(fit$x, 4)
round(fit$value, 8)
```

Output:

```
[1]  1 -2
[1] 0
```

## Errors

When the library cannot do a call, R stops the call with an error. The text starts with `status` and a number, then the name of the kind of fault and the input at fault. Your R session goes on. Use `tryCatch` to handle it:

```r
r <- tryCatch(golden(function(x) x^2, 5, 0), error = function(e) conditionMessage(e))
```

Status -1 means a bad argument, such as a rule that is not a function. Status -2 means that your rule failed or returned a wrong value. Other numbers come from the library: 1 bad input, 2 value not finite, 3 limit of iterations reached, 4 matrix not positive definite.

## Functions

Matrices go in and come out as vectors in row order (row 1 first). Numbers are 64-bit.

### `golden`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

```r
golden(f, a, b, options = NULL)
```

Inputs: `f` is your rule: a function of one number that returns one number. `a` and `b` are the two limits of the search, in the units of your input. `options` is a vector from `optim_options()`, or NULL.

Result: A list with `x` (the lowest point), `value` (your rule at `x`), `lo` and `hi` (the interval that holds `x`), `iterations`, `evaluations` and `stop`.

### `brent_min`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

```r
brent_min(f, a, b, options = NULL)
```

Inputs: The same inputs as `golden`.

Result: The same list as `golden`.

### `bracket_min`

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

```r
bracket_min(f, a, b, options = NULL)
```

Inputs: `f` is your rule. `a` and `b` are two start points.

Result: A list with three points `a`, `b`, `c`, the values `fa`, `fb`, `fc` of your rule at them, and `evaluations`. The value `fb` is the lowest of the three.

### `nelder_mead`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

```r
nelder_mead(f, x, options = NULL)
```

Inputs: `f` is your rule: a function of a vector that returns one number. `x` is the start point. Also `nelder_mead_bounded(f, x, lower, upper, options)` keeps each input between `lower` and `upper`.

Result: A list with `x` (the best point), `value`, `iterations`, `evaluations`, `jacobians` and `stop`.

### `powell`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

```r
powell(f, x, options = NULL)
```

Inputs: The same inputs as `nelder_mead`. Also `powell_bounded(f, x, lower, upper, options)`.

Result: The same list as `nelder_mead`.

### `bfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

```r
bfgs(f, x, options = NULL)
```

Inputs: `f` takes the point and returns the value with the slopes in its attribute `gradient`, for example `structure(sum(x^2), gradient = 2 * x)`. `x` is the start point. Set `gtol` in `options` (see `optim_options`): the default is 0.

Result: The same list as `nelder_mead`: `x`, `value`, `iterations`, `evaluations`, `jacobians` and `stop`. An invalid input or a failing `f` gives an R error that starts with `status`.

### `bfgs_fd`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

```r
bfgs_fd(f, x, options = NULL)
```

Inputs: as `bfgs`, but `f` returns the value only. Set `gtol` to about 1e-6.

Result: The same list as `nelder_mead`: `x`, `value`, `iterations`, `evaluations`, `jacobians` and `stop`. An invalid input or a failing `f` gives an R error that starts with `status`.

### `lbfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

```r
lbfgs(f, x, history, options = NULL)
```

Inputs: as `bfgs`, plus `history`: how many past steps to keep (at least 1).

Result: The same list as `nelder_mead`: `x`, `value`, `iterations`, `evaluations`, `jacobians` and `stop`. An invalid input or a failing `f` gives an R error that starts with `status`.

### `levenberg_marquardt`

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

```r
levenberg_marquardt(residual, jacobian, x, m, options = NULL)
```

Inputs: `residual` is a function of the parameter vector that returns the `m` differences between model and measurement. `jacobian` returns the `m` by `n` matrix of slopes of those differences. `x` is the start parameters. Also `levenberg_marquardt_weighted(residual, jacobian, weights, x, m, options)` and `levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options)`.

Result: A list with `x` (the fitted parameters), `value` (the final cost), `iterations`, `evaluations`, `jacobians` and `stop`.

### `levenberg_marquardt_fd`

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

```r
levenberg_marquardt_fd(residual, x, m, options = NULL)
```

Inputs: The same inputs as `levenberg_marquardt`, without `jacobian`: the library finds the slopes by small steps.

Result: The same list as `levenberg_marquardt`.

### `covariance`

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

```r
covariance(jac, m, n, cost)
```

Inputs: `jac` is the `m` by `n` matrix of slopes at the fit, as a vector in row order (row 1 first). `cost` is the final cost of the fit. Also `covariance_unscaled(jac, m, n)`, `standard_errors(cov, n)` and `correlation(cov, n)`.

Result: The `n` by `n` covariance matrix as a vector in row order. `standard_errors` returns `n` numbers.

### `gradient_fd`

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

```r
gradient_fd(f, x)
```

Inputs: `f` is your rule, a function of a vector. `x` is the point. Also `gradient_richardson(f, x)`, `derivative_richardson(f, x)` for one number, and `hessian_fd(f, x)`.

Result: A list with `gradient` (one slope for each input) and `evaluations`.

### `jacobian_fd`

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

```r
jacobian_fd(residual, x, r0)
```

Inputs: `residual` is a function of a vector that returns a vector. `x` is the point. `r0` is the value of `residual` at `x`.

Result: A list with `jacobian` (the matrix of slopes as a vector in row order) and `evaluations`.

### `cholesky_factor`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

```r
cholesky_factor(a, n)
```

Inputs: `a` is a symmetric matrix with `n` rows as a vector in row order.

Result: The Cholesky factor as a vector in row order. The lower triangle holds the factor. Also `cholesky_logdet(l, n)`, `cholesky_inverse(l, n)` and `cholesky_rank1_update(l, n, v)`.

### `cholesky_solve`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

```r
cholesky_solve(l, n, b)
```

Inputs: `l` is the factor from `cholesky_factor`. `b` is the right side of the equations.

Result: The solution as a vector.

Not in this language: lm_work_len, nelder_mead_work_len, powell_work_len (the package finds the work size by itself), and the 32-bit versions.
Not in this language: bfgs_work_len, bfgs_fd_work_len, lbfgs_work_len (the package finds the work size by itself).

## Release notes

Newest first. Only changes that an R user can see.

### 0.1.1 (2026-12-16)

- First release of the R package `ricemathoptimsmall`.
- It has the searches, the model fitting, the slopes and the Cholesky tools of the library.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Least squares with limits

These functions take the matrix `a` as an R matrix (`m` rows, `n` columns, `n` from 1 to 64). The C library gets it as a flat row-major vector. Each result is a list with `x`, `residual_norm`, `iterations` and `free_count`. R has the double form only.

- `nnls(a, b)`: the best fit with every unknown at least 0.
- `nnls_weighted(a, b, sigma)`: the same, with the error `sigma` of each row.
- `bounded_least_squares(a, b, lower, upper)`: each unknown stays between its bounds.
- `nnls_with_sum_constraint(a, b, total)`: the sum of the unknowns is held at `total`.
- `nnls_covariance(a, x, residual_norm)`: the `n` by `n` covariance of the free unknowns. An unknown at 0 gives zeros.
- `nnls_work_len(m, n)`: the work size of the C library. R makes the work space by itself.

A bad input (for example a `NaN` in `a`) is an R error that starts with `status`.

```r
nnls(rbind(c(1, 0), c(0, 1)), c(1, -1))$x  # 1 0
```

## Source

The source is in the folder [r](https://github.com/ricemath/ricemath-optim-small/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: odr_fit, odr_fit_cov, odr_fit_fd, odr_fit_implicit, odr_fixed, odr_work_len (the C library and this page get them in a later task).
