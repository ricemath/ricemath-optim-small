# Method: lm

m residuals r(x), n inputs, m >= n. Cost F = (1/2) sum r_k^2. J is the m by n Jacobian, g = J^T r.

## lm_work_len

m n + 2 m + 2 n n + 3 n numbers: the Jacobian, two residual vectors, the n by n matrix and its factor, and three vectors. Definition.

## lm_robust_work_len

lm_work_len(m, n) + 2 m + n numbers for the weights, the scaled residuals and one more vector.

## levenberg_marquardt

Steps: mu0 = 1e-3 max a_ii with A = J^T J. Solve (A + mu I) dx = -g by Cholesky (`cholesky_factor`, `cholesky_solve`). Gain ratio rho = (F - F(x + dx)) / (dx^T (mu dx - g) / 2). When rho > 0 accept the step and set mu = mu max(1/3, 1 - (2 rho - 1)^3), nu = 2; otherwise mu = mu nu and nu = 2 nu. The Jacobian comes from the caller. Stop on the tolerances of the options; `IterationLimit` at `max_iter` or `max_evals` (x holds the best point); `NonFiniteValue` when r(x0) is not finite. Sources: Levenberg (1944), Marquardt (1963) and Madsen et al. (2004); none were read. Gap list.

## levenberg_marquardt_fd

The same steps with J from `jacobian_fd` (forward differences); the evaluations of the differences count in `max_evals`.

## levenberg_marquardt_weighted

Minimizes sum w_k r_k^2 / 2: after every callback, residual k and row k of the Jacobian are multiplied by sqrt(w_k); then the steps of `levenberg_marquardt` apply. Weights finite and nonnegative; a zero weight is allowed; the start residuals must be finite even at zero weight.

## levenberg_marquardt_robust

Cost = sum f_scale^2 rho((r / f_scale)^2) / 2 with rho(z) = z (Linear), 2 (sqrt(1 + z) - 1) (SoftL1), z for z <= 1 and 2 sqrt z - 1 above (Huber), ln(1 + z) (Cauchy), atan z (Arctan). Weights are rho'(z) (iteratively reweighted steps of the LM method); `Linear` calls `levenberg_marquardt`. `f_scale` finite and above 0. Stop on the relative change of x and of the cost.
