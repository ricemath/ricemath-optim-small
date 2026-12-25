#' Small optimisation and curve fitting routines
#'
#' Every function calls the C library of ricemath-optim-small, in double precision.
#' A call that the library rejects stops with an R error whose message starts with
#' `status N`; wrap the call in `tryCatch()` to go on. Matrices are passed and
#' returned as vectors in row order (row 1 first).
#'
#' @name ricemathoptimsmall
NULL

#' Version of the C library
#' @return A string.
#' @export
optim_version <- function() .Call(C_version)

#' Default tolerances and limits
#'
#' @param xtol_abs,xtol_rel,ftol_abs,ftol_rel,gtol Tolerances. The defaults come from the library.
#' @param max_iter,max_evals Limits on the number of iterations and function calls.
#' @return A numeric vector of 7 values to pass as `options`.
#' @export
optim_options <- function(xtol_abs = NULL, xtol_rel = NULL, ftol_abs = NULL, ftol_rel = NULL,
                          gtol = NULL, max_iter = NULL, max_evals = NULL) {
  o <- .Call(C_options_default)
  given <- list(xtol_abs, xtol_rel, ftol_abs, ftol_rel, gtol, max_iter, max_evals)
  for (i in seq_along(given)) if (!is.null(given[[i]])) o[i] <- as.numeric(given[[i]])
  o
}

opts <- function(options) if (is.null(options)) .Call(C_options_default) else as.numeric(options)

#' Lowest point of a function of one variable
#'
#' @param f A function of one number that returns one number.
#' @param a,b The two ends of the interval to search.
#' @param options A vector from [optim_options()], or NULL for the defaults.
#' @return A list: x, value, lo, hi, iterations, evaluations, stop.
#' @name scalar_min
NULL

#' @rdname scalar_min
#' @export
golden <- function(f, a, b, options = NULL) .Call(C_scalar, 0L, f, a, b, opts(options), environment())

#' @rdname scalar_min
#' @export
brent_min <- function(f, a, b, options = NULL) .Call(C_scalar, 1L, f, a, b, opts(options), environment())

#' Three points that surround a lowest point
#'
#' @inheritParams scalar_min
#' @return A list: a, b, c, fa, fb, fc, evaluations.
#' @export
bracket_min <- function(f, a, b, options = NULL) .Call(C_bracket, f, a, b, opts(options), environment())

#' Lowest point of a function of several variables
#'
#' @param f A function of a numeric vector that returns one number.
#' @param x The start point.
#' @param lower,upper The bounds of each variable (bounded versions).
#' @param options A vector from [optim_options()], or NULL for the defaults.
#' @return A list: x, value, iterations, evaluations, jacobians, stop.
#' @name multi_min
NULL

#' @rdname multi_min
#' @export
nelder_mead <- function(f, x, options = NULL) .Call(C_simplex, 0L, f, x, NULL, NULL, opts(options), environment())

#' @rdname multi_min
#' @export
powell <- function(f, x, options = NULL) .Call(C_simplex, 1L, f, x, NULL, NULL, opts(options), environment())

#' @rdname multi_min
#' @export
nelder_mead_bounded <- function(f, x, lower, upper, options = NULL) {
  .Call(C_simplex, 0L, f, x, as.numeric(lower), as.numeric(upper), opts(options), environment())
}

#' @rdname multi_min
#' @export
powell_bounded <- function(f, x, lower, upper, options = NULL) {
  .Call(C_simplex, 1L, f, x, as.numeric(lower), as.numeric(upper), opts(options), environment())
}

#' Minimum of a smooth function with BFGS and L-BFGS
#'
#' Set `gtol` in `options` (see [optim_options()]): the default 0 is not useful.
#'
#' @param f For `bfgs` and `lbfgs`: a function of the point that returns the value, with the
#'   slopes in the attribute `gradient`. For `bfgs_fd`: a function that returns the value only.
#' @param x The start point.
#' @param history The number of past steps that `lbfgs` keeps (at least 1).
#' @param options A vector from [optim_options()], or NULL for the defaults.
#' @return A list: x, value, iterations, evaluations, jacobians, stop.
#' @name smooth_min
NULL

#' @rdname smooth_min
#' @export
bfgs <- function(f, x, options = NULL) .Call(C_bfgs, 0L, f, x, 0, opts(options), environment())

#' @rdname smooth_min
#' @export
bfgs_fd <- function(f, x, options = NULL) .Call(C_bfgs, 1L, f, x, 0, opts(options), environment())

#' @rdname smooth_min
#' @export
lbfgs <- function(f, x, history, options = NULL) .Call(C_bfgs, 2L, f, x, history, opts(options), environment())

