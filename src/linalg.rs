//! The Cholesky factorization of a symmetric positive definite matrix, and the solve with it.
//!
//! Replay and property tests are in `tests/linalg.rs`.
//!
//! Method signatures (kept exactly; the spec file holds the formula, the input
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
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use core::cmp::Ordering;

use crate::error::{check_result, invalid};
use crate::{Error, Float};

/// Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.
///
/// Factors a symmetric positive definite matrix as `A = L L^T` in place.
///
/// The matrix is row-major, with `n >= 1` and at least `n * n` elements. Only the
/// lower triangle is read and overwritten. Columns and dot products proceed in
/// increasing order; each pivot uses the `Float` square root through `libm`.
/// The upper triangle and elements beyond the matrix remain unchanged.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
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
/// # How it fits
///
/// Call [`cholesky_solve`](fn@crate::cholesky_solve) after it, once for each right-hand side. [`levenberg_marquardt`](fn@crate::levenberg_marquardt) and [`covariance`](fn@crate::covariance) use it inside. The method is the [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition).
///
/// # References
///
/// - How it works: `docs/methods/linalg.md#cholesky_factor`.
/// - Golub, G. H. and Van Loan, C. F., Matrix Computations; locator: missing; see-also; not read.
/// - Status: complete.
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

/// Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.
///
/// Solves `L L^T x = b`, replacing the first `n` elements of `b` with `x`.
///
/// Supply the row-major lower factor from [`cholesky_factor`], with `n >= 1`,
/// at least `n * n` elements in `l`, and at least `n` elements in `b`.
/// Forward substitution precedes backward substitution. Each dot product visits
/// terms in increasing index order. Only the lower triangle of `l` is read;
/// elements of `b` beyond `n` remain unchanged. Pivots are assumed valid.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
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
/// # How it fits
///
/// Call it after [`cholesky_factor`](fn@crate::cholesky_factor). [`levenberg_marquardt`](fn@crate::levenberg_marquardt) and [`covariance`](fn@crate::covariance) use it inside. The method is [forward and back substitution](https://en.wikipedia.org/wiki/Triangular_matrix#Forward_and_back_substitution).
///
/// # References
///
/// - How it works: `docs/methods/linalg.md#cholesky_solve`.
/// - Golub, G. H. and Van Loan, C. F., Matrix Computations; locator: missing; see-also; not read.
/// - Status: complete.
///
/// # See also
///
/// [`cholesky_factor`] produces the required lower factor;
/// [`covariance`](fn@crate::covariance) assembles a scaled inverse by repeated solves.
pub fn cholesky_solve<T: Float>(l: &[T], n: usize, b: &mut [T]) -> Result<(), Error<T>> {
    check_factor(l, n)?;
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
    check_result("b", b)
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

/// Returns `2 * sum ln(l_ii)` in increasing diagonal order.
/// For `f32`, each pivot logarithm is evaluated by libm in f64 and rounded to T;
/// the sum and final multiplication use caller-type arithmetic in `f32`.
/// Use a dimensionless matrix, or normalize it to reference units before taking its logarithm.
///
/// # Usage
/// Pass a row-major lower Cholesky factor with positive pivots; the result is dimensionless.
/// # Errors
/// Returns `InvalidInput` for zero `n`, short `l`, size overflow or a nonpositive/NaN pivot.
/// # Examples
/// ```
/// assert_eq!(ricemath_optim_small::linalg::cholesky_logdet(&[1.0_f64], 1)?, 0.0);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
/// # References
///
/// - How it works: `docs/methods/linalg.md#cholesky_logdet`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
/// [`cholesky_factor`], [`cholesky_inverse`].
pub fn cholesky_logdet<T: Float>(l: &[T], n: usize) -> Result<T, Error<T>> {
    check_factor(l, n)?;
    let mut sum = T::ZERO;
    for (i, row) in l.chunks_exact(n).take(n).enumerate() {
        let d = row.get(i).ok_or_else(|| invalid("l", "missing pivot"))?;
        sum = sum + T::from_f64(libm::log(d.to_f64()));
    }
    Ok(T::TWO * sum)
}
/// Writes the row-major inverse of `L L^T` to the first `n * n` entries of `out`.
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Output units are reciprocal original matrix units.
///
/// # Usage
/// Supply a lower Cholesky factor and output space; column j solves against unit vector j.
/// # Errors
/// Returns `InvalidInput` for invalid dimensions, pivots or short `out`, before writing output.
/// # Examples
/// ```
/// let mut out = [0.0_f64];
/// ricemath_optim_small::linalg::cholesky_inverse(&[2.0], 1, &mut out)?;
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
/// # References
///
/// - How it works: `docs/methods/linalg.md#cholesky_inverse`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
/// [`cholesky_solve`], [`cholesky_logdet`].
pub fn cholesky_inverse<T: Float>(l: &[T], n: usize, out: &mut [T]) -> Result<(), Error<T>> {
    check_factor(l, n)?;
    check_matrix::<T>(out.len(), n, "out")?;
    for (j, row) in out.chunks_exact_mut(n).take(n).enumerate() {
        row.fill(T::ZERO);
        *row.get_mut(j).ok_or_else(|| invalid("out", "pivot"))? = T::ONE;
        cholesky_solve(l, n, row)?;
    }
    for i in 0..n {
        for j in 0..i {
            out.swap(i * n + j, j * n + i);
        }
    }
    check_result("out", out.get(..n * n).unwrap_or_default())
}
/// Updates the lower factor in place to factor `L L^T + v v^T`, overwriting `v`.
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
/// Supply a lower Cholesky factor and finite vector in factor units; upper entries stay unchanged.
/// # Errors
/// Returns `InvalidInput` for invalid dimensions or pivots, or short/nonfinite `v`, before mutation.
/// # Examples
/// ```
/// let mut l = [3.0_f64];
/// ricemath_optim_small::linalg::cholesky_rank1_update(&mut l, 1, &mut [4.0])?;
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
/// # References
///
/// - How it works: `docs/methods/linalg.md#cholesky_rank1_update`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
/// [`cholesky_factor`], [`cholesky_inverse`].
pub fn cholesky_rank1_update<T: Float>(l: &mut [T], n: usize, v: &mut [T]) -> Result<(), Error<T>> {
    check_factor(l, n)?;
    if v.len() < n || v.iter().take(n).any(|x| !x.is_finite()) {
        return Err(invalid("v", "must have n finite elements"));
    }
    for k in 0..n {
        let vk = *v.get(k).ok_or_else(|| invalid("v", "missing value"))?;
        if vk == T::ZERO {
            continue;
        }
        let pivot = l.get_mut(k * n + k).ok_or_else(|| invalid("l", "pivot"))?;
        let r = T::from_f64(libm::hypot(pivot.to_f64(), vk.to_f64()));
        let c = r / *pivot;
        let s = vk / *pivot;
        *pivot = r;
        for (row, vi) in l
            .chunks_exact_mut(n)
            .take(n)
            .skip(k + 1)
            .zip(v.iter_mut().skip(k + 1))
        {
            let value = row.get_mut(k).ok_or_else(|| invalid("l", "column"))?;
            *value = (*value + s * *vi) / c;
            *vi = c * *vi - s * *value;
        }
    }
    check_result("l", l.get(..n * n).unwrap_or_default())
}
fn check_factor<T: Float>(l: &[T], n: usize) -> Result<(), Error<T>> {
    check_matrix::<T>(l.len(), n, "l")?;
    if l.chunks_exact(n).take(n).enumerate().any(|(i, row)| {
        row.get(i)
            .is_none_or(|d| d.partial_cmp(&T::ZERO) != Some(Ordering::Greater) || !d.is_finite())
            || row.iter().take(i).any(|v| !v.is_finite())
    }) {
        return Err(invalid("l", "pivots must be positive and finite"));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/linalg.rs"]
mod forms;
pub use forms::*;
