# Given a known problem, when a function is called, then the result agrees with the exact answer.

test_that("version and default options come from the C library", {
  expect_match(optim_version(), "^[0-9]+\\.[0-9]+")
  expect_length(optim_options(), 7)
  expect_equal(optim_options(max_iter = 5)[6], 5)
})

test_that("one-variable searches find the lowest point", {
  f <- function(x) (x - 2)^2
  expect_equal(golden(f, 0, 5)$x, 2, tolerance = 1e-5)
  expect_equal(brent_min(f, 0, 5)$x, 2, tolerance = 1e-6)
  b <- bracket_min(f, 0, 1)
  expect_true(b$fb <= b$fa && b$fb <= b$fc)
})

test_that("searches in several variables find the lowest point", {
  f <- function(x) (x[1] - 1)^2 + (x[2] + 2)^2
  expect_equal(nelder_mead(f, c(0, 0))$x, c(1, -2), tolerance = 1e-3)
  expect_equal(powell(f, c(0, 0))$x, c(1, -2), tolerance = 1e-4)
  lo <- c(-5, -1)
  hi <- c(5, 5)
  expect_equal(nelder_mead_bounded(f, c(0, 0), lo, hi)$x, c(1, -1), tolerance = 1e-3)
  expect_equal(powell_bounded(f, c(0, 0), lo, hi)$x, c(1, -1), tolerance = 1e-3)
})

test_that("least squares fits a line", {
  t <- 0:5
  y <- c(1.1, 1.9, 3.2, 4.8, 7.1, 9.9)
  res <- function(p) p[1] + t * p[2] + t^2 * p[3] - y
  jac <- function(p) cbind(1, t, t^2)
  want <- unname(coef(lm(y ~ t + I(t^2))))
  expect_equal(levenberg_marquardt(res, jac, c(0, 0, 0), 6)$x, want, tolerance = 1e-5)
  expect_equal(levenberg_marquardt_fd(res, c(0, 0, 0), 6)$x, want, tolerance = 1e-4)
  w <- levenberg_marquardt_weighted(res, jac, rep(1, 6), c(0, 0, 0), 6)
  expect_equal(w$x, want, tolerance = 1e-5)
  fit <- levenberg_marquardt(res, jac, c(0, 0, 0), 6)
  j <- as.vector(t(jac(fit$x)))
  cov <- covariance(j, 6, 3, fit$value)
  expect_equal(length(cov), 9)
  unscaled <- covariance_unscaled(j, 6, 3)
  expect_equal(unscaled, as.vector(t(solve(crossprod(jac(fit$x))))), tolerance = 1e-6)
  expect_length(standard_errors(cov, 3), 3)
  expect_equal(diag(matrix(correlation(cov, 3), 3)), c(1, 1, 1), tolerance = 1e-9)
})

test_that("derivatives agree with calculus", {
  f <- function(x) x[1]^2 + 3 * x[2]
  expect_equal(gradient_fd(f, c(1, 1))$gradient, c(2, 3), tolerance = 1e-4)
  expect_equal(gradient_richardson(f, c(1, 1))$gradient, c(2, 3), tolerance = 1e-8)
  expect_equal(derivative_richardson(function(x) x^3, 2)$value, 12, tolerance = 1e-8)
  expect_equal(hessian_fd(f, c(1, 1))$hessian, c(2, 0, 0, 0), tolerance = 1e-3)
  r <- function(p) c(p[1] * 2, p[1] + p[2])
  j <- jacobian_fd(r, c(1, 1), r(c(1, 1)))$jacobian
  expect_equal(j, c(2, 0, 1, 1), tolerance = 1e-5)
})

test_that("Cholesky routines agree with base R", {
  a <- matrix(c(4, 2, 2, 3), 2)
  l <- cholesky_factor(as.vector(t(a)), 2)
  lower <- matrix(l, 2, byrow = TRUE)
  lower[upper.tri(lower)] <- 0
  expect_equal(lower %*% t(lower), a)
  expect_equal(cholesky_solve(l, 2, c(1, 2)), as.vector(solve(a, c(1, 2))))
  expect_equal(cholesky_logdet(l, 2), log(det(a)))
  expect_equal(cholesky_inverse(l, 2), as.vector(solve(a)))
  up <- cholesky_rank1_update(l, 2, c(1, 1))
  lu <- matrix(up, 2, byrow = TRUE)
  lu[upper.tri(lu)] <- 0
  expect_equal(lu %*% t(lu), a + tcrossprod(c(1, 1)))
})

test_that("input the library rejects gives an R error and the process goes on", {
  f <- function(x) x^2
  expect_error(golden(f, 5, 0, NULL), "^status")
  expect_error(cholesky_factor(c(1, 2, 3), 2), "status")
  expect_error(cholesky_factor(c(-1, 0, 0, 1), 2), "status")
  expect_error(nelder_mead(function(x) sum(x^2), numeric(0)), "status")
  expect_error(golden(function(x) stop("no"), 0, 1), "status -2")
  expect_error(golden(function(x) "a", 0, 1), "status -2")
  expect_error(golden(1, 0, 1), "status -1")
  expect_error(golden(f, 0, 1, c(1, 2)), "status -1")
  expect_error(cholesky_factor("a", 2), "status -1")
  expect_equal(optim_version(), optim_version())
})
