# optimsmall, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

## What it does

This package lets a PHP program call the optimsmall library: small routines to minimise a function, fit a curve, solve least squares and find uncertainties. It uses the FFI extension of PHP to call the C library of this project. There is no other package to install.

## Install

Install the package with `composer require ricemath/optim-small:0.1.2`. If the registry does not have this version, build it from the source. Do these steps:

1. Copy the `php/` folder of this project to your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-optim-small-capi`. The library file is `target/release/libricemath_optim_small_capi.so` (`.dylib` on macOS, `.dll` on Windows).
3. Add a Composer path repository to your `composer.json`, and require the package `ricemath/optim-small`:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/optim-small": "*"}
}
```

4. Tell the package where the library is. The loader tries, in this order: the environment variable `RICEMATH_OPTIM_SMALL_LIB` (the full path of the library file), then the folder `php/lib/`, then the system search of the operating system. When no place works, the exception lists each place that it tried.

PHP 8.2 or later is needed, with the extension `ffi`.

### ffi.enable and web servers

The command line has `ffi.enable=preload` by default. FFI calls from a script on the command line work. A web server (php-fpm, mod_php) refuses `FFI::cdef` when `ffi.enable` is `preload`. Use one of these:

- Start the command line with `php -d ffi.enable=1 script.php`.
- On a web server, set `ffi.enable=1` in `php.ini`. Use this only when no other person can put PHP code on the server.
- Or use preloading: set `ffi.enable=preload` and `opcache.preload` to a script that loads the package files. This is the safer choice for a web server.

## Example

Find the minimum of `(x - 2)^2` between 0 and 5 with golden-section search.

```php
<?php
declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\OptimSmall\OptimSmall;

$result = OptimSmall::golden(fn (float $x): float => ($x - 2.0) ** 2, 0.0, 5.0, null);
$scalar = $result->get('out');
printf("x = %.4f\n", $scalar['x']);
printf("value = %.6f\n", $scalar['value']);
```

Output:

```text
x = 2.0000
value = 0.000000
```

The callback receives a number, or a list of numbers, and returns a number (or a list, as the function table says). Pass `null` as `$options` for the default options, or an array with some of the option names (`xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol`, `max_iter`, `max_evals`).

## How to read a result

A call returns a `Result`. The method `get('name')` gives one output by its C name. An output is a number, a list of numbers (an array that you gave to the call, changed by the library), or a struct as an array with named entries, for example `x`, `value`, `iterations`, `evaluations` and `stop`.

A pointer argument that the library writes (for example `g`, `cov`, `hess`, `delta`) is a PHP array that you give with the right length, for example `array_fill(0, $n, 0.0)`. The call returns it filled.

## How to read a result with a standard deviation

A fit gives the covariance matrix `cov` (a flat list of `n * n` numbers, row by row). The functions `standardErrors` and `correlation` turn it into the standard deviation of each parameter and into correlations. The `_u` calls (for example `curveValueU`) give a value together with its standard deviation. Each standard deviation has the unit of its value. The `stop` entry of a result is the reason to stop: 0 tolerance, 1 gradient, 2 small step, 3 no progress, 4 unknown.

## How to read an error

A failed call throws `RiceMath\OptimSmall\OptimSmallException`. It has these fields:

- `kind`: an `ErrorKind` (`InvalidInput`, `NonFiniteValue`, `IterationLimit`, `NotPositiveDefinite`, `NullPointer`, `Panic`, `UnknownError`, `Library`).
- `position`: the number of the argument (from 0), or `null`.
- `detail`: an array with `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`. A value that the library did not set is `null`.
- `partial`: for `IterationLimit`, a `Result` with the best point found so far.

```php
try {
    OptimSmall::golden(fn (float $x): float => $x * $x, 5.0, 0.0, null);
} catch (OptimSmallException $e) {
    echo $e->kind->name, ': ', $e->detail['reason'], "\n";
}
```

## Functions

Each function has a `float` form that ends in `F32` (it uses 32-bit numbers). The two forms share one line. Inputs are numbers in the unit of your data. A result has the unit of the matching input: `x` like the argument, `value` like the function value. Counts (`iterations`, `evaluations`) have no unit. A call whose name has `bulk` or `batch` works on a whole column in one call; this version has no such call.

