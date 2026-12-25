//! The Levenberg-Marquardt method for nonlinear least squares, with a caller Jacobian or a
//! forward-difference Jacobian.
//!
//! Replay and property tests are in `tests/lm.rs`.
//! Uses `crate::linalg::{cholesky_factor, cholesky_solve}` (row `CHOLESKY-SOLVE`) and
//! `crate::diff::jacobian_fd` (row `FINITE-DIFFERENCES`).
//!
//! Method signatures (kept exactly; the spec file holds the formula, the input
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
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use crate::diff::jacobian_fd;
use crate::error::invalid;
use crate::linalg::{cholesky_factor, cholesky_solve};
use crate::{Error, Float, Minimum, Options, Stop};

/// Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` slice.
///
/// Workspace length `m n + 2 m + 2 n n + 3 n` for residuals `m` and parameters `n`; saturates on overflow.
///
/// # Usage
///
/// Allocate this many values for any Levenberg-Marquardt workspace in this module.
/// `m` is the residual count and `n` is the parameter count.
///
/// # Errors
/// None; this function does not validate dimensions.
/// # Examples
/// ```
/// assert_eq!(ricemath_optim_small::lm::lm_work_len(8, 2), 46);
/// ```
///
/// # How it fits
///
/// Call it before [`levenberg_marquardt`](fn@crate::levenberg_marquardt) or [`levenberg_marquardt_fd`](fn@crate::levenberg_marquardt_fd), with `m` residuals and `n` model values.
///
/// # References
///
/// - How it works: `docs/methods/lm.md#lm_work_len`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`levenberg_marquardt`], [`levenberg_marquardt_fd`] and [`levenberg_marquardt_weighted`].
#[must_use]
pub const fn lm_work_len(m: usize, n: usize) -> usize {
    m.saturating_mul(n)
        .saturating_add(m.saturating_mul(2))
        .saturating_add(n.saturating_mul(n).saturating_mul(2))
        .saturating_add(n.saturating_mul(3))
}

