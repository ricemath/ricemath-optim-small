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

# Least squares with non-negative or bounded unknowns. `a` is an m by n R matrix; it crosses
# the C boundary as a flat row-major vector. Each result has x and residual_norm first, as SciPy nnls.
.nnls_flat <- function(a) {
  if (!is.matrix(a) || !is.numeric(a)) stop("status -1: a must be a numeric matrix")
  as.vector(t(a))
}
nnls <- function(a, b) .Call(C_nnls, 0L, .nnls_flat(a), nrow(a), ncol(a), b, NULL, NULL)
nnls_weighted <- function(a, b, sigma) .Call(C_nnls, 1L, .nnls_flat(a), nrow(a), ncol(a), b, sigma, NULL)
bounded_least_squares <- function(a, b, lower, upper) .Call(C_nnls, 2L, .nnls_flat(a), nrow(a), ncol(a), b, lower, upper)
nnls_with_sum_constraint <- function(a, b, total) .Call(C_nnls, 3L, .nnls_flat(a), nrow(a), ncol(a), b, total, NULL)
nnls_covariance <- function(a, x, residual_norm) {
  n <- ncol(a)
  matrix(.Call(C_nnls_cov, .nnls_flat(a), nrow(a), n, x, residual_norm), n, n, byrow = TRUE)
}
nnls_work_len <- function(m, n) .Call(C_nnls_work_len, m, n)
#' Calibration curves
#'
#' A curve is a number: `0` for the four parameter logistic curve (parameters `a`, `d`, `c`, `b`:
#' response at zero, response at infinity, mid point, slope), `1` for the five parameter logistic
#' curve (the same four and an asymmetry `g`) and `2` for the Michaelis-Menten curve (`vmax`, `km`).
#' Use [curve_logistic4()], [curve_logistic5()] or [curve_michaelis_menten()] for the numbers. A wrong
#' curve number, a wrong vector length or a response outside the range of the curve stops with an
#' R error that starts with `status N`.
#'
#' @param curve The curve number.
#' @param p The parameters of the curve.
#' @param x The concentration, or the vector of concentrations of the readings.
#' @param y The response, or the vector of responses of the readings.
#' @param weights Weights of the readings; `numeric(0)` for equal weights.
#' @param p0 The start parameters of a fit.
#' @param cost The cost of the fit, from `curve_fit()`.
#' @param cov The covariance of the parameters, as a vector in row order.
#' @param sigma_y The standard uncertainty of the response.
#' @param m The number of readings.
#' @param options A vector from [optim_options()], or NULL for the defaults.
#' @return `curve_value()`, `curve_inverse()` and `curve_half_response()` return one number.
#'   `curve_gradient()` returns a list `value`, `gradient`. `curve_start()` returns the start
#'   parameters. `curve_fit()` returns the list of [nelder_mead()] with the fitted parameters in `x`.
#'   `curve_covariance()` returns the covariance as a vector. The `_u` functions return a list
#'   `value`, `sd`. `curve_work_len()` returns a count.
#' @examples
#' p <- c(0.05, 1.3, 0.9, 3.2)
#' curve_value(curve_logistic4(), p, 1.5)
#' @name curves
NULL

#' @rdname curves
#' @export
curve_logistic4 <- function() 0L
#' @rdname curves
#' @export
curve_logistic5 <- function() 1L
#' @rdname curves
#' @export
curve_michaelis_menten <- function() 2L
#' @rdname curves
#' @export
curve_work_len <- function(curve, m) .Call(C_curve, 10L, curve, m, NULL, NULL, NULL, NULL)
#' @rdname curves
#' @export
curve_value <- function(curve, p, x) .Call(C_curve, 0L, curve, p, x, NULL, NULL, NULL)
#' @rdname curves
#' @export
curve_gradient <- function(curve, p, x) .Call(C_curve, 1L, curve, p, x, NULL, NULL, NULL)
#' @rdname curves
#' @export
curve_start <- function(curve, x, y) .Call(C_curve, 2L, curve, x, y, NULL, NULL, NULL)
#' @rdname curves
#' @export
curve_fit <- function(curve, x, y, weights = numeric(0), p0, options = NULL)
  .Call(C_curve, 3L, curve, x, y, weights, p0, opts(options))
#' @rdname curves
#' @export
curve_covariance <- function(curve, x, weights = numeric(0), p, cost)
  .Call(C_curve, 4L, curve, x, weights, p, cost, NULL)