<!-- functions:begin -->
| PHP call (`float` form) | C function | Inputs | Result |
| --- | --- | --- | --- |
| `errorKind` | `rm_optimsmall_error_kind` | `$code` | value |
| `errorKindName` | `rm_optimsmall_error_kind_name` | `$code` | value |
| `version` | `rm_optimsmall_version` | - | value |
| `optionsDefault` / `optionsDefaultF32` | `rm_optimsmall_options_default` / `rm_optimsmall_options_default_f32` | `$out` | value |
| `golden` / `goldenF32` | `rm_optimsmall_golden` / `rm_optimsmall_golden_f32` | `$f`, `$a` (unit of x), `$b` (unit of x), `$options` | `out` |
| `brentMin` / `brentMinF32` | `rm_optimsmall_brent_min` / `rm_optimsmall_brent_min_f32` | `$f`, `$a` (unit of x), `$b` (unit of x), `$options` | `out` |
| `bracketMin` / `bracketMinF32` | `rm_optimsmall_bracket_min` / `rm_optimsmall_bracket_min_f32` | `$f`, `$a` (unit of x), `$b` (unit of x), `$options` | `out` |
| `choleskyFactor` / `choleskyFactorF32` | `rm_optimsmall_cholesky_factor` / `rm_optimsmall_cholesky_factor_f32` | `$a`, `$n` | `a` |
| `choleskySolve` / `choleskySolveF32` | `rm_optimsmall_cholesky_solve` / `rm_optimsmall_cholesky_solve_f32` | `$l`, `$n`, `$b` | `b` |
| `covariance` / `covarianceF32` | `rm_optimsmall_covariance` / `rm_optimsmall_covariance_f32` | `$jac`, `$m`, `$n`, `$cost` (unit of f), `$cov` | `cov` |
| `gradientFd` / `gradientFdF32` | `rm_optimsmall_gradient_fd` / `rm_optimsmall_gradient_fd_f32` | `$f`, `$x`, `$g` | `x`, `g`, `out_evaluations` |
| `jacobianFd` / `jacobianFdF32` | `rm_optimsmall_jacobian_fd` / `rm_optimsmall_jacobian_fd_f32` | `$f`, `$x`, `$r0`, `$jac` | `x`, `jac`, `out_evaluations` |
| `nelderMead` / `nelderMeadF32` | `rm_optimsmall_nelder_mead` / `rm_optimsmall_nelder_mead_f32` | `$f`, `$x`, `$options` | `x`, `out` |
| `powell` / `powellF32` | `rm_optimsmall_powell` / `rm_optimsmall_powell_f32` | `$f`, `$x`, `$options` | `x`, `out` |
| `bfgs` / `bfgsF32` | `rm_optimsmall_bfgs` / `rm_optimsmall_bfgs_f32` | `$f`, `$x`, `$options` | `x`, `out` |
| `bfgsFd` / `bfgsFdF32` | `rm_optimsmall_bfgs_fd` / `rm_optimsmall_bfgs_fd_f32` | `$f`, `$x`, `$options` | `x`, `out` |
| `lbfgs` / `lbfgsF32` | `rm_optimsmall_lbfgs` / `rm_optimsmall_lbfgs_f32` | `$f`, `$x`, `$history`, `$options` | `x`, `out` |
| `levenbergMarquardt` / `levenbergMarquardtF32` | `rm_optimsmall_levenberg_marquardt` / `rm_optimsmall_levenberg_marquardt_f32` | `$residual`, `$jacobian`, `$x`, `$m`, `$options` | `x`, `out` |
| `levenbergMarquardtFd` / `levenbergMarquardtFdF32` | `rm_optimsmall_levenberg_marquardt_fd` / `rm_optimsmall_levenberg_marquardt_fd_f32` | `$residual`, `$x`, `$m`, `$options` | `x`, `out` |
| `nelderMeadWorkLen` | `rm_optimsmall_nelder_mead_work_len` | `$n` | value |
| `powellWorkLen` | `rm_optimsmall_powell_work_len` | `$n` | value |
| `bfgsWorkLen` | `rm_optimsmall_bfgs_work_len` | `$n` | value |
| `bfgsFdWorkLen` | `rm_optimsmall_bfgs_fd_work_len` | `$n` | value |
| `lbfgsWorkLen` | `rm_optimsmall_lbfgs_work_len` | `$n`, `$history` | value |
| `lmWorkLen` | `rm_optimsmall_lm_work_len` | `$m`, `$n` | value |
| `gradientRichardson` / `gradientRichardsonF32` | `rm_optimsmall_gradient_richardson` / `rm_optimsmall_gradient_richardson_f32` | `$f`, `$x`, `$g` | `x`, `g`, `out_evaluations` |
| `derivativeRichardson` / `derivativeRichardsonF32` | `rm_optimsmall_derivative_richardson` / `rm_optimsmall_derivative_richardson_f32` | `$f`, `$x` (unit of x) | `out`, `out_evaluations` |
| `hessianFd` / `hessianFdF32` | `rm_optimsmall_hessian_fd` / `rm_optimsmall_hessian_fd_f32` | `$f`, `$x`, `$hess` | `x`, `hess`, `out_evaluations` |
| `choleskyLogdet` / `choleskyLogdetF32` | `rm_optimsmall_cholesky_logdet` / `rm_optimsmall_cholesky_logdet_f32` | `$l`, `$n` | `out` |
| `choleskyInverse` / `choleskyInverseF32` | `rm_optimsmall_cholesky_inverse` / `rm_optimsmall_cholesky_inverse_f32` | `$l`, `$n`, `$out` | `out` |
| `choleskyRank1Update` / `choleskyRank1UpdateF32` | `rm_optimsmall_cholesky_rank1_update` / `rm_optimsmall_cholesky_rank1_update_f32` | `$l`, `$n`, `$v` | `l`, `v` |
| `covarianceUnscaled` / `covarianceUnscaledF32` | `rm_optimsmall_covariance_unscaled` / `rm_optimsmall_covariance_unscaled_f32` | `$jac`, `$m`, `$n`, `$cov` | `cov` |
| `standardErrors` / `standardErrorsF32` | `rm_optimsmall_standard_errors` / `rm_optimsmall_standard_errors_f32` | `$cov`, `$n`, `$se` | `se` |
| `correlation` / `correlationF32` | `rm_optimsmall_correlation` / `rm_optimsmall_correlation_f32` | `$cov`, `$n`, `$corr` | `corr` |
| `levenbergMarquardtWeighted` / `levenbergMarquardtWeightedF32` | `rm_optimsmall_levenberg_marquardt_weighted` / `rm_optimsmall_levenberg_marquardt_weighted_f32` | `$residual`, `$jacobian`, `$weights`, `$x`, `$m`, `$options` | `x`, `out` |
| `levenbergMarquardtRobust` / `levenbergMarquardtRobustF32` | `rm_optimsmall_levenberg_marquardt_robust` / `rm_optimsmall_levenberg_marquardt_robust_f32` | `$residual`, `$jacobian`, `$loss`, `$f_scale` (as the input), `$x`, `$m`, `$options` | `x`, `out` |
| `nelderMeadBounded` / `nelderMeadBoundedF32` | `rm_optimsmall_nelder_mead_bounded` / `rm_optimsmall_nelder_mead_bounded_f32` | `$f`, `$x`, `$lower`, `$upper`, `$options` | `x`, `out` |
| `powellBounded` / `powellBoundedF32` | `rm_optimsmall_powell_bounded` / `rm_optimsmall_powell_bounded_f32` | `$f`, `$x`, `$lower`, `$upper`, `$options` | `x`, `out` |
| `odrFit` / `odrFitF32` | `rm_optimsmall_odr_fit` / `rm_optimsmall_odr_fit_f32` | `$model`, `$deriv`, `$n`, `$m`, `$q`, `$x`, `$y`, `$sigma_x`, `$sigma_y`, `$beta`, `$delta`, `$cov`, `$options` | `beta`, `delta`, `cov`, `out` |
| `odrFitCov` / `odrFitCovF32` | `rm_optimsmall_odr_fit_cov` / `rm_optimsmall_odr_fit_cov_f32` | `$model`, `$deriv`, `$n`, `$m`, `$q`, `$x`, `$y`, `$err_cov`, `$beta`, `$delta`, `$cov`, `$options` | `beta`, `delta`, `cov`, `out` |
| `odrFitFd` / `odrFitFdF32` | `rm_optimsmall_odr_fit_fd` / `rm_optimsmall_odr_fit_fd_f32` | `$model`, `$n`, `$m`, `$q`, `$x`, `$y`, `$sigma_x`, `$sigma_y`, `$beta`, `$delta`, `$cov`, `$options` | `beta`, `delta`, `cov`, `out` |
| `odrFitImplicit` / `odrFitImplicitF32` | `rm_optimsmall_odr_fit_implicit` / `rm_optimsmall_odr_fit_implicit_f32` | `$model`, `$deriv`, `$n`, `$m`, `$q`, `$x`, `$y`, `$sigma_x`, `$sigma_y`, `$beta`, `$delta`, `$cov`, `$options` | `beta`, `delta`, `cov`, `out` |
| `odrFixed` / `odrFixedF32` | `rm_optimsmall_odr_fixed` / `rm_optimsmall_odr_fixed_f32` | `$model`, `$deriv`, `$n`, `$m`, `$q`, `$x`, `$y`, `$sigma_x`, `$sigma_y`, `$fixed`, `$lower`, `$upper`, `$beta`, `$delta`, `$cov`, `$options` | `beta`, `delta`, `cov`, `out` |
| `odrWorkLen` | `rm_optimsmall_odr_work_len` | `$n`, `$p`, `$m`, `$q` | value |
| `odrFitModel` / `odrFitModelF32` | `rm_optimsmall_odr_fit_model` / `rm_optimsmall_odr_fit_model_f32` | `$model`, `$n`, `$x`, `$y`, `$sigma_x`, `$sigma_y`, `$beta`, `$delta`, `$cov`, `$options` | `beta`, `delta`, `cov`, `out` |
| `curveValue` / `curveValueF32` | `rm_optimsmall_curve_value` / `rm_optimsmall_curve_value_f32` | `$curve`, `$p`, `$x` (unit of x) | `out` |
| `curveGradient` / `curveGradientF32` | `rm_optimsmall_curve_gradient` / `rm_optimsmall_curve_gradient_f32` | `$curve`, `$p`, `$x` (unit of x), `$grad` | `grad`, `out` |
| `curveStart` / `curveStartF32` | `rm_optimsmall_curve_start` / `rm_optimsmall_curve_start_f32` | `$curve`, `$x`, `$y`, `$p` | `p` |
| `curveFit` / `curveFitF32` | `rm_optimsmall_curve_fit` / `rm_optimsmall_curve_fit_f32` | `$curve`, `$x`, `$y`, `$weights`, `$p`, `$options` | `p`, `out` |
| `curveCovariance` / `curveCovarianceF32` | `rm_optimsmall_curve_covariance` / `rm_optimsmall_curve_covariance_f32` | `$curve`, `$x`, `$weights`, `$p`, `$cost` (unit of f), `$cov` | `cov` |
| `curveValueU` / `curveValueUF32` | `rm_optimsmall_curve_value_u` / `rm_optimsmall_curve_value_u_f32` | `$curve`, `$p`, `$cov`, `$x` (unit of x) | `out`, `out_sigma` |
| `curveInverse` / `curveInverseF32` | `rm_optimsmall_curve_inverse` / `rm_optimsmall_curve_inverse_f32` | `$curve`, `$p`, `$y` (as the input) | `out` |
| `curveInverseU` / `curveInverseUF32` | `rm_optimsmall_curve_inverse_u` / `rm_optimsmall_curve_inverse_u_f32` | `$curve`, `$p`, `$cov`, `$y` (as the input), `$sigma_y` (as the input) | `out`, `out_sigma` |
| `curveHalfResponse` / `curveHalfResponseF32` | `rm_optimsmall_curve_half_response` / `rm_optimsmall_curve_half_response_f32` | `$curve`, `$p` | `out` |
| `curveHalfResponseU` / `curveHalfResponseUF32` | `rm_optimsmall_curve_half_response_u` / `rm_optimsmall_curve_half_response_u_f32` | `$curve`, `$p`, `$cov` | `out`, `out_sigma` |
| `curveValueBatch` | `rm_optimsmall_curve_value_batch` | `$curve`, `$p`, `$x`, `$out` | `out` |
| `curveInverseBatch` | `rm_optimsmall_curve_inverse_batch` | `$curve`, `$p`, `$y`, `$out` | `out` |
| `curveWorkLen` | `rm_optimsmall_curve_work_len` | `$curve`, `$m` | value |
| `lmRobustWorkLen` | `rm_optimsmall_lm_robust_work_len` | `$m`, `$n` | value |
| `nnls` / `nnlsF32` | `rm_optimsmall_nnls` / `rm_optimsmall_nnls_f32` | `$a`, `$m`, `$n`, `$b`, `$x` | `x`, `out_residual_norm`, `out_iterations`, `out_free_count` |
| `nnlsWeighted` / `nnlsWeightedF32` | `rm_optimsmall_nnls_weighted` / `rm_optimsmall_nnls_weighted_f32` | `$a`, `$m`, `$n`, `$b`, `$sigma`, `$x` | `x`, `out_residual_norm`, `out_iterations`, `out_free_count` |
| `boundedLeastSquares` / `boundedLeastSquaresF32` | `rm_optimsmall_bounded_least_squares` / `rm_optimsmall_bounded_least_squares_f32` | `$a`, `$m`, `$n`, `$b`, `$lower`, `$upper`, `$x` | `x`, `out_residual_norm`, `out_iterations`, `out_free_count` |
| `nnlsCovariance` / `nnlsCovarianceF32` | `rm_optimsmall_nnls_covariance` / `rm_optimsmall_nnls_covariance_f32` | `$a`, `$m`, `$n`, `$x`, `$residual_norm` (as the input), `$cov` | `cov` |
| `nnlsWithSumConstraint` / `nnlsWithSumConstraintF32` | `rm_optimsmall_nnls_with_sum_constraint` / `rm_optimsmall_nnls_with_sum_constraint_f32` | `$a`, `$m`, `$n`, `$b`, `$total` (as the input), `$x` | `x`, `out_residual_norm`, `out_iterations`, `out_free_count` |
| `nnlsWorkLen` | `rm_optimsmall_nnls_work_len` | `$m`, `$n` | value |
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
