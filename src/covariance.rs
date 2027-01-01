//! The covariance of the parameters of a least-squares fit: `s^2 (J^T J)^-1`.
//!
//! Replay and property tests are in `tests/covariance.rs`.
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
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use crate::error::{check_result, invalid};
use crate::linalg::{cholesky_factor, cholesky_solve};
use crate::{Error, Float};

/// Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.
///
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
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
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
/// # How it fits
///
/// Call it after [`levenberg_marquardt`](fn@crate::levenberg_marquardt) or [`levenberg_marquardt_fd`](fn@crate::levenberg_marquardt_fd). Get the Jacobian at the fitted values from your own formulas or from [`jacobian_fd`](fn@crate::jacobian_fd). It uses [`cholesky_factor`](fn@crate::cholesky_factor) and [`cholesky_solve`](fn@crate::cholesky_solve). The result is a [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix).
///
/// # References
///
/// - How it works: `docs/methods/covariance.md#covariance`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`levenberg_marquardt`](crate::levenberg_marquardt) fits with a supplied Jacobian;
/// [`jacobian_fd`](crate::jacobian_fd) estimates a solution Jacobian;
/// [`cholesky_factor`] factors the normal matrix.
pub fn covariance<T: Float>(
    jac: &[T],
    m: usize,
    n: usize,
    cost: T,
    cov: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
    let size = check_inputs(jac.len(), m, n, Some(cost), cov.len(), work.len())?;
    let s2 = (cost + cost) / T::from_len(m - n);
    scaled_covariance(jac, m, n, s2, size, cov, work)
}

/// Computes the unscaled covariance `(J^T J)^-1` (that is, `s^2 = 1`).
///
/// Use it for a weighted fit with known standard deviations (`absolute_sigma`).
/// Supply a row-major `m` by `n` Jacobian with `n >= 1` and `m >= n`, at least
/// `m * n` Jacobian entries, at least `n * n` output entries and at least
/// `n * n + n` work entries. Inputs are checked in that order. The steps are
/// those of [`covariance`] with `s^2 = 1`; no allocation occurs.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Entry (i, j) has parameter i units times parameter j units divided by squared residual units.
/// For unit residual variance, these are covariance units.
///
/// # Usage
///
/// Use when the residual standard deviations are known, so `s^2` is 1; supply a row-major `m` by `n` Jacobian, `m >= n`, with `cov.len() >= n * n` and `work.len() >= n * n + n`. A zero Jacobian column makes `J^T J` singular.
///
/// # Errors
///
/// Returns `InvalidInput` for an invalid dimension or short slice before
/// changing the buffers. Returns `NotPositiveDefinite` if `J^T J` is not
/// positive definite in the arithmetic of the type.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::covariance::covariance_unscaled;
/// let mut cov = [0.0_f64];
/// let mut work = [0.0; 2];
/// covariance_unscaled(&[1.0, 1.0, 1.0, 1.0], 4, 1, &mut cov, &mut work)?;
/// assert!((cov[0] - 0.25).abs() < 1e-15);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/covariance.md#covariance_unscaled`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`covariance`] scales the same matrix by `s^2`; [`standard_errors`] and [`correlation`] summarise the result.
pub fn covariance_unscaled<T: Float>(
    jac: &[T],
    m: usize,
    n: usize,
    cov: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
    let size = check_inputs(jac.len(), m, n, None, cov.len(), work.len())?;
    scaled_covariance(jac, m, n, T::ONE, size, cov, work)
}

/// Computes the standard errors `se_i = sqrt(cov_ii)` of a covariance matrix.
///
/// `cov` is the row-major `n` by `n` matrix and `se` receives `n` values.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use after [`covariance_unscaled`] or [`covariance`]; supply the row-major `n` by `n` matrix and `n` output slots. Units are those of each parameter.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"cov"` for a short `cov`, or a negative or
/// non-finite diagonal entry; with name `"se"` for a short `se`. `se` is
/// unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::covariance::standard_errors;
/// let mut se = [0.0_f64; 2];
/// standard_errors(&[4.0, 1.0, 1.0, 9.0], 2, &mut se)?;
/// assert_eq!(se, [2.0, 3.0]);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/covariance.md#standard_errors`.
/// - Kind: definition; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`correlation`] gives the correlation matrix; [`covariance`] gives the matrix.
pub fn standard_errors<T: Float>(cov: &[T], n: usize, se: &mut [T]) -> Result<(), Error<T>> {
    let size = square_size(cov.len(), n)?;
    check_finite_input(cov, size)?;
    if se.len() < n {
        return Err(invalid("se", "must have at least n elements"));
    }
    for (i, row) in cov.chunks_exact(n).take(n).enumerate() {
        let d = *row.get(i).ok_or_else(|| invalid("cov", "missing column"))?;
        if !d.is_finite() || d < T::ZERO {
            return Err(invalid("cov", "diagonal must be finite and nonnegative"));
        }
    }
    for (i, (row, out)) in cov.chunks_exact(n).zip(se.iter_mut()).enumerate() {
        let d = *row.get(i).ok_or_else(|| invalid("cov", "missing column"))?;
        *out = d.sqrt();
    }
    Ok(())
}

