//! The covariance of the parameters of a least-squares fit: `s^2 (J^T J)^-1`.
//!
//! Row `PARAMETER-COVARIANCE`; replay and property tests are in `tests/covariance.rs`.
//! Uses `crate::linalg::{cholesky_factor, cholesky_solve}`.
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

use crate::error::invalid;
use crate::linalg::{cholesky_factor, cholesky_solve};
use crate::{Error, Float};

/// Computes `s^2 (J^T J)^-1`, where `s^2 = 2 cost / (m - n)`.
///
/// Supply a row-major `m` by `n` Jacobian at the solution and the cost (half
/// the residual sum of squares). Requires `n >= 1`, `m > n`, at least `m * n`
/// Jacobian entries, a finite nonnegative cost, at least `n * n` output entries,
/// and at least `n * n + n` work entries. Inputs are checked in that order.
/// The full normal matrix is accumulated in increasing residual order, then
/// factored by Cholesky. One solve per column gives the row-major covariance.
/// Only the required prefixes of `jac`, `cov` and `work` are used; no allocation
/// occurs. Work contents are overwritten.
///
/// # Usage
///
/// Use after a least-squares fit to estimate parameter covariance; use
/// [`levenberg_marquardt`](crate::levenberg_marquardt) to obtain the fit first.
/// Supply a row-major `m` by `n` solution Jacobian, with `n >= 1`, `m > n`,
/// `jac.len() >= m * n`, `cov.len() >= n * n`, and `work.len() >= n * n + n`.
/// `cost` must be finite and nonnegative: pass half the residual sum of squares,
/// not the full sum. Jacobian units are residual units per parameter unit;
/// output entry `(i, j)` has units of parameter `i` times parameter `j`.
/// A zero Jacobian column makes the normal matrix singular.
///
/// # Errors
///
/// Returns `InvalidInput` for an invalid dimension, short slice (including size
/// overflow), or invalid cost before changing the buffers. Returns
/// `NotPositiveDefinite` with the first failed Cholesky pivot if `J^T J` is not
/// positive definite in the arithmetic of the type.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::covariance;
/// let mut cov = [0.0_f64];
/// let mut work = [0.0; 2];
/// covariance(&[1.0, 1.0, 1.0], 3, 1, 1.0, &mut cov, &mut work)?;
/// assert!((cov[0] - 1.0 / 3.0).abs() < 1e-15);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`levenberg_marquardt`](crate::levenberg_marquardt) fits with a supplied Jacobian;
/// [`jacobian_fd`](crate::jacobian_fd) estimates a solution Jacobian;
/// [`cholesky_factor`](crate::cholesky_factor) factors the normal matrix.
pub fn covariance<T: Float>(
    jac: &[T],
    m: usize,
    n: usize,
    cost: T,
    cov: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
    let size = check_inputs(jac.len(), m, n, cost, cov.len(), work.len())?;
    let (a, tail) = work.split_at_mut(size);
    let (b, _) = tail.split_at_mut(n);
    for (i, row) in a.chunks_exact_mut(n).enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            let mut sum = T::ZERO;
            for residual in jac.chunks_exact(n).take(m) {
                let left = *residual
                    .get(i)
                    .ok_or_else(|| invalid("jac", "missing column"))?;
                let right = *residual
                    .get(j)
                    .ok_or_else(|| invalid("jac", "missing column"))?;
                sum = sum + left * right;
            }
            *entry = sum;
        }
    }
    cholesky_factor(a, n)?;
    let s2 = (cost + cost) / T::from_len(m - n);
    for j in 0..n {
        for (i, value) in b.iter_mut().enumerate() {
            *value = if i == j { T::ONE } else { T::ZERO };
        }
        cholesky_solve(a, n, b)?;
        for (row, &value) in cov.chunks_exact_mut(n).take(n).zip(b.iter()) {
            *row.get_mut(j)
                .ok_or_else(|| invalid("cov", "missing column"))? = s2 * value;
        }
    }
    Ok(())
}

fn check_inputs<T: Float>(
    jac_len: usize,
    m: usize,
    n: usize,
    cost: T,
    cov_len: usize,
    work_len: usize,
) -> Result<usize, Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    if m <= n {
        return Err(invalid("m", "must exceed n"));
    }
    let jac_size = m
        .checked_mul(n)
        .ok_or_else(|| invalid("jac", "matrix size overflow"))?;
    if jac_len < jac_size {
        return Err(invalid("jac", "must have at least m * n elements"));
    }
    if !cost.is_finite() || cost < T::ZERO {
        return Err(invalid("cost", "must be finite and nonnegative"));
    }
    let size = n
        .checked_mul(n)
        .ok_or_else(|| invalid("cov", "matrix size overflow"))?;
    if cov_len < size {
        return Err(invalid("cov", "must have at least n * n elements"));
    }
    let work_size = size
        .checked_add(n)
        .ok_or_else(|| invalid("work", "work size overflow"))?;
    if work_len < work_size {
        return Err(invalid("work", "must have at least n * n + n elements"));
    }
    Ok(size)
}
