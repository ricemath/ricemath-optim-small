# Given the examples of r/README.md, when they run in order in one new environment,
# then each one runs without an error. Installation commands (sh blocks) and call sketches
# (blocks that only show how a function is called) are left out. A missing page fails the test.

test_that("the examples of the README page run in order", {
  page <- file.path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")
  if (!file.exists(page)) return(invisible(FALSE))
  lines <- readLines(page, warn = FALSE)

  starts <- which(lines == "```r")
  blocks <- lapply(starts, function(s) {
    close <- which(lines[-seq_len(s)] == "```")[1]
    if (is.na(close)) return(NULL)
    lines[seq_len(close - 1) + s]
  })
  blocks <- Filter(Negate(is.null), blocks)
  expect_gte(length(blocks), 3)

  # A call sketch has no assignment and no comment, and passes a name that is not bound yet.
  is_sketch <- function(code, env) {
    exprs <- tryCatch(parse(text = code, keep.source = FALSE), error = function(e) NULL)
    if (is.null(exprs)) return(TRUE)
    if (grepl("<-", code, fixed = TRUE) || grepl("#", code, fixed = TRUE)) return(FALSE)
    for (e in as.list(exprs)) {
      if (!is.call(e) || identical(e[[1]], as.name("library"))) next
      for (a in as.list(e)[-1]) {
        if (is.name(a) && !exists(as.character(a), envir = env)) return(TRUE)
      }
    }
    FALSE
  }

  env <- new.env(parent = globalenv())
  ran <- 0
  for (i in seq_along(blocks)) {
    code <- paste(blocks[[i]], collapse = "\n")
    if (is_sketch(code, env)) next
    exprs <- parse(text = code, keep.source = FALSE)
    for (e in as.list(exprs)) {
      err <- tryCatch({ eval(e, envir = env); NULL }, error = function(err) conditionMessage(err))
      if (!is.null(err)) fail(paste0("README example ", i, " stopped: ", err))
    }
    ran <- ran + 1
  }
  expect_gte(ran, 3)
})
