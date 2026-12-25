# Method: covariance

J is the m by n Jacobian of the residuals at the solution, row-major. cost = F = (1/2) sum r_k^2. m > n.

## covariance

Starting equations: r(x* + d) = r* + J d (linearization) and r* has independent errors with variance s^2 in the residual units. The estimate error is d = -(J^T J)^-1 J^T e, with e the error vector. Then cov(d) = (J^T J)^-1 J^T (s^2 I) J (J^T J)^-1 = s^2 (J^T J)^-1. The residual variance is estimated by s^2 = sum r^2 / (m - n) = 2 cost / (m - n); the code computes (cost + cost) / (m - n).
Steps: form A = J^T J (n by n); factor A = L L^T (`cholesky_factor`); for each j solve L L^T c = e_j and store column j of A^-1; multiply by s^2.
Errors: `m > n`, `n >= 1`; `cost` finite and at least 0; `NotPositiveDefinite` when J^T J is not positive definite (columns dependent). Work memory n n + n.

## covariance_unscaled

The same steps with s^2 = 1: the matrix (J^T J)^-1. Use it when the residuals are already scaled by their standard deviations.

## standard_errors

se_i = sqrt(cov_ii), by definition of the standard deviation of parameter i. Each diagonal entry must be finite and at least 0.

## correlation

corr_ij = cov_ij / sqrt(cov_ii cov_jj), diagonal 1, by definition. Each diagonal entry must be finite and positive. When the product cov_ii cov_jj is not finite and normal, the code takes sqrt(cov_ii) * sqrt(cov_jj) instead, to avoid overflow and underflow.
