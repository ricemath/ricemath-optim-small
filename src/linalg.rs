//! The Cholesky factorization of a symmetric positive definite matrix, and the solve with it.
//!
//! Row `CHOLESKY-SOLVE`; replay and property tests are in `tests/linalg.rs`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn cholesky_factor<T: Float>(a: &mut [T], n: usize) -> Result<(), Error<T>>
//! pub fn cholesky_solve<T: Float>(l: &[T], n: usize, b: &mut [T]) -> Result<(), Error<T>>
//! ```
//!
//! `a` holds the matrix row by row (`a[i n + j]`); only the lower triangle (`j <= i`) is read,
//! and `cholesky_factor` overwrites it with `L` (`A = L L^T`). The upper triangle is not
//! changed. Inputs: `n == 0` gives `InvalidInput` `"n"`; `a.len() < n n` gives `"a"`
//! (`cholesky_solve`: `l.len() < n n` gives `"l"`); `b.len() < n` gives `"b"`. Write the loops
//! without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! `chunks_exact_mut(n)`, `split_at_mut`, `get` and iterators.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! cholesky_factor:  for j in 0..n:
//!     s = a[j][j];  for k in 0..j: s = s - a[j][k] a[j][k]
//!     not (s > 0): return Err(NotPositiveDefinite { column: j })
//!     d = sqrt(s);  a[j][j] = d
//!     for i in j+1..n:  s = a[i][j];  for k in 0..j: s = s - a[i][k] a[j][k];  a[i][j] = s / d
//! cholesky_solve (b becomes x):
//!     forward: for i in 0..n:  s = b[i];  for k in 0..i: s = s - l[i][k] b[k];  b[i] = s / l[i][i]
//!     back: for i from n-1 down to 0:  s = b[i];  for k in i+1..n (rising): s = s - l[k][i] b[k];  b[i] = s / l[i][i]
//! ```
//!
//! Fixture rows: `cholesky_solve` (`extra` = `n;a row by row;b`, `index` = component of `x`;
//! the test calls `cholesky_factor` and then `cholesky_solve`), with the error rows
//! `NotPositiveDefinite`, `InvalidInput:n`, `InvalidInput:a` and `InvalidInput:b`.

use core::cmp::Ordering;

use crate::error::invalid;
use crate::{Error, Float};

/// Factors a symmetric positive definite matrix as `A = L L^T` in place.
///
/// The matrix is row-major, with `n >= 1` and at least `n * n` elements. Only the
/// lower triangle is read and overwritten. Columns and dot products proceed in
/// increasing order; each pivot uses the `Float` square root through `libm`.
/// The upper triangle and elements beyond the matrix remain unchanged.
///
/// # Usage
///
/// Use to factor a symmetric positive definite matrix before one or more
/// [`cholesky_solve`] calls. For `n >= 1`, provide at least `n * n` row-major entries.
/// Matrix units are caller-defined; `L` has square-root matrix units.
/// Only the lower triangle describes the input: filling only the upper triangle
/// is a mistake. Singular or indefinite matrices cannot be factored by this method.
///
/// # Errors
///
/// Returns `InvalidInput` for zero `n` or a short `a` (including size overflow).
/// Returns `NotPositiveDefinite` at the first pivot that is not greater than
/// zero, including NaN. Earlier columns may already have been overwritten.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::cholesky_factor;
/// let mut a = [4.0_f64, 2.0, 2.0, 3.0];
/// cholesky_factor(&mut a, 2)?;
/// assert_eq!(a[0], 2.0);
/// assert_eq!(a[2], 1.0);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`cholesky_solve`] solves using the factor;
/// [`covariance`](fn@crate::covariance) computes scaled inverse normal matrices.
pub fn cholesky_factor<T: Float>(a: &mut [T], n: usize) -> Result<(), Error<T>> {
    check_matrix::<T>(a.len(), n, "a")?;
    for j in 0..n {
        let (_, remaining) = a.split_at_mut(j * n);
        let mut rows = remaining.chunks_exact_mut(n);
        let pivot = rows.next().ok_or_else(|| invalid("a", "missing row"))?;
        let mut s = *pivot.get(j).ok_or_else(|| invalid("a", "missing pivot"))?;
        for &v in pivot.iter().take(j) {
            s = s - v * v;
        }
        if s.partial_cmp(&T::ZERO) != Some(Ordering::Greater) {
            return Err(Error::NotPositiveDefinite { column: j });
        }
        let d = s.sqrt();
        *pivot
            .get_mut(j)
            .ok_or_else(|| invalid("a", "missing pivot"))? = d;
        for row in rows.take(n - j - 1) {
            let mut s = *row.get(j).ok_or_else(|| invalid("a", "missing column"))?;
            for (&v, &p) in row.iter().zip(pivot.iter()).take(j) {
                s = s - v * p;
            }
            *row.get_mut(j)
                .ok_or_else(|| invalid("a", "missing column"))? = s / d;
        }
    }
    Ok(())
}

