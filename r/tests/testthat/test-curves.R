# Given the calibration curve reference file of tests/data, when each row is replayed in place,
# then the results agree with the tolerances of the Rust test.

path <- file.path("..", "..", "..", "tests", "data", "calibration_curves.tsv")
skip_if_not(file.exists(path), "repository checkout required")
lines <- Filter(function(l) !startsWith(l, "#") && nzchar(l), readLines(path))

rows <- function(kind) {
  out <- list()
  for (l in lines) {
    cell <- strsplit(l, "\t", fixed = TRUE)[[1]]
    if (cell[1] != kind) next
    cols <- lapply(cell[3:9], function(s) if (is.na(s) || !nzchar(s)) numeric(0) else as.numeric(strsplit(s, ",")[[1]]))
    out[[length(out) + 1]] <- c(list(curve = switch(cell[2], logistic4 = 0L, logistic5 = 1L, 2L)), cols)
  }
  out
}

near <- function(got, want, rel, floor = 0) expect_lte(abs(got - want), rel * abs(want) + floor)

test_that("value and gradient agree", {
  r <- rows("value")
  expect_length(r, 24)
  for (w in r) {
    e <- w[[7]]
    g <- curve_gradient(w$curve, w[[1]], w[[2]])
    near(curve_value(w$curve, w[[1]], w[[2]]), e[1], 1e-13, 1e-14)
    near(g$value, e[1], 1e-13, 1e-14)
    for (i in seq_along(g$gradient)) near(g$gradient[i], e[i + 1], 1e-11, 1e-13 * max(abs(e[-1])))
  }
})

test_that("inverse, half response and uncertainty agree", {
  for (w in rows("inverse")) near(curve_inverse(w$curve, w[[1]], w[[3]]), w[[7]][1], 1e-9)
  for (w in rows("value_u")) {
    u <- curve_value_u(w$curve, w[[1]], w[[5]], w[[2]])
    near(u$value, w[[7]][1], 1e-13, 1e-14)
    near(u$sd, w[[7]][2], 1e-9, 1e-14)
  }
  for (w in rows("inverse_u")) {
    u <- curve_inverse_u(w$curve, w[[1]], w[[5]], w[[3]], w[[6]])
    near(u$value, w[[7]][1], 1e-9)
    near(u$sd, w[[7]][2], 1e-7)
  }
  for (w in rows("half")) near(curve_half_response(w$curve, w[[1]]), w[[7]][1], 1e-10)
  for (w in rows("half_u")) {
    u <- curve_half_response_u(w$curve, w[[1]], w[[5]])
    near(u$value, w[[7]][1], 1e-10)
    near(u$sd, w[[7]][2], 1e-7)
  }
})

test_that("a fit to exact data finds the parameters", {
  for (w in rows("fit_exact")) {
    p0 <- curve_start(w$curve, w[[2]], w[[3]])
    fit <- curve_fit(w$curve, w[[2]], w[[3]], w[[4]], p0,
                     optim_options(xtol_abs = 1e-13, xtol_rel = 1e-13))
    for (i in seq_along(fit$x)) near(fit$x[i], w[[7]][i], 1e-6, 1e-6)
  }
})

test_that("a wrong curve number stops with a status error", {
  expect_error(curve_value(9L, c(0.05, 1.3, 0.9, 3.2), 1), "status")
})
