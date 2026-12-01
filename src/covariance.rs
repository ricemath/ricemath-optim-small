//! The covariance of the parameters of a least-squares fit: `s^2 (J^T J)^-1`.
//!
//! Status: planned. Row `PARAMETER-COVARIANCE` writes this module and its test file
//! `tests/covariance.rs`, and sets `status: implemented` in `spec/covariance.yaml`. Nothing
//! else is in this file yet. It uses `crate::linalg::{cholesky_factor, cholesky_solve}` (row
//! `CHOLESKY-SOLVE`).
//!
//! Item to write (keep the signature exactly; the spec file holds the formula, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn covariance<T: Float>(jac: &[T], m: usize, n: usize, cost: T, cov: &mut [T], work: &mut [T]) -> Result<(), Error<T>>
//! ```
//!
//! `jac` is the `m` by `n` Jacobian at the solution, row by row; `cost` is the value of
//! `levenberg_marquardt` (half the sum of squares). `cov` receives the `n` by `n` matrix row
//! by row. Inputs, in this order: `n >= 1` (`"n"`), `m > n` (`"m"`), `jac.len() >= m n`
//! (`"jac"`), `cost` finite and at least 0 (`"cost"`), `cov.len() >= n n` (`"cov"`),
//! `work.len() >= n n + n` (`"work"`). A matrix `J^T J` that is not positive definite gives
//! `Err(NotPositiveDefinite { column })` from `cholesky_factor`.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! a (work, n n) = J^T J (a_ij = sum over k rising of J_ki J_kj, the full matrix);  cholesky_factor(a)
//! s2 = (cost + cost) / T::from_len(m - n)
//! for j in 0..n:  b (work, n) = e_j;  cholesky_solve(a, b);  for i: cov[i n + j] = s2 b_i
//! ```
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Fixture rows: `covariance` (`extra` = `m;n;jac row by row;cost`, index: the row-major entry
//! of `cov`), with six input error rows.
