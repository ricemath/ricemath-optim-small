//! Finite-difference derivatives: the central-difference gradient and the forward-difference
//! Jacobian.
//!
//! Row `FINITE-DIFFERENCES`; validation is in `tests/diff.rs` and `spec/diff.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn gradient_fd<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &mut [T], g: &mut [T]) -> Result<u32, Error<T>>
//! pub fn jacobian_fd<T: Float, F: FnMut(&[T], &mut [T])>(f: F, x: &mut [T], r0: &[T], jac: &mut [T], work: &mut [T]) -> Result<u32, Error<T>>
//! ```
//!
//! Both return the number of evaluations (`2 n` and `n`) and leave `x` unchanged (each
//! component is put back to its bits). `jac` is row-major: `jac[k n + j] = d r_k / d x_j`, `m =
//! r0.len()` rows. Inputs, in this order: `x` not empty and each value finite (`"x"`);
//! `gradient_fd`: `g.len() >= n` (`"g"`); `jacobian_fd`: `r0` not empty (`"r0"`),
//! `jac.len() >= m n` (`"jac"`), `work.len() >= m` (`"work"`). A value of `f` that is not
//! finite gives `Err(NonFiniteValue { evaluations })`.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! gradient_fd:  h0 = cbrt(EPSILON);  for j in 0..n:
//!     xj = x[j];  h = h0 |xj|;  h == 0: h = h0
//!     xp = xj + h;  xm = xj - h;  x[j] = xp: fp = f(x);  x[j] = xm: fm = f(x);  x[j] = xj
//!     g[j] = (fp - fm) / (xp - xm)
//! jacobian_fd:  h0 = sqrt(EPSILON);  for j in 0..n:
//!     xj = x[j];  h = h0 |xj|;  h == 0: h = h0
//!     x[j] = xj + h;  h = x[j] - xj  (the step that the float sum made);  f(x, work);  x[j] = xj
//!     for k in 0..m: jac[k n + j] = (work[k] - r0[k]) / h
//! ```
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Fixture rows: `gradient_fd` (index: the component of `g`) and `jacobian_fd` (index: the
//! row-major entry of `jac`; the test computes `r0` with the problem's residual function).

use crate::error::invalid;
use crate::{Error, Float};

fn check_x<T: Float>(x: &[T]) -> Result<(), Error<T>> {
    if x.is_empty() || x.iter().any(|v| !v.is_finite()) {
        return Err(invalid("x", "must be nonempty and finite"));
    }
    Ok(())
}

fn set<T: Float>(x: &mut [T], j: usize, value: T) {
    if let Some(slot) = x.get_mut(j) {
        *slot = value;
    }
}

/// Computes a central-difference gradient with step `cbrt(EPSILON) * abs(x[j])`,
/// using `cbrt(EPSILON)` when the step is zero. Returns `2 * x.len()` evaluations.
/// The original bits of `x` are restored before returning, including on errors.
/// `x` must be nonempty and finite; `g` must hold at least `x.len()` entries.
/// Extra entries of `g` are unchanged.
///
/// # Usage
///
/// Use to estimate derivatives of a scalar objective; use [`jacobian_fd`] for
/// vector residuals. `x` must be finite and nonempty, with `g.len() >= x.len()`.
/// Coordinates and objective values use caller units; `g[j]` has objective units
/// per unit of coordinate `j`. Keep scales consistent when interpreting derivatives.
/// The callback must be defined at both perturbed points, including near zero;
/// it must not assume that samples remain inside a constrained domain.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `x`, then for a short `g`.
/// Returns [`Error::NonFiniteValue`] if either sampled function value is not finite.
///
/// # Examples
/// ```
/// use ricemath_optim_small::gradient_fd;
/// let mut x = [2.0_f64];
/// let mut g = [0.0];
/// assert_eq!(gradient_fd(|v| v[0] * v[0], &mut x, &mut g)?, 2);
/// assert!((g[0] - 4.0).abs() < 1e-9);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`jacobian_fd`] differentiates vector residuals with forward differences;
/// [`levenberg_marquardt_fd`](crate::levenberg_marquardt_fd) fits residuals directly.
pub fn gradient_fd<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    x: &mut [T],
    g: &mut [T],
) -> Result<u32, Error<T>> {
    check_x(x)?;
    if g.len() < x.len() {
        return Err(invalid("g", "must hold at least x.len() entries"));
    }
    let h0 = T::EPSILON.cbrt();
    let mut evaluations = 0_u32;
    for (j, gj) in g.iter_mut().take(x.len()).enumerate() {
        let Some(&xj) = x.get(j) else { continue };
        let mut h = h0 * xj.abs();
        if h == T::ZERO {
            h = h0;
        }
        let xp = xj + h;
        let xm = xj - h;
        set(x, j, xp);
        let fp = f(x);
        set(x, j, xm);
        let fm = f(x);
        set(x, j, xj);
        evaluations = evaluations.saturating_add(2);
        if !fp.is_finite() || !fm.is_finite() {
            return Err(Error::NonFiniteValue { evaluations });
        }
        *gj = (fp - fm) / (xp - xm);
    }
    Ok(evaluations)
}