#' @rdname curves
#' @export
curve_value_u <- function(curve, p, cov, x) .Call(C_curve, 5L, curve, p, cov, x, NULL, NULL)
#' @rdname curves
#' @export
curve_inverse <- function(curve, p, y) .Call(C_curve, 6L, curve, p, y, NULL, NULL, NULL)
#' @rdname curves
#' @export
curve_inverse_u <- function(curve, p, cov, y, sigma_y)
  .Call(C_curve, 7L, curve, p, cov, y, sigma_y, NULL)
#' @rdname curves
#' @export
curve_half_response <- function(curve, p) .Call(C_curve, 8L, curve, p, NULL, NULL, NULL, NULL)
#' @rdname curves
#' @export
curve_half_response_u <- function(curve, p, cov) .Call(C_curve, 9L, curve, p, cov, NULL, NULL, NULL)

# Fits with measurement errors in both axes. Arrays and callback slopes use row order.
.odr_call <- function(kind, model, deriv, x, y, sigma_x, sigma_y, beta,
                      options, m, q, err_cov = numeric(0), fixed = numeric(0),
                      lower = numeric(0), upper = numeric(0)) {
  .Call(C_odr, as.integer(kind), list(model, deriv, x, y, sigma_x, sigma_y,
        beta, opts(options), m, q, err_cov, fixed, lower, upper), environment())
}

#' Fit a model with errors in both axes
#' @param model A function of x and beta returning q model values.
#' @param deriv A function of x and beta returning list(g, xd), the row-order
#'   derivatives with respect to beta (q by p) and x (q by m).
#' @param x,y,sigma_x,sigma_y Data and standard deviations in row order.
#' @param beta Start parameters; the input vector is not changed.
#' @param options Tolerances from optim_options(), or NULL.
#' @param m,q Number of x coordinates and responses per point.
#' @return A list with beta, delta, cov, s, scale, dof, iterations, evaluations, stop.
#' @export
odr_fit <- function(model, deriv, x, y, sigma_x, sigma_y, beta, options = NULL, m = 1, q = 1)
  .odr_call(0L, model, deriv, x, y, sigma_x, sigma_y, beta, options, m, q)

#' Fit with a full measurement covariance for each point
#' @param err_cov Covariance blocks of side m + q, x first, in row order.
#' @inheritParams odr_fit
#' @export
odr_fit_cov <- function(model, deriv, x, y, err_cov, beta, options = NULL, m = 1, q = 1)
  .odr_call(1L, model, deriv, x, y, numeric(0), numeric(0), beta, options, m, q, err_cov)

#' Fit with slopes computed by finite differences
#' @inheritParams odr_fit
#' @export
odr_fit_fd <- function(model, x, y, sigma_x, sigma_y, beta, options = NULL, m = 1, q = 1)
  .odr_call(2L, model, NULL, x, y, sigma_x, sigma_y, beta, options, m, q)

#' Fit the implicit equation model(x, beta) = 0
#' @inheritParams odr_fit
#' @export
odr_fit_implicit <- function(model, deriv, x, sigma_x, beta, options = NULL, m = 2)
  .odr_call(3L, model, deriv, x, numeric(0), sigma_x, numeric(0), beta, options, m, 1)

#' Fit with fixed parameters and bounds
#' @param fixed Optional vector of p flags, 1 for a fixed parameter, 0 for a free one.
#' @param lower,upper Optional vectors of p bounds.
#' @inheritParams odr_fit
#' @export
odr_fixed <- function(model, deriv, x, y, sigma_x, sigma_y, beta,
                      fixed = numeric(0), lower = numeric(0), upper = numeric(0),
                      options = NULL, m = 1, q = 1)
  .odr_call(4L, model, deriv, x, y, sigma_x, sigma_y, beta, options, m, q,
            fixed = fixed, lower = lower, upper = upper)

#' Fit a built-in model, without R callbacks
#' @param model Code: 0 line, 1 polynomial, 2 exponential, 3 power law, 4 implicit circle.
#' @inheritParams odr_fit
#' @export
odr_fit_model <- function(model, x, y, sigma_x, sigma_y, beta, options = NULL)
  .odr_call(5L, model, NULL, x, y, sigma_x, sigma_y, beta, options, 1, 1)

#' Work vector length for an ODR fit (the package allocates it automatically)
#' @param n,p,m,q Number of points, parameters, x coordinates and responses.
#' @export
odr_work_len <- function(n, p, m, q) .Call(C_odr_work_len, n, p, m, q)
