# ricemathoptimsmall: the library for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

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

### `curve_value`

**In plain words:** Gives the response of the curve at one concentration.

```r
curve_value(curve, p, x)
```

**Inputs:** `curve`; `p`, the parameters in the order above (finite; `b` not 0; `g` above 0); `x`, the concentration (above 0; for Michaelis-Menten 0 or more).

**Result:** the response, in the units of your readings.

**It fails when:** `p` has the wrong length or a value that is not valid, or `x` is out of range.

```r
curve_value(curve_logistic4(), c(2, 1.5, 0, 0), 1)  # 1
```

### `curve_gradient`

**In plain words:** Gives the response and its slope with respect to each parameter.

```r
curve_gradient(curve, p, x)
```

**Inputs:** the inputs of [curve_value](#curve_value), and `grad`, a list of at least as many numbers as the curve has parameters.

**Result:** the response; `grad` holds one slope per parameter, in the order of `p`.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid, or `grad` is too short.

### `curve_start`

**In plain words:** Finds start values for a fit from the data itself.

```r
curve_start(curve, x, y)
```

**Inputs:** `curve`; `x` and `y`, the concentrations and the readings (the same length, at least as many points as parameters, finite); `p`, the output list.

**Result:** `p` holds the start values. For the logistic curves the plateaus come from the readings at the smallest and the largest concentration, and the slope and `ln c` from a line through the scaled readings. For Michaelis-Menten they come from a line through `1 / y` against `1 / x`. `g` starts at 1.

**It fails when:** the data is not valid, `p` is too short, or the data has no curve in it (the two end readings are equal, or all Michaelis-Menten readings are 0). The error names `y`.

### `curve_work_len`

**In plain words:** Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points.

```r
curve_work_len(curve, m)
```

**Inputs:** `curve`; `m`, the number of points.

**Result:** the length of the `work` list.

**It fails when:** it does not fail.

### `curve_fit`

**In plain words:** Fits the curve to your readings by weighted least squares.

```r
curve_fit(curve, x, y, weights = numeric(0)
```

**Inputs:** `curve`; `x` and `y` (see [curve_start](#curve_start)); `weights`, one per point, finite and at least 0 (use `1 / s^2` for a reading with standard deviation `s`, or all 1); `p`, the start values, replaced by the best values; `options`; `work`, at least `curve_work_len(curve, m)` numbers.

**Result:** the final cost (half the weighted sum of squared residuals) and the usual counts. The parameters are in `p`.

**It fails when:** the data, the weights, `p`, the options or `work` are not valid; the start values give a response that is not finite; or the search reaches its limit (the best values are in `p`).

### `curve_covariance`

**In plain words:** Gives the error bars of the fitted parameters.

```r
curve_covariance(curve, x, weights = numeric(0)
```

**Inputs:** `curve`; `x`; `weights`; `p`, the fitted values; `cost`, the cost that [curve_fit](#curve_fit) returned; `cov`, at least `n * n` numbers; `work`.

**Result:** `cov` holds the `n` by `n` covariance matrix, row by row. The square roots of its diagonal are the standard errors.

**It fails when:** an input is not valid, there are not more points than parameters, or the data cannot tell two parameters apart.

### `curve_value_u`

**In plain words:** Gives the response of the fitted curve and its standard uncertainty.

```r
curve_value_u(curve, p, cov, x)
```

**Inputs:** the inputs of [curve_value](#curve_value), and `cov` with at least `n * n` finite numbers.

**Result:** the response and `sqrt(g^T cov g)`, where `g` is the list of slopes. It is the uncertainty of the curve, not of a new reading.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid or `cov` is too short.

### `curve_inverse`

**In plain words:** Gives the concentration that makes a given reading.

```r
curve_inverse(curve, p, y)
```

**Inputs:** `curve`; `p`; `y`, the reading. It must lie strictly between the two plateaus.

**Result:** the concentration, in the units of `x`.

**It fails when:** `p` is not valid, `y` is not finite, or `y` is on or outside a plateau. The error names `y`. There is no number for such a reading.

### `curve_inverse_u`

**In plain words:** Gives the concentration for a reading and its standard uncertainty.

```r
curve_inverse_u(curve, p, cov, y, sigma_y)
```

**Inputs:** the inputs of [curve_inverse](#curve_inverse), `cov` from [curve_covariance](#curve_covariance), and `sigma_y`, the standard uncertainty of the reading (finite, 0 or more).

**Result:** the concentration and its standard uncertainty. The rule is first order: `var(x) = (dx/dp)^T cov (dx/dp) + (sigma_y / f'(x))^2`. It is poor near a plateau.

**It fails when:** the inputs of [curve_inverse](#curve_inverse) are not valid, `cov` is too short or `sigma_y` is not valid.

### `curve_half_response`

**In plain words:** Gives the concentration where the curve is half way between its two plateaus.

```r
curve_half_response(curve, p)
```

**Inputs:** `curve`; `p`.

**Result:** the concentration, always above 0. It is `c` for the four-parameter curve, `km` for Michaelis-Menten and `exp(ln c + ln(2^(1/g) - 1) / b)` for the five-parameter curve.

**It fails when:** `p` is not valid or the two plateaus are equal.

### `curve_half_response_u`

**In plain words:** Gives the half-response concentration and its standard uncertainty.

```r
curve_half_response_u(curve, p, cov)
```

**Inputs:** the inputs of [curve_half_response](#curve_half_response), and `cov`.

**Result:** the concentration and `x * sqrt(h^T cov h)`, where `h` holds the slopes of `ln x` with respect to the parameters.

**It fails when:** the inputs of [curve_half_response](#curve_half_response) are not valid or `cov` is too short.

## Fits with measurement errors in both axes

The ODR functions fit a smooth model when both the coordinates and the responses have
measurement errors. All arrays are numeric vectors in row order, one point after another.
There are `n` points, `m` coordinates per point and `q` responses per point.
`beta` contains the start parameters; the package copies it and allocates work memory.
The callback `model(x, beta)` receives one point and returns `q` numbers.
The callback `deriv(x, beta)` returns `list(g, xd)`: the `q` by `p` parameter
slopes and the `q` by `m` coordinate slopes, each as a vector in row order.

### `odr_fit`

**In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.

```r
odr_fit(model, deriv, x, y, sigma_x, sigma_y, beta, options = NULL, m = 1, q = 1)
```

Fits the explicit model to the points. `sigma_x` and `sigma_y` give one standard
deviation for every coordinate and response, in their respective units. The result
is a list with fitted `beta`, coordinate corrections `delta`, the unscaled parameter
covariance `cov` in row order, sum of squares `s`, `scale = s / dof`, degrees of
freedom `dof`, `iterations`, `evaluations` and `stop`. Multiply `cov` by `scale`
to estimate a covariance scaled by the residual variance.

### `odr_fit_cov`

**In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.

```r
odr_fit_cov(model, deriv, x, y, err_cov, beta, options = NULL, m = 1, q = 1)
```

Uses a full measurement covariance block for each point instead of standard deviations.
Each block has side `m + q`, coordinates first, in squared measurement units.
Flatten the blocks in row order. The result is the same list as `odr_fit`.

### `odr_fit_fd`

**In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.

```r
odr_fit_fd(model, x, y, sigma_x, sigma_y, beta, options = NULL, m = 1, q = 1)
```

Computes the slopes by finite differences. The model must be smooth. Inputs and
result are as for `odr_fit`, with no derivative callback.

### `odr_fit_implicit`

**In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.

```r
odr_fit_implicit(model, deriv, x, sigma_x, beta, options = NULL, m = 2)
```

Fits an equation `model(x, beta) = 0`, such as a circle. The model returns one
number. Give all coordinates in `x` and their standard deviations in `sigma_x`.
There is no response vector. The result is as for `odr_fit`, with `dof = n - p`.

### `odr_fixed`

**In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.

```r
odr_fixed(model, deriv, x, y, sigma_x, sigma_y, beta,
          fixed = numeric(0), lower = numeric(0), upper = numeric(0),
          options = NULL, m = 1, q = 1)
```

Keeps parameters with flag 1 in `fixed` at their start values; flag 0 means free.
`lower` and `upper` bound the parameters. Each optional vector is empty or has
`p` entries. Infinite bounds are permitted, NaN is not. The result is as for
`odr_fit`; its covariance has zero rows and columns for fixed parameters, and
its degrees of freedom count only free parameters.

### `odr_fit_model`

```r
odr_fit_model(model, x, y, sigma_x, sigma_y, beta, options = NULL)
```

Uses a built-in model, with no R callbacks. Codes are 0 for a line, 1 for a
polynomial (one to six coefficients in ascending power order), 2 for `a * exp(b * x)`,
3 for `a * x^b`, and 4 for an implicit circle. For the circle, `x` has two
coordinates per point, `beta` is centre x, centre y, radius, and `y` and `sigma_y`
are `numeric(0)`. Other models have one coordinate and one response per point.
The result is the same list as `odr_fit`.

### `odr_work_len`

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need.

```r
odr_work_len(n, p, m, q)
```

Returns the work vector length of the C API. The R fits allocate this memory
automatically; callers do not need to pass a work vector.

For all fits, invalid dimensions, inconsistent array lengths, invalid measurement
errors or singular covariance give an R error starting with `status`. A callback
that fails or returns the wrong shape gives `status -2`. Use `tryCatch` to handle
these errors. Fits support 1 to 32 parameters and 1 to 8 coordinates and responses.
Start near the solution: a curved model can have several local minima.

```r
odr_line <- function(x, beta) beta[1] + beta[2] * x[1]
odr_slopes <- function(x, beta) list(g = c(1, x[1]), xd = beta[2])
fit <- odr_fit(odr_line, odr_slopes, 1:4, c(2.1, 3.9, 6.1, 8),
               rep(0.1, 4), rep(0.1, 4), c(0, 1))
round(fit$beta, 3)
```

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

## Technical notes

The package allocates the work vectors for the C library and copies the start parameters before fitting.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