#' Least squares fit by Levenberg and Marquardt
#'
#' @param residual A function of the parameter vector that returns the m residuals.
#' @param jacobian A function of the parameter vector that returns the m by n matrix of slopes.
#' @param x The start parameters.
#' @param m The number of residuals.
#' @param weights One weight for each residual.
#' @param loss The code of the robust loss.
#' @param f_scale The scale of the robust loss.
#' @param options A vector from [optim_options()], or NULL for the defaults.
#' @return A list: x, value, iterations, evaluations, jacobians, stop.
#' @name lm_fit
NULL

#' @rdname lm_fit
#' @export
levenberg_marquardt <- function(residual, jacobian, x, m, options = NULL) {
  .Call(C_lm, 0L, residual, jacobian, NULL, 0, 0, x, m, opts(options), environment())
}

#' @rdname lm_fit
#' @export
levenberg_marquardt_fd <- function(residual, x, m, options = NULL) {
  .Call(C_lm, 1L, residual, NULL, NULL, 0, 0, x, m, opts(options), environment())
}

#' @rdname lm_fit
#' @export
levenberg_marquardt_weighted <- function(residual, jacobian, weights, x, m, options = NULL) {
  .Call(C_lm, 2L, residual, jacobian, as.numeric(weights), 0, 0, x, m, opts(options), environment())
}

#' @rdname lm_fit
#' @export
levenberg_marquardt_robust <- function(residual, jacobian, loss, f_scale, x, m, options = NULL) {
  .Call(C_lm, 3L, residual, jacobian, NULL, loss, f_scale, x, m, opts(options), environment())
}

#' Slopes and curvature by finite differences
#'
#' @param f A function of a numeric vector (a number for `derivative_richardson`).
#' @param x The point.
#' @param residual A function of a vector that returns a vector (`jacobian_fd`).
#' @param r0 The value of `residual` at `x`.
#' @return A list with the result and `evaluations`.
#' @name finite_differences
NULL

#' @rdname finite_differences
#' @export
gradient_fd <- function(f, x) .Call(C_gradient, 0L, f, x, environment())

#' @rdname finite_differences
#' @export
gradient_richardson <- function(f, x) .Call(C_gradient, 1L, f, x, environment())

#' @rdname finite_differences
#' @export
derivative_richardson <- function(f, x) .Call(C_derivative, f, x, environment())

#' @rdname finite_differences
#' @export
hessian_fd <- function(f, x) .Call(C_hessian, f, x, environment())

#' @rdname finite_differences
#' @export
jacobian_fd <- function(residual, x, r0) .Call(C_jacobian, residual, x, r0, environment())

#' Cholesky factor and its uses
#'
#' @param a A symmetric matrix as a vector in row order.
#' @param l A Cholesky factor from `cholesky_factor`, as a vector in row order.
#' @param n The number of rows of the matrix.
#' @param b The right side of the equations.
#' @param v The vector of the update.
#' @return A vector, or one number for `cholesky_logdet`.
#' @name cholesky
NULL

#' @rdname cholesky
#' @export
cholesky_factor <- function(a, n) .Call(C_matrix, 0L, a, n, NULL)

#' @rdname cholesky
#' @export
cholesky_solve <- function(l, n, b) .Call(C_matrix, 6L, l, n, b)

#' @rdname cholesky
#' @export
cholesky_logdet <- function(l, n) .Call(C_matrix, 2L, l, n, NULL)

#' @rdname cholesky
#' @export
cholesky_inverse <- function(l, n) .Call(C_matrix, 1L, l, n, NULL)

#' @rdname cholesky
#' @export
cholesky_rank1_update <- function(l, n, v) .Call(C_matrix, 5L, l, n, v)$value

#' Covariance of fitted parameters
#'
#' @param jac The m by n Jacobian as a vector in row order.
#' @param m,n The number of residuals and of parameters.
#' @param cost The final cost of the fit.
#' @param cov A covariance matrix as a vector in row order.
#' @return The n by n matrix (`covariance`, `covariance_unscaled`, `correlation`) or n numbers
#'   (`standard_errors`), as vectors in row order.
#' @name covariance_tools
NULL

#' @rdname covariance_tools
#' @export
covariance <- function(jac, m, n, cost) .Call(C_covariance, jac, m, n, cost, 1L)

#' @rdname covariance_tools
#' @export
covariance_unscaled <- function(jac, m, n) .Call(C_covariance, jac, m, n, 0, 0L)

#' @rdname covariance_tools
#' @export
standard_errors <- function(cov, n) .Call(C_matrix, 3L, cov, n, NULL)

#' @rdname covariance_tools
#' @export
correlation <- function(cov, n) .Call(C_matrix, 4L, cov, n, NULL)