/// Computes the correlation matrix `cov_ij / sqrt(cov_ii cov_jj)`, with diagonal 1.
///
/// If the diagonal product overflows or underflows the normal range, the
/// denominator is computed as `sqrt(cov_ii) * sqrt(cov_jj)` in the caller's type.
///
/// `cov` is the row-major `n` by `n` matrix and `corr` receives `n * n` values.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use after [`covariance_unscaled`] or [`covariance`]; supply the row-major `n` by `n` matrix and `n * n` output slots. Output units are dimensionless.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"cov"` for a short `cov` or a diagonal
/// entry that is not finite and positive; with name `"corr"` for a short
/// `corr`. `corr` is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::covariance::correlation;
/// let mut corr = [0.0_f64; 4];
/// correlation(&[4.0, 3.0, 3.0, 9.0], 2, &mut corr)?;
/// assert_eq!(corr, [1.0, 0.5, 0.5, 1.0]);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/covariance.md#correlation`.
/// - Kind: definition; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`standard_errors`] gives the square roots of the diagonal; [`covariance`] gives the matrix.
pub fn correlation<T: Float>(cov: &[T], n: usize, corr: &mut [T]) -> Result<(), Error<T>> {
    let size = square_size(cov.len(), n)?;
    check_finite_input(cov, size)?;
    if corr.len() < size {
        return Err(invalid("corr", "must have at least n * n elements"));
    }
    for (i, row) in cov.chunks_exact(n).take(n).enumerate() {
        let d = *row.get(i).ok_or_else(|| invalid("cov", "missing column"))?;
        if !d.is_finite() || d <= T::ZERO {
            return Err(invalid("cov", "diagonal must be finite and positive"));
        }
    }
    for (i, (cov_row, corr_row)) in cov
        .chunks_exact(n)
        .zip(corr.chunks_exact_mut(n))
        .enumerate()
    {
        let di = *cov_row
            .get(i)
            .ok_or_else(|| invalid("cov", "missing column"))?;
        for (j, (&c, out)) in cov_row.iter().zip(corr_row.iter_mut()).enumerate() {
            let dj = cov
                .chunks_exact(n)
                .nth(j)
                .and_then(|r| r.get(j))
                .copied()
                .ok_or_else(|| invalid("cov", "missing column"))?;
            *out = if i == j {
                T::ONE
            } else {
                let product = di * dj;
                let denominator = if product.is_finite() && product >= T::MIN_POSITIVE {
                    product.sqrt()
                } else {
                    // Taking roots first keeps the geometric mean in the diagonal range.
                    di.sqrt() * dj.sqrt()
                };
                c / denominator
            };
        }
    }
    Ok(())
}

fn check_finite_input<T: Float>(cov: &[T], size: usize) -> Result<(), Error<T>> {
    if cov.iter().take(size).all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("cov", "must be finite"))
    }
}

fn square_size<T: Float>(len: usize, n: usize) -> Result<usize, Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    let size = n
        .checked_mul(n)
        .ok_or_else(|| invalid("cov", "matrix size overflow"))?;
    if len < size {
        return Err(invalid("cov", "must have at least n * n elements"));
    }
    Ok(size)
}

fn scaled_covariance<T: Float>(
    jac: &[T],
    m: usize,
    n: usize,
    s2: T,
    size: usize,
    cov: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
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
    check_result("cov", cov.get(..size).unwrap_or_default())
}

fn check_inputs<T: Float>(
    jac_len: usize,
    m: usize,
    n: usize,
    cost: Option<T>,
    cov_len: usize,
    work_len: usize,
) -> Result<usize, Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    if m < n || (cost.is_some() && m == n) {
        return Err(invalid("m", "must exceed n"));
    }
    let jac_size = m
        .checked_mul(n)
        .ok_or_else(|| invalid("jac", "matrix size overflow"))?;
    if jac_len < jac_size {
        return Err(invalid("jac", "must have at least m * n elements"));
    }
    if let Some(c) = cost {
        if !c.is_finite() || c < T::ZERO {
            return Err(invalid("cost", "must be finite and nonnegative"));
        }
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

#[rustfmt::skip]
#[path = "generated/covariance.rs"]
mod forms;
pub use forms::*;
