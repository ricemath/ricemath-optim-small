UDF(cholesky_factor, CHOLESKY_FACTOR, factor, "Factors a positive definite matrix; square-root matrix units; upper entries preserved.")
UDF(cholesky_solve, CHOLESKY_SOLVE, solve, "Solves L L^T x=b; right-hand-side units divided by matrix units.")
UDF(cholesky_logdet, CHOLESKY_LOGDET, logdet, "Twice the sum of logarithms of lower-factor pivots; dimensionless.")
UDF(cholesky_inverse, CHOLESKY_INVERSE, inverse, "Inverse of L L^T, row by row; reciprocal matrix units; out supplies output space.")
