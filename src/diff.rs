//! Finite-difference derivatives: the central-difference gradient and the forward-difference
//! Jacobian.
//!
//! Validation is in `tests/diff.rs` and `spec/diff.yaml`.
//!
//! Method signatures (kept exactly; the spec file holds the formula, the input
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
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use crate::error::{check_result, invalid};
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

/// Computes a fourth-order central-difference gradient by one Richardson step.
/// Returns `4 * x.len()` evaluations and restores the original bits of `x`.
/// `x` must be nonempty and finite; `g` must hold at least `x.len()` entries.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Output units are objective units per coordinate unit.
///
/// # Usage
///
/// Use for scalar objectives when a more accurate finite-difference estimate is useful.
/// The callback must be finite at the four perturbed points for each coordinate.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when `x` is empty or non-finite, or when `g` is too short.
/// Returns [`Error::NonFiniteValue`] when a sampled function value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::diff::gradient_richardson;
/// let mut x = [2.0_f64];
/// let mut g = [0.0];
/// assert_eq!(gradient_richardson(|v| v[0] * v[0], &mut x, &mut g)?, 4);
/// assert!((g[0] - 4.0).abs() < 1e-8);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/diff.md#gradient_richardson`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`gradient_fd`] uses one central-difference step without extrapolation.
pub fn gradient_richardson<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    x: &mut [T],
    g: &mut [T],
) -> Result<u32, Error<T>> {
    check_x(x)?;
    if g.len() < x.len() {
        return Err(invalid("g", "must hold at least x.len() entries"));
    }
    let h0 = T::EPSILON.cbrt().sqrt();
    let mut evaluations = 0_u32;
    for (j, gj) in g.iter_mut().take(x.len()).enumerate() {
        let Some(&xj) = x.get(j) else { continue };
        let mut h = h0 * xj.abs();
        if h == T::ZERO {
            h = h0;
        }
        let mut differences = [T::ZERO; 2];
        for (i, divisor) in [T::ONE, T::TWO].iter().enumerate() {
            let step = h / *divisor;
            let xp = xj + step;
            let xm = xj - step;
            set(x, j, xp);
            let fp = f(x);
            set(x, j, xm);
            let fm = f(x);
            set(x, j, xj);
            evaluations = evaluations.saturating_add(2);
            if !fp.is_finite() || !fm.is_finite() {
                return Err(Error::NonFiniteValue { evaluations });
            }
            if let Some(slot) = differences.get_mut(i) {
                *slot = (fp - fm) / (xp - xm);
            }
        }
        let (Some(&d1), Some(&d2)) = (differences.first(), differences.get(1)) else {
            continue;
        };
        *gj = d2 + (d2 - d1) / T::from_f64(3.0);
    }
    Ok(evaluations)
}

/// Computes a fourth-order scalar derivative by one Richardson step.
/// Returns the derivative and the four function evaluations.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Output units are function units per coordinate unit.
///
/// # Usage
///
/// Use for a scalar function that is smooth near `x`; the callback must be finite at
/// both perturbed points for each step size.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when `x` is non-finite.
/// Returns [`Error::NonFiniteValue`] when a sampled function value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::diff::derivative_richardson;
/// let (d, evaluations) = derivative_richardson(|x: f64| x * x, 2.0)?;
/// assert_eq!(evaluations, 4);
/// assert!((d - 4.0).abs() < 1e-8);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/diff.md#derivative_richardson`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`gradient_richardson`] applies Richardson extrapolation to each coordinate of a slice.
pub fn derivative_richardson<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    x: T,
) -> Result<(T, u32), Error<T>> {
    if !x.is_finite() {
        return Err(invalid("x", "must be finite"));
    }
    let h0 = T::EPSILON.cbrt().sqrt();
    let mut h = h0 * x.abs();
    if h == T::ZERO {
        h = h0;
    }
    let mut differences = [T::ZERO; 2];
    let mut evaluations = 0_u32;
    for (i, divisor) in [T::ONE, T::TWO].iter().enumerate() {
        let step = h / *divisor;
        let xp = x + step;
        let xm = x - step;
        let fp = f(xp);
        let fm = f(xm);
        evaluations = evaluations.saturating_add(2);
        if !fp.is_finite() || !fm.is_finite() {
            return Err(Error::NonFiniteValue { evaluations });
        }
        if let Some(slot) = differences.get_mut(i) {
            *slot = (fp - fm) / (xp - xm);
        }
    }
    let (Some(&d1), Some(&d2)) = (differences.first(), differences.get(1)) else {
        return Err(invalid("x", "invalid step"));
    };
    Ok((d2 + (d2 - d1) / T::from_f64(3.0), evaluations))
}

/// Finds the slopes of a function with several inputs, at one point. Use it to check slopes that you wrote, or to feed a method that needs slopes.
///
/// Computes a central-difference gradient with step `cbrt(EPSILON) * abs(x[j])`,
/// using `cbrt(EPSILON)` when the step is zero. Returns `2 * x.len()` evaluations.
/// The original bits of `x` are restored before returning, including on errors.
/// `x` must be nonempty and finite; `g` must hold at least `x.len()` entries.
/// Extra entries of `g` are unchanged.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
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
/// # How it fits
///
/// Use [`jacobian_fd`](fn@crate::jacobian_fd) for a function that gives a list of residuals. To fit residuals, call [`levenberg_marquardt_fd`](fn@crate::levenberg_marquardt_fd), which finds slopes by itself. The method is a central [finite difference](https://en.wikipedia.org/wiki/Finite_difference).
///
/// # References
///
/// - How it works: `docs/methods/diff.md#gradient_fd`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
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