/// Computes a row-major forward-difference Jacobian using the supplied residuals `r0`.
/// The step is `sqrt(EPSILON) * abs(x[j])` (or `sqrt(EPSILON)` at zero), adjusted
/// to the actual floating-point increment. Returns `x.len()` evaluations.
/// The original bits of `x` are restored before returning, including on errors.
/// `x` must be nonempty and finite, `r0` nonempty, `jac` at least `r0.len() * x.len()`,
/// and `work` at least `r0.len()`. The callback receives that many work entries.
/// Extra entries of `jac` and `work` are unchanged.
///
/// # Usage
///
/// Use to differentiate vector residuals; use [`gradient_fd`] for a scalar objective.
/// `x` must be finite and nonempty; supply the residuals at that same `x` in nonempty
/// `r0`. For `n = x.len()` and `m = r0.len()`, provide at least `m * n` entries
/// in row-major `jac` and `m` in `work`. Fill every callback output entry.
/// Entry `(k, j)` has residual `k` units per coordinate `j` unit.
/// Stale `r0` values give incorrect derivatives; perturbations can leave a domain.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for empty or non-finite `x`, empty `r0`,
/// fewer than `r0.len() * x.len()` Jacobian entries (including size overflow),
/// or fewer than `r0.len()` work entries, checked in that order.
/// Returns [`Error::NonFiniteValue`] if a sampled residual is not finite.
///
/// # Examples
/// ```
/// use ricemath_optim_small::jacobian_fd;
/// let mut x = [2.0_f64];
/// let mut jac = [0.0];
/// assert_eq!(jacobian_fd(|v, r| r[0] = 3.0 * v[0], &mut x,
///     &[6.0], &mut jac, &mut [0.0])?, 1);
/// assert!((jac[0] - 3.0).abs() < 1e-6);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`gradient_fd`] uses central differences for a scalar objective;
/// [`levenberg_marquardt_fd`](crate::levenberg_marquardt_fd) uses this Jacobian in a fit.
pub fn jacobian_fd<T: Float, F: FnMut(&[T], &mut [T])>(
    mut f: F,
    x: &mut [T],
    r0: &[T],
    jac: &mut [T],
    work: &mut [T],
) -> Result<u32, Error<T>> {
    check_x(x)?;
    let n = x.len();
    let m = r0.len();
    if m == 0 {
        return Err(invalid("r0", "must be nonempty"));
    }
    if n.checked_mul(m).is_none_or(|len| jac.len() < len) {
        return Err(invalid("jac", "must hold r0.len() * x.len() entries"));
    }
    if work.len() < m {
        return Err(invalid("work", "must hold at least r0.len() entries"));
    }
    let (work, _) = work.split_at_mut(m);
    let h0 = T::EPSILON.sqrt();
    let mut evaluations = 0_u32;
    for j in 0..n {
        let Some(&xj) = x.get(j) else { continue };
        let mut h = h0 * xj.abs();
        if h == T::ZERO {
            h = h0;
        }
        let xp = xj + h;
        set(x, j, xp);
        h = xp - xj;
        f(x, work);
        set(x, j, xj);
        evaluations = evaluations.saturating_add(1);
        if work.iter().any(|v| !v.is_finite()) {
            return Err(Error::NonFiniteValue { evaluations });
        }
        for (row, (rk, r0k)) in jac.chunks_exact_mut(n).take(m).zip(work.iter().zip(r0)) {
            if let Some(entry) = row.get_mut(j) {
                *entry = (*rk - *r0k) / h;
            }
        }
    }
    Ok(evaluations)
}
