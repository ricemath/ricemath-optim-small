# Given the generated ODR cases, when R bindings run, then minima and corrections replay.
odr_case <- function(name) {
  path <- Sys.getenv("RICEMATH_ODR_DATA", file.path("..", "..", "..", "tests", "data", "odr.tsv"))
  skip_if_not(file.exists(path), "tests/data/odr.tsv is not here")
  rows <- read.delim(path, comment.char = "#", stringsAsFactors = FALSE)
  result <- list()
  for (base in c("york", name)) {
    for (i in which(rows$case == base)) result[[rows$field[i]]] <- as.numeric(strsplit(rows$values[i], ",")[[1]])
  }
  result
}
odr_line <- function(x, beta) beta[1] + beta[2] * x[1]
odr_slopes <- function(x, beta) list(g = c(1, x[1]), xd = beta[2])
odr_tight <- function() optim_options(xtol_abs = 1e-14, xtol_rel = 1e-14, ftol_abs = 0, ftol_rel = 1e-15)
odr_check <- function(r, f, tolerance = 1e-7) {
  expect_equal(r$beta, f$beta, tolerance = tolerance)
  expect_equal(r$s, f$s, tolerance = tolerance)
  expect_equal(r$scale, r$s / r$dof)
  expect_true(all(is.finite(r$cov)))
  expect_length(r$cov, length(f$beta)^2)
  expect_length(r$delta, length(f$x))
}

test_that("ODR analytic, finite difference, covariance and built-in fits replay York", {
  f <- odr_case("york")
  a <- list(x = f$x, y = f$y, sigma_x = f$sx, sigma_y = f$sy, beta = f$start, options = odr_tight())
  r <- do.call(odr_fit, c(list(model = odr_line, deriv = odr_slopes), a))
  odr_check(r, f)
  expect_equal(r$delta, f$delta, tolerance = 1e-6)
  expect_equal(r$dof, f$n - length(f$beta))
  odr_check(do.call(odr_fit_fd, c(list(model = odr_line), a)), f, 1e-6)
  cov <- as.vector(rbind(f$sx^2, 0, 0, f$sy^2))
  ac <- a[setdiff(names(a), c("sigma_x", "sigma_y"))]
  rc <- do.call(odr_fit_cov, c(list(model = odr_line, deriv = odr_slopes, err_cov = cov), ac))
  odr_check(rc, f)
  expect_equal(rc$cov, r$cov, tolerance = 1e-7)
  odr_check(do.call(odr_fit_model, c(list(model = 0), a)), f)
  n <- f$n
  p <- length(f$beta)
  expect_equal(odr_work_len(n, p, 1, 1), n + 2 * p^2 + 4 * p + 1 + 2 + 3 + 2 * p + 3 + 2)
  expect_identical(a$beta, f$start)
  expect_identical(a$x, f$x)
})

test_that("ODR fixed parameters and active bounds replay their references", {
  f <- odr_case("york_fixed")
  r <- odr_fixed(odr_line, odr_slopes, f$x, f$y, f$sx, f$sy, f$start,
                 fixed = f$fixed, options = odr_tight())
  odr_check(r, f)
  expect_equal(r$beta[1], f$start[1])
  expect_equal(r$cov[1:3], c(0, 0, 0))
  expect_equal(r$dof, f$n - 1)
  f <- odr_case("york_bound")
  r <- odr_fixed(odr_line, odr_slopes, f$x, f$y, f$sx, f$sy, f$start,
                 upper = f$upper, options = odr_tight())
  odr_check(r, f)
  expect_equal(r$beta[2], f$upper[2])
})

test_that("ODR implicit circle replays a multidimensional reference", {
  f <- odr_case("circle")
  model <- function(x, b) (x[1] - b[1])^2 + (x[2] - b[2])^2 - b[3]^2
  deriv <- function(x, b) list(g = c(-2 * (x - b[1:2]), -2 * b[3]), xd = 2 * (x - b[1:2]))
  r <- odr_fit_implicit(model, deriv, f$x, f$sx, f$start, m = f$m, options = odr_tight())
  odr_check(r, f, 1e-6)
  expect_equal(r$dof, f$n - length(f$beta))
  odr_check(odr_fit_model(4, f$x, numeric(0), f$sx, numeric(0), f$start, odr_tight()), f, 1e-6)
})

test_that("ODR rejects invalid inputs and callback failures without ending R", {
  f <- odr_case("york")
  run <- function(model = odr_line, deriv = odr_slopes, ...) {
    odr_fit(model, deriv, f$x, f$y, f$sx, f$sy, f$start, ...)
  }
  expect_error(run(model = 1), "status -1")
  expect_error(run(model = function(x, b) stop("failed")), "status -2")
  expect_error(run(model = function(x, b) numeric(0)), "status -2")
  expect_error(run(deriv = function(x, b) list(g = 1, xd = 1)), "status -2")
  expect_error(run(deriv = function(x, b) stop("failed")), "status -2")
  expect_error(run(options = c(1, 2)), "status -1")
  expect_error(run(m = 0), "status -1")
  expect_error(run(m = 1.5), "status -1")
  expect_error(odr_work_len(-1, 2, 1, 1), "status -1")
  expect_error(odr_fit_fd(odr_line, f$x, f$y[-1], f$sx, f$sy, f$start), "status")
  expect_error(odr_fit_cov(odr_line, odr_slopes, f$x, f$y, 1, f$start), "status")
  expect_error(odr_fixed(odr_line, odr_slopes, f$x, f$y, f$sx, f$sy, f$start, fixed = NA), "status -1")
  expect_error(odr_fixed(odr_line, odr_slopes, f$x, f$y, f$sx, f$sy, f$start, fixed = c(1, 0, 0)), "status")
  expect_error(odr_fit_model(99, f$x, f$y, f$sx, f$sy, f$start), "status")
  expect_equal(optim_version(), optim_version())
})

# Given correlated multi-response data, when flattened slopes cross C, then row order is preserved.
test_that("ODR full covariance replays two correlated responses", {
  f <- odr_case("two_response")
  model <- function(x, b) c(b[1] + b[2] * x[1], b[1] + b[3] * x[1]^2)
  deriv <- function(x, b) list(g = c(1, x[1], 0, 1, 0, x[1]^2),
                               xd = c(b[2], 2 * b[3] * x[1]))
  r <- odr_fit_cov(model, deriv, f$x, f$y, f$cov, f$start,
                   options = odr_tight(), m = f$m, q = f$q)
  odr_check(r, f)
  expect_equal(r$delta, f$delta, tolerance = 1e-6)
  expect_equal(r$dof, f$n * f$q - length(f$beta))
})

# Given the exponential reference, when its built-in model runs, then the fit replays.
test_that("ODR built-in exponential replays the reference", {
  f <- odr_case("expo")
  odr_check(odr_fit_model(2, f$x, f$y, f$sx, f$sy, f$start, odr_tight()), f)
})