/// Finds the table of slopes (the Jacobian) of a function that gives several results, at one point. Use it to get slopes for a fit when you cannot write them.
///
/// Computes a row-major forward-difference Jacobian using the supplied residuals `r0`.
/// The step is `sqrt(EPSILON) * abs(x[j])` (or `sqrt(EPSILON)` at zero), adjusted
/// to the actual floating-point increment. Returns `x.len()` evaluations.
/// The original bits of `x` are restored before returning, including on errors.
/// `x` must be nonempty and finite, `r0` nonempty, `jac` at least `r0.len() * x.len()`,
/// and `work` at least `r0.len()`. The callback receives that many work entries.
/// Extra entries of `jac` and `work` are unchanged.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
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
/// # How it fits
///
/// [`levenberg_marquardt_fd`](fn@crate::levenberg_marquardt_fd) calls it in each iteration. Call it yourself to get the Jacobian at the fitted values for [`covariance`](fn@crate::covariance). Use [`gradient_fd`](fn@crate::gradient_fd) for a function that gives one number. The method is a forward [finite difference](https://en.wikipedia.org/wiki/Finite_difference).
///
/// # References
///
/// - How it works: `docs/methods/diff.md#jacobian_fd`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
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

/// Computes a symmetric row-major Hessian; `h0 = sqrt(sqrt(EPSILON))`,
/// `h_j = (x_j + h0 * abs(x_j)) - x_j` (use `h0` at zero). Diagonals use
/// `(f(+) - 2 f(x) + f(-))/h_j²`, mixed entries `(f(++) - f(+-) - f(-+) + f(--))/(4 h_i h_j)`.
/// Returns `1 + 2 n²` evaluations; restores `x` exactly, including on errors; leaves extra output.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Entry (i, j) has objective units divided by coordinate i units and coordinate j units.
///
/// # Usage
///
/// Pass a scalar objective, a nonempty finite point `x`, and an output slice `hess`
/// with at least `x.len() * x.len()` entries. The leading entries receive the
/// symmetric Hessian in row-major order; any remaining entries are unchanged.
///
/// # Errors
/// [`Error::InvalidInput`]: empty/non-finite `x`, then short `hess` (needs `n*n` entries).
/// [`Error::NonFiniteValue`]: any non-finite sample.
/// # Examples
/// ```
/// use ricemath_optim_small::diff::hessian_fd;
/// hessian_fd(|v| v[0] * v[0], &mut [1.0_f64], &mut [0.0])?;
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/diff.md#hessian_fd`.
/// - Kind: derived; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`gradient_fd`] computes first derivatives of a scalar objective;
/// [`jacobian_fd`] computes first derivatives of a vector of residuals.
pub fn hessian_fd<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    x: &mut [T],
    hess: &mut [T],
) -> Result<u32, Error<T>> {
    check_x(x)?;
    let n = x.len();
    if n.checked_mul(n).is_none_or(|len| hess.len() < len) {
        return Err(invalid("hess", "must hold x.len() * x.len() entries"));
    }
    let mut evaluations = 1;
    let f0 = f(x);
    if !f0.is_finite() {
        return Err(Error::NonFiniteValue { evaluations });
    }
    let h0 = T::EPSILON.sqrt().sqrt();
    for i in 0..n {
        let Some(&xi) = x.get(i) else { continue };
        let hi = hessian_step(xi, h0);
        let fp = hessian_sample(&mut f, x, (i, xi + hi, i, xi + hi), &mut evaluations)?;
        let fm = hessian_sample(&mut f, x, (i, xi - hi, i, xi - hi), &mut evaluations)?;
        set(hess, i * n + i, (fp - T::TWO * f0 + fm) / (hi * hi));
        for j in i + 1..n {
            let Some(&xj) = x.get(j) else { continue };
            let hj = hessian_step(xj, h0);
            let pp = hessian_sample(&mut f, x, (i, xi + hi, j, xj + hj), &mut evaluations)?;
            let pm = hessian_sample(&mut f, x, (i, xi + hi, j, xj - hj), &mut evaluations)?;
            let mp = hessian_sample(&mut f, x, (i, xi - hi, j, xj + hj), &mut evaluations)?;
            let mm = hessian_sample(&mut f, x, (i, xi - hi, j, xj - hj), &mut evaluations)?;
            let entry = (pp - pm - mp + mm) / (T::from_f64(4.0) * hi * hj);
            set(hess, i * n + j, entry);
            set(hess, j * n + i, entry);
        }
    }
    check_result("hess", hess.get(..n * n).unwrap_or_default())?;
    Ok(evaluations)
}
fn hessian_step<T: Float>(x: T, h0: T) -> T {
    let h = h0 * x.abs();
    (x + if h == T::ZERO { h0 } else { h }) - x
}
fn hessian_sample<T: Float, F: FnMut(&[T]) -> T>(
    f: &mut F,
    x: &mut [T],
    point: (usize, T, usize, T),
    evaluations: &mut u32,
) -> Result<T, Error<T>> {
    let (i, vi, j, vj) = point;
    let (Some(&xi), Some(&xj)) = (x.get(i), x.get(j)) else {
        return Err(invalid("x", "sample index out of range"));
    };
    set(x, i, vi);
    set(x, j, vj);
    let value = f(x);
    set(x, i, xi);
    set(x, j, xj);
    *evaluations = evaluations.saturating_add(1);
    if !value.is_finite() {
        return Err(Error::NonFiniteValue {
            evaluations: *evaluations,
        });
    }
    Ok(value)
}

#[rustfmt::skip]
#[path = "generated/diff.rs"]
mod forms;
pub use forms::*;