/// Fits a model to measurements, when you can give the slopes (the Jacobian) of the model. Use it to find the model values that match your data best.
///
/// Minimizes half the squared residual norm with a row-major Jacobian and gain-ratio Cholesky steps.
/// Checks finite, nonempty `x`, `m >= x.len()`, options, then workspace length.
/// Callbacks fill all entries. Leaves the best point in `x`.
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use for nonlinear least squares when a Jacobian is available; use
/// [`levenberg_marquardt_fd`] when only residuals are available.
/// For finite, nonempty `x` of length `n`, require `m >= n`, valid
/// [`Options::validate`] and at least [`lm_work_len`]`(m, n)` work entries.
/// Callbacks fill `m` residuals and `m * n` row-major Jacobian entries.
/// Residuals must have compatible units; cost is half their squared norm and
/// Jacobian entries have residual units per parameter unit. Do not supply a cost
/// as the residual; `x` is overwritten with the best parameters.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for empty or non-finite `x`, `m < x.len()`,
/// invalid options, or insufficient workspace (including size overflow).
/// Returns [`Error::NonFiniteValue`] for non-finite starting residuals and
/// [`Error::IterationLimit`] at `max_iter` or `max_evals`, with the best cost in
/// the error and the best parameters in `x`.
/// # Examples
/// ```
/// use ricemath_optim_small::{levenberg_marquardt, Options};
/// let mut x = [0.0_f64];
/// levenberg_marquardt(|x, r| r[0] = x[0] - 2.0, |_, j| j[0] = 1.0,
///     &mut x, 1, &Options::default(), &mut [0.0; 8])?;
/// assert!((x[0] - 2.0).abs() < 1e-7);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Use [`levenberg_marquardt_fd`](fn@crate::levenberg_marquardt_fd) when you cannot write the Jacobian. Size `work` with [`lm_work_len`](fn@crate::lm_work_len). After the fit, call [`covariance`](fn@crate::covariance) to get error bars. Each step uses [`cholesky_factor`](fn@crate::cholesky_factor) and [`cholesky_solve`](fn@crate::cholesky_solve). The method is the [Levenberg-Marquardt algorithm](https://en.wikipedia.org/wiki/Levenberg%E2%80%93Marquardt_algorithm) for [non-linear least squares](https://en.wikipedia.org/wiki/Non-linear_least_squares).
///
/// # References
///
/// - How it works: `docs/methods/lm.md#levenberg_marquardt`.
/// - Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; locator: missing; formula; not read.
/// - Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; locator: missing; formula; not read.
/// - Madsen, K. et al. (2004), Methods for Non-Linear Least Squares Problems, Technical University of Denmark (lecture notes); locator: missing; algorithm; not read.
/// - Status: open: cited work not read (read: none, locator missing).
///
/// # See also
///
/// [`levenberg_marquardt_fd`] estimates the Jacobian;
/// [`covariance`](fn@crate::covariance) estimates uncertainty after fitting;
/// [`gradient_fd`](crate::gradient_fd) differentiates a scalar objective.
pub fn levenberg_marquardt<T, R, J>(
    residual: R,
    mut jacobian: J,
    x: &mut [T],
    m: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
where
    T: Float,
    R: FnMut(&[T], &mut [T]),
    J: FnMut(&[T], &mut [T]),
{
    let evaluate = |_: &mut R, x: &mut [T], _: &[T], jac: &mut [T], _: &mut [T]| {
        jacobian(x, jac);
        Ok(0)
    };
    run(residual, evaluate, x, m, options, work)
}

/// Minimizes `sum(weights[k] * residual[k]^2) / 2` using the shared LM loop.
/// Scales residuals and Jacobian rows by the square roots of the weights after each call.
/// Uses [`lm_work_len`] workspace; leaves the best point in `x`. Checks usual LM inputs, then weights.
/// Zero weights are valid; callbacks must fill finite starting entries. All-zero weights stop at zero.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Weights multiply squared residual units; cost has weighted squared residual units.
/// Coordinates retain parameter units; use compatible weighted residual scales.
///
/// # Usage
///
/// Pass one finite, nonnegative weight per residual and callbacks for unweighted residuals
/// and their row-major Jacobian. Allocate workspace with [`lm_work_len`].
///
/// # Errors
/// Returns `InvalidInput` (name `"weights"` for bad weights), `NonFiniteValue` for
/// nonfinite starting residuals, or `IterationLimit` with the best cost.
/// # Examples
/// ```
/// use ricemath_optim_small::{lm::levenberg_marquardt_weighted, Options};
/// let mut x = [0.0_f64];
/// levenberg_marquardt_weighted(|x, r| r[0] = x[0] - 2.0,
///     |_, j| j[0] = 1.0, &[4.0], &mut x, 1, &Options::default(), &mut [0.0; 8])?;
/// assert!((x[0] - 2.0).abs() < 1e-7);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/lm.md#levenberg_marquardt_weighted`.
/// - Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; locator: missing; formula; not read.
/// - Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; locator: missing; formula; not read.
/// - Madsen, K. et al. (2004), Methods for Non-Linear Least Squares Problems, Technical University of Denmark (lecture notes); locator: missing; algorithm; not read.
/// - Status: open: cited work not read (read: none, locator missing).
///
/// # See also
///
/// [`levenberg_marquardt`] uses unit weights; [`levenberg_marquardt_fd`] estimates the Jacobian.
pub fn levenberg_marquardt_weighted<T, R, J>(
    mut residual: R,
    mut jacobian: J,
    weights: &[T],
    x: &mut [T],
    m: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
where
    T: Float,
    R: FnMut(&[T], &mut [T]),
    J: FnMut(&[T], &mut [T]),
{
    check_inputs(x, m, options, work.len())?;
    if weights.len() != m || weights.iter().any(|w| !w.is_finite() || *w < T::ZERO) {
        return Err(invalid("weights", "must have m finite nonnegative entries"));
    }
    let scaled_residual = |v: &[T], r: &mut [T]| {
        residual(v, r);
        for (rk, &w) in r.iter_mut().zip(weights) {
            *rk = *rk * w.sqrt();
        }
    };
    let n = x.len();
    let scaled_jacobian = |v: &[T], j: &mut [T]| {
        jacobian(v, j);
        for (row, &w) in j.chunks_exact_mut(n).zip(weights) {
            let scale = w.sqrt();
            for entry in row {
                *entry = *entry * scale;
            }
        }
    };
    levenberg_marquardt(scaled_residual, scaled_jacobian, x, m, options, work)
}

/// Fits a model to measurements, when you cannot give the slopes of the model. The function finds them by finite differences. Use it when slopes are hard to write.
///
/// Minimizes half the squared residual norm with forward differences and gain-ratio Cholesky steps.
/// Input checks and callbacks follow [`levenberg_marquardt`]; `x` retains the best point.
/// Each Jacobian uses `x.len()` counted residual calls through [`jacobian_fd`].
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use for nonlinear least squares without a supplied Jacobian; use
/// [`levenberg_marquardt`] when analytic derivatives are available.
/// For finite, nonempty `x` of length `n`, require `m >= n`, valid
/// [`Options::validate`] and at least [`lm_work_len`]`(m, n)` work entries.
/// The callback fills all `m` residuals, in compatible units; cost has squared
/// residual units and absolute x tolerances have parameter units.
/// Difference samples can leave a constrained domain; do not supply a cost in
/// place of residuals. `x` receives the best parameters.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for empty or non-finite `x`, `m < x.len()`,
/// invalid options, or insufficient workspace (including size overflow).
/// Returns [`Error::NonFiniteValue`] for non-finite starting or difference
/// residuals and [`Error::IterationLimit`] at `max_iter` or `max_evals`, with
/// the best cost in the error and the best parameters in `x`.
/// # Examples
/// ```
/// use ricemath_optim_small::{levenberg_marquardt_fd, Options};
/// let mut x = [0.0_f64];
/// levenberg_marquardt_fd(|x, r| r[0] = x[0] - 2.0,
///     &mut x, 1, &Options::default(), &mut [0.0; 8])?;
/// assert!((x[0] - 2.0).abs() < 1e-7);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Use [`levenberg_marquardt`](fn@crate::levenberg_marquardt) when you can write the Jacobian. Size `work` with [`lm_work_len`](fn@crate::lm_work_len). The slopes come from [`jacobian_fd`](fn@crate::jacobian_fd). For [`covariance`](fn@crate::covariance), find the Jacobian at the fitted values with [`jacobian_fd`](fn@crate::jacobian_fd). The method is the [Levenberg-Marquardt algorithm](https://en.wikipedia.org/wiki/Levenberg%E2%80%93Marquardt_algorithm).
///
/// # References
///
/// - How it works: `docs/methods/lm.md#levenberg_marquardt_fd`.
/// - Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; locator: missing; formula; not read.
/// - Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; locator: missing; formula; not read.
/// - Madsen, K. et al. (2004), Methods for Non-Linear Least Squares Problems, Technical University of Denmark (lecture notes); locator: missing; algorithm; not read.
/// - Status: open: cited work not read (read: none, locator missing).
///
/// # See also
///
/// [`levenberg_marquardt`] accepts a caller Jacobian;
/// [`jacobian_fd`] provides the forward-difference Jacobian separately;
/// [`covariance`](fn@crate::covariance) estimates uncertainty after fitting.
pub fn levenberg_marquardt_fd<T: Float, R: FnMut(&[T], &mut [T])>(
    residual: R,
    x: &mut [T],
    m: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    let evaluate =
        |r: &mut R, x: &mut [T], r0: &[T], j: &mut [T], w: &mut [T]| jacobian_fd(r, x, r0, j, w);
    run(residual, evaluate, x, m, options, work)
}

fn cost<T: Float>(r: &[T]) -> T {
    if r.iter().any(|v| !v.is_finite()) {
        return T::INFINITY;
    }
    T::HALF * r.iter().fold(T::ZERO, |sum, &v| sum + v * v)
}

fn norm<T: Float>(x: &[T]) -> T {
    x.iter().fold(T::ZERO, |largest, &v| largest.max(v.abs()))
}

fn normal<T: Float>(jac: &[T], r: &[T], a: &mut [T], g: &mut [T]) {
    let n = g.len();
    for (i, (row, gi)) in a.chunks_exact_mut(n).zip(g).enumerate() {
        *gi = T::ZERO;
        for (jr, &rk) in jac.chunks_exact(n).zip(r) {
            if let Some(&ji) = jr.get(i) {
                *gi = *gi + ji * rk;
            }
        }
        for (j, aij) in row.iter_mut().enumerate() {
            *aij = T::ZERO;
            for jr in jac.chunks_exact(n) {
                if let (Some(&ji), Some(&jj)) = (jr.get(i), jr.get(j)) {
                    *aij = *aij + ji * jj;
                }
            }
        }
    }
}

fn run<T, R, J>(
    mut residual: R,
    mut jacobian: J,
    x: &mut [T],
    m: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
where
    T: Float,
    R: FnMut(&[T], &mut [T]),
    J: FnMut(&mut R, &mut [T], &[T], &mut [T], &mut [T]) -> Result<u32, Error<T>>,
{
    let n = x.len();
    let len = check_inputs(x, m, options, work.len())?;
    let (work, _) = work.split_at_mut(len);
    let (jac, work) = work.split_at_mut(m * n);
    let (r, work) = work.split_at_mut(m);
    let (rn, work) = work.split_at_mut(m);
    let (a, work) = work.split_at_mut(n * n);
    let (l, work) = work.split_at_mut(n * n);
    let (g, work) = work.split_at_mut(n);
    let (dx, xn) = work.split_at_mut(n);
    residual(x, r);
    if r.iter().any(|v| !v.is_finite()) {
        return Err(Error::NonFiniteValue { evaluations: 1 });
    }
    let mut fit = Minimum {
        value: cost(r),
        iterations: 0,
        evaluations: 1,
        jacobians: 1,
        stop: Stop::Gradient,
    };
    fit.evaluations += jacobian(&mut residual, x, r, jac, rn)?;
    normal(jac, r, a, g);
    let diagonal = a
        .chunks_exact(n)
        .enumerate()
        .filter_map(|(i, row)| row.get(i));
    let mut mu = T::from_f64(1e-3) * diagonal.fold(T::ZERO, |v, &d| v.max(d));
    let mut nu = T::TWO;
    loop {
        if norm(g) <= options.gtol {
            return Ok(fit);
        }
        if fit.iterations >= options.max_iter || fit.evaluations >= options.max_evals {
            return Err(Error::IterationLimit {
                x: T::NAN,
                value: fit.value,
                iterations: fit.iterations,
                evaluations: fit.evaluations,
            });
        }
        fit.iterations += 1;
        if !step(a, l, g, dx, mu)? {
            mu = mu * nu;
            nu = T::TWO * nu;
            continue;
        }
        if norm(dx) <= options.x_tolerance(norm(x)) {
            fit.stop = Stop::SmallStep;
            return Ok(fit);
        }
        for (v, (&xi, &di)) in xn.iter_mut().zip(x.iter().zip(dx.iter())) {
            *v = xi + di;
        }
        residual(xn, rn);
        fit.evaluations += 1;
        let next = cost(rn);
        let pred = T::HALF
            * dx.iter()
                .zip(g.iter())
                .fold(T::ZERO, |sum, (&d, &gi)| sum + d * (mu * d - gi));
        let rho = (fit.value - next) / pred;
        if next.is_finite() && rho > T::ZERO {
            x.copy_from_slice(xn);
            r.copy_from_slice(rn);
            fit.value = next;
            fit.evaluations += jacobian(&mut residual, x, r, jac, rn)?;
            fit.jacobians += 1;
            normal(jac, r, a, g);
            let t = T::TWO * rho - T::ONE;
            mu = mu * (T::ONE / T::from_f64(3.0)).max(T::ONE - t * t * t);
            nu = T::TWO;
        } else {
            mu = mu * nu;
            nu = T::TWO * nu;
        }
    }
}

fn check_inputs<T: Float>(
    x: &[T],
    m: usize,
    options: &Options<T>,
    work_len: usize,
) -> Result<usize, Error<T>> {
    let n = x.len();
    if n == 0 || x.iter().any(|v| !v.is_finite()) {
        return Err(invalid("x", "must be nonempty and finite"));
    }
    if m < n {
        return Err(invalid("m", "must be at least x.len()"));
    }
    options.validate()?;
    let len = lm_work_len(m, n);
    if len == usize::MAX || work_len < len {
        return Err(invalid("work", "must hold lm_work_len(m, n) entries"));
    }
    Ok(len)
}

fn step<T: Float>(a: &[T], l: &mut [T], g: &[T], dx: &mut [T], mu: T) -> Result<bool, Error<T>> {
    let n = g.len();
    l.copy_from_slice(a);
    for (i, row) in l.chunks_exact_mut(n).enumerate() {
        if let Some(d) = row.get_mut(i) {
            *d = *d + mu;
        }
    }
    if cholesky_factor(l, n).is_err() {
        return Ok(false);
    }
    for (d, &gi) in dx.iter_mut().zip(g) {
        *d = -gi;
    }
    cholesky_solve(l, n, dx)?;
    Ok(true)
}

/// Residual loss `rho(z)`, with `z = (residual / f_scale)^2`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    /// Squared residuals: rho(z) = z.
    Linear,
    /// Smooth absolute loss: rho(z) = 2 (sqrt(1 + z) - 1).
    SoftL1,
    /// Quadratic below z = 1, otherwise 2 sqrt(z) - 1.
    Huber,
    /// Cauchy loss: rho(z) = ln(1 + z).
    Cauchy,
    /// Bounded loss: rho(z) = atan(z).
    Arctan,
}
/// Robust LM scratch: weighted LM scratch plus 2 m + n; saturates on overflow.
/// # Usage
/// Allocate scratch for [`levenberg_marquardt_robust`].
/// # Examples
/// ```
/// assert_eq!(ricemath_optim_small::lm::lm_robust_work_len(8, 2), 64);
/// ```
/// # References
///
/// - How it works: `docs/methods/lm.md#lm_robust_work_len`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
/// [`lm_work_len`].
#[must_use]
pub const fn lm_robust_work_len(m: usize, n: usize) -> usize {
    lm_work_len(m, n).saturating_add(m.saturating_add(m).saturating_add(n))
}
fn loss_terms<T: Float>(loss: Loss, z: T) -> (T, T) {
    let v = z.to_f64();
    match loss {
        Loss::SoftL1 => {
            let s = (T::ONE + z).sqrt();
            (T::TWO * (z / (s + T::ONE)), T::ONE / s)
        }
        Loss::Huber if z > T::ONE => (T::TWO * z.sqrt() - T::ONE, T::ONE / z.sqrt()),
        Loss::Linear | Loss::Huber => (z, T::ONE),
        Loss::Cauchy => (T::from_f64(libm::log1p(v)), T::ONE / (T::ONE + z)),
        Loss::Arctan => (T::from_f64(libm::atan(v)), T::ONE / (T::ONE + z * z)),
    }
}
fn robust_cost<T: Float>(r: &[T], weights: &mut [T], loss: Loss, scale: T) -> T {
    r.iter().zip(weights).fold(T::ZERO, |sum, (&r, w)| {
        let q = r / scale;
        let (rho, weight) = loss_terms(loss, q * q);
        *w = weight;
        sum + T::HALF * scale * scale * rho
    })
}
/// Minimizes `sum f_scale^2 rho((r / f_scale)^2) / 2` by reweighted LM.
/// IRLS freezes rho' weights; x and cost changes must meet relative tolerances times 1 + norm.
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Cauchy log1p and Arctan atan are evaluated by libm in f64 and rounded to T
/// before caller-type cost accumulation; the remaining loss arithmetic uses T.
/// The scale `f_scale` has residual units; cost has squared residual units.
/// Coordinates retain parameter units; residuals must have compatible units.
///
/// # Usage
/// Supply callbacks and [`lm_robust_work_len`] scratch. Linear delegates to LM;
/// `max_iter` bounds passes and inner steps; `max_evals` bounds total residual calls.
/// # Errors
/// Invalid LM inputs, short workspace, or nonpositive/nonfinite `f_scale`;
/// `NonFiniteValue` for starting residuals; `IterationLimit` with robust cost and best `x`.
/// # Examples
/// ```
/// use ricemath_optim_small::{lm::*, Options};
/// let (mut x, mut w) = ([0.0_f64], [0.0; 11]);
/// let r = |x: &[f64], r: &mut [f64]| r[0] = x[0] - 2.0;
/// let fit = levenberg_marquardt_robust(r, |_, j| j[0] = 1.0, Loss::Huber, 1.0,
///     &mut x, 1, &Options::default(), &mut w).unwrap();
/// assert!(fit.value < 1e-12);
/// ```
/// # References
///
/// - How it works: `docs/methods/lm.md#levenberg_marquardt_robust`.
/// - Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; locator: missing; formula; not read.
/// - Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; locator: missing; formula; not read.
/// - Status: open: cited work not read (read: none, locator missing).
///
/// # See also
/// [`Loss`], [`levenberg_marquardt_weighted`].
pub fn levenberg_marquardt_robust<T, R, J>(
    residual: R,
    jacobian: J,
    loss: Loss,
    f_scale: T,
    x: &mut [T],
    m: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
where
    T: Float,
    R: FnMut(&[T], &mut [T]),
    J: FnMut(&[T], &mut [T]),
{
    check_inputs(x, m, options, work.len())?;
    if work.len() < lm_robust_work_len(m, x.len()) {
        return Err(invalid("work", "too short for robust LM"));
    }
    if !f_scale.is_finite() || f_scale <= T::ZERO {
        return Err(invalid("f_scale", "must be finite and positive"));
    }
    if loss == Loss::Linear {
        return levenberg_marquardt(residual, jacobian, x, m, options, work);
    }
    let (mut rf, mut jf) = (residual, jacobian);
    let (r, rest) = work.split_at_mut(m);
    let (weights, rest) = rest.split_at_mut(m);
    let (previous, scratch) = rest.split_at_mut(x.len());
    rf(x, r);
    if r.iter().any(|v| !v.is_finite()) {
        return Err(Error::NonFiniteValue { evaluations: 1 });
    }
    let mut fit = Minimum {
        value: robust_cost(r, weights, loss, f_scale),
        iterations: 0,
        evaluations: 1,
        jacobians: 0,
        stop: Stop::Tolerance,
    };
    while fit.iterations < options.max_iter && fit.evaluations < options.max_evals.saturating_sub(1)
    {
        previous.copy_from_slice(x);
        let old_cost = fit.value;
        let mut inner = *options;
        inner.max_evals = options.max_evals - fit.evaluations - 1;
        let result = levenberg_marquardt_weighted(&mut rf, &mut jf, weights, x, m, &inner, scratch);
        fit.iterations += 1;
        let (ev, nj, exhausted) = match result {
            Ok(v) => (v.evaluations, v.jacobians, false),
            Err(Error::IterationLimit { evaluations, .. }) => (evaluations, 0, true),
            Err(e) => return Err(e),
        };
        fit.jacobians += nj;
        rf(x, r);
        fit.evaluations += ev + 1;
        fit.value = robust_cost(r, weights, loss, f_scale);
        let change = x
            .iter()
            .zip(previous.iter())
            .fold(T::ZERO, |v, (&a, &b)| v.max((a - b).abs()));
        if !exhausted
            && change <= options.xtol_rel * (T::ONE + norm(x))
            && (fit.value - old_cost).abs() <= options.ftol_rel * (T::ONE + fit.value.abs())
        {
            return Ok(fit);
        }
        if exhausted {
            break;
        }
    }
    Err(Error::IterationLimit {
        x: T::NAN,
        value: fit.value,
        iterations: fit.iterations,
        evaluations: fit.evaluations,
    })
}