/// Solves `L L^T x = b`, replacing the first `n` elements of `b` with `x`.
///
/// Supply the row-major lower factor from [`cholesky_factor`], with `n >= 1`,
/// at least `n * n` elements in `l`, and at least `n` elements in `b`.
/// Forward substitution precedes backward substitution. Each dot product visits
/// terms in increasing index order. Only the lower triangle of `l` is read;
/// elements of `b` beyond `n` remain unchanged. Pivots are assumed valid.
///
/// # Usage
///
/// Use after [`cholesky_factor`] to solve a symmetric positive definite system;
/// reuse the factor for multiple right-hand sides.
/// For `n >= 1`, supply at least `n * n` row-major entries in `l` and `n` in `b`.
/// If the original matrix has units A and the right-hand side units B, the solution
/// has units B/A. Pass the lower factor, not the original matrix; pivots are
/// assumed valid and are not checked. The right-hand side is overwritten.
///
/// # Errors
///
/// Returns `InvalidInput` for zero `n`, a short `l` (including size overflow),
/// or a short `b`, checked in that order before changing `b`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{cholesky_factor, cholesky_solve};
/// let mut a = [4.0_f64, 2.0, 2.0, 3.0];
/// let mut b = [2.0, 1.0];
/// cholesky_factor(&mut a, 2)?;
/// cholesky_solve(&a, 2, &mut b)?;
/// assert_eq!(b, [0.5, 0.0]);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`cholesky_factor`] produces the required lower factor;
/// [`covariance`](fn@crate::covariance) assembles a scaled inverse by repeated solves.
pub fn cholesky_solve<T: Float>(l: &[T], n: usize, b: &mut [T]) -> Result<(), Error<T>> {
    check_matrix::<T>(l.len(), n, "l")?;
    if b.len() < n {
        return Err(invalid("b", "must have at least n elements"));
    }
    let (b, _) = b.split_at_mut(n);
    for (i, row) in l.chunks_exact(n).take(n).enumerate() {
        let (before, remaining) = b.split_at_mut(i);
        let value = remaining
            .first_mut()
            .ok_or_else(|| invalid("b", "missing value"))?;
        let mut s = *value;
        for (&v, &x) in row.iter().zip(before.iter()) {
            s = s - v * x;
        }
        *value = s / *row.get(i).ok_or_else(|| invalid("l", "missing pivot"))?;
    }
    for (i, row) in l.chunks_exact(n).take(n).enumerate().rev() {
        let (through, after) = b.split_at_mut(i + 1);
        let value = through
            .last_mut()
            .ok_or_else(|| invalid("b", "missing value"))?;
        let mut s = *value;
        for (lower, &x) in l.chunks_exact(n).skip(i + 1).zip(after.iter()) {
            s = s - *lower.get(i).ok_or_else(|| invalid("l", "missing column"))? * x;
        }
        *value = s / *row.get(i).ok_or_else(|| invalid("l", "missing pivot"))?;
    }
    Ok(())
}

fn check_matrix<T>(len: usize, n: usize, name: &'static str) -> Result<(), Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    let size = n
        .checked_mul(n)
        .ok_or_else(|| invalid(name, "matrix size overflow"))?;
    if len < size {
        return Err(invalid(name, "must have at least n * n elements"));
    }
    Ok(())
}
