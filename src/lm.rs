//! The Levenberg-Marquardt method for nonlinear least squares, with a caller Jacobian or a
//! forward-difference Jacobian.
//!
//! Status: planned. Row `LEVENBERG-MARQUARDT` writes this module and its test file
//! `tests/lm.rs`, and sets `status: implemented` in `spec/lm.yaml`. Nothing else is in this file
//! yet. It uses `crate::linalg::{cholesky_factor, cholesky_solve}` (row `CHOLESKY-SOLVE`) and
//! `crate::diff::jacobian_fd` (row `FINITE-DIFFERENCES`).
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn levenberg_marquardt<T, R, J>(residual: R, jacobian: J, x: &mut [T], m: usize, options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//!     where T: Float, R: FnMut(&[T], &mut [T]), J: FnMut(&[T], &mut [T])
//! pub fn levenberg_marquardt_fd<T: Float, R: FnMut(&[T], &mut [T])>(residual: R, x: &mut [T], m: usize, options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub const fn lm_work_len(m: usize, n: usize) -> usize
//! ```
//!
//! `residual(x, r)` writes the `m` residuals; `jacobian(x, jac)` writes the `m` by `n`
//! Jacobian row by row. `lm_work_len(m, n) = m n + 2 m + 2 n n + 3 n`: `jac`, `r`, `rn`, `a`,
//! `l`, `g`, `dx`, `xn`. Inputs, in this order: `x` not empty and each value finite (`"x"`),
//! `m >= n` (`"m"`), `options.validate()`, `work.len() >= lm_work_len(m, n)` (`"work"`). On
//! return (also with `IterationLimit`) `x` holds the best point; `value` is the cost
//! `F = HALF * (sum of r_k r_k, rising k)`. `levenberg_marquardt_fd` is the same method with
//! `jacobian_fd(residual, x, r, jac, rn)` as the Jacobian (its `n` evaluations count in
//! `evaluations`). Uses `xtol_abs`, `xtol_rel`, `gtol`, `max_iter`, `max_evals`.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! r = residual(x);  evaluations = 1;  a value not finite: Err(NonFiniteValue { evaluations: 1 })
//! F = cost(r);  jac = J(x);  jacobians = 1
//! a = J^T J (a_ij = sum over k rising of J_ki J_kj, the full matrix);  g = J^T r (same sum order)
//! mu = 1e-3 * max_i a_ii;  nu = 2
//! loop:
//!     max_i |g_i| <= gtol: return value F, stop Gradient
//!     iterations >= max_iter or evaluations >= max_evals: Err(IterationLimit { x: NaN, value: F, .. })
//!     iterations += 1
//!     l = a;  l_ii = l_ii + mu;  cholesky_factor(l) fails: mu = mu nu;  nu = 2 nu;  next loop
//!     dx = -g;  cholesky_solve(l, dx)
//!     max_i |dx_i| <= options.x_tolerance(max_i |x_i|): return value F, stop SmallStep
//!     xn = x + dx;  rn = residual(xn);  evaluations += 1
//!     Fn = cost(rn) (+inf when a value of rn is not finite)
//!     pred = HALF * (sum over i rising of dx_i (mu dx_i - g_i));  rho = (F - Fn) / pred
//!     Fn finite and rho > 0:
//!         x = xn;  r = rn;  F = Fn;  jac = J(x);  jacobians += 1;  a, g as above
//!         t = 2 rho - 1;  mu = mu max(1/3, 1 - t t t);  nu = 2
//!     else:  mu = mu nu;  nu = 2 nu
//! ```
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Fixture rows: `levenberg_marquardt` and `levenberg_marquardt_fd` (`extra` = `m`; index
//! `0..n`: the components of `x`, index `n`: the cost).
