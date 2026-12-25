# Method: bfgs

n is the number of inputs, x the point, g the gradient, work memory is given by the caller.

## bfgs_work_len

n n + 7 n numbers of the float type (the n by n inverse-Hessian estimate and seven vectors).

## bfgs_fd_work_len

n n + 8 n: the same as `bfgs_work_len` plus one vector for the difference gradient.

## lbfgs_work_len

2 m n + 2 m + 6 n for history m: m pairs (s, y) of n numbers, m scalars rho, m scalars for the two-loop recursion, and six vectors.

## bfgs

Minimizes a smooth f with a caller gradient. Steps: H = I; direction p = -H g; strong Wolfe line search (c1 = 1e-4, c2 = 0.9; the step is doubled while it brackets, then cubic interpolation; at most 30 calls of f); s = step, y = g_new - g; on the first update H is scaled by (y^T s) / (y^T y); H_new = (I - rho s y^T) H (I - rho y s^T) + rho s s^T with rho = 1 / (y^T s). Stop on the gradient tolerance gtol or the options; `IterationLimit` at `max_iter`, `max_evals` or a failed line search (x holds the best point). `NonFiniteValue` when the start value or gradient is not finite. Inputs: `x` not empty and finite; `Options::validate`.
Source: the equations come from the text that asked for the function (a web article, not read directly); the constants are from the same text. Gap list.

## bfgs_fd

The same steps with the gradient from `gradient_fd` (central differences, cbrt(eps) steps). Evaluations of those differences count in `max_evals`.

## lbfgs

The same line search, but H g is computed by the two-loop recursion over the last m pairs (s, y): a backward loop with alpha_i = rho_i s_i^T q, then scaling by (y^T s) / (y^T y) of the newest pair, then a forward loop. `history` at least 1.
