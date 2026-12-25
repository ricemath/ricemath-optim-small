//! Calibration curves for laboratory assays: four- and five-parameter logistic curves and the
//! Michaelis-Menten curve.
//!
//! Signatures (all generic over `T: Float`):
//!
//! ```text
//! pub fn curve_value<T: Float>(curve: Curve, p: &[T], x: T) -> Result<T, Error<T>>
//! pub fn curve_gradient<T: Float>(curve: Curve, p: &[T], x: T, grad: &mut [T]) -> Result<T, Error<T>>
//! pub fn curve_start<T: Float>(curve: Curve, x: &[T], y: &[T], p: &mut [T]) -> Result<(), Error<T>>
//! pub fn curve_work_len(curve: Curve, m: usize) -> usize
//! pub fn curve_fit<T: Float>(curve: Curve, x: &[T], y: &[T], weights: &[T], p: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub fn curve_covariance<T: Float>(curve: Curve, x: &[T], weights: &[T], p: &[T], cost: T, cov: &mut [T], work: &mut [T]) -> Result<(), Error<T>>
//! pub fn curve_inverse<T: Float>(curve: Curve, p: &[T], y: T) -> Result<T, Error<T>>
//! pub fn curve_inverse_u<T: Float>(curve: Curve, p: &[T], cov: &[T], y: T, sigma_y: T) -> Result<(T, T), Error<T>>
//! pub fn curve_half_response<T: Float>(curve: Curve, p: &[T]) -> Result<T, Error<T>>
//! pub fn curve_half_response_u<T: Float>(curve: Curve, p: &[T], cov: &[T]) -> Result<(T, T), Error<T>>
//! pub fn curve_value_u<T: Float>(curve: Curve, p: &[T], cov: &[T], x: T) -> Result<(T, T), Error<T>>
//! ```
//!
//! # Parameter forms
//!
//! Programs differ in the form of the logistic curve (natural or base-10 logarithm of the
//! concentration, sign of the slope). This module fixes one form. With `x` the concentration
//! (greater than 0), `c` the half-response concentration and `u = b (ln x - ln c)`:
//!
//! * [`Curve::Logistic4`]: `f(x) = d + (a - d) / (1 + exp(u))`, parameters `p = [a, b, ln c, d]`.
//!   This equals `d + (a - d) / (1 + (x / c)^b)`. `a` is the response at `x -> 0` (for `b > 0`),
//!   `d` the response at `x -> infinity`, `b` the slope factor. For `b > 0` the curve runs from
//!   `a` to `d`; it rises when `a < d` and falls when `a > d`. A base-10 form
//!   `b10 (log10 x - log10 c)` has the same `b` as the natural form `b (ln x - ln c)` times
//!   `ln 10`: `b = b10 ln 10`.
//! * [`Curve::Logistic5`]: `f(x) = d + (a - d) / (1 + exp(u))^g`, `p = [a, b, ln c, d, g]`,
//!   `g > 0` the asymmetry factor; `g = 1` is the four-parameter curve. The response at
//!   `x = c` is `d + (a - d) / 2^g`, not the half response.
//! * [`Curve::MichaelisMenten`]: `f(x) = vmax x / (km + x)`, `p = [vmax, ln km]`, `x >= 0`.
//!
//! The logarithm of the half-response concentration is the parameter, so the concentration
//! stays positive during a fit. The half response is the response `(a + d) / 2` (`vmax / 2`
//! for Michaelis-Menten).
//!
//! # Method
//!
//! The derivatives follow from the definition of each function by the chain rule. The inverse
//! solves `f(x) = y` for `x` in closed form. Its first-order standard uncertainty uses the
//! implicit derivative `dx/dp = -(df/dp) / (df/dx)` and `dx/dy = 1 / (df/dx)`:
//! `var(x) = (dx/dp)^T cov (dx/dp) + (dx/dy sigma_y)^2`. The start values come from the data:
//! the plateaus from the responses at the smallest and the largest concentration, and a line
//! through `ln((1 - t) / t)` against `ln x` for the normalized response `t` (the logistic
//! curves), or a line through `1 / y` against `1 / x` (Michaelis-Menten). The fit calls
//! [`levenberg_marquardt_weighted`]; the covariance
//! calls [`covariance`](fn@crate::covariance) on the weighted Jacobian. Transcendental
//! functions (`ln`, `exp`, `log1p`, `expm1`) are evaluated in `f64` through `libm` and rounded
//! to `T`.
//!
//! Citations: the logistic curve and the Michaelis-Menten rate law are named by their
//! definitions; no source text was read.
//!
//! # Weights
//!
//! A weight multiplies the squared residual of its point. For a known standard deviation `s`
//! of a response, use the weight `1 / s^2`.

use crate::covariance::covariance;
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::lm::{levenberg_marquardt_weighted, lm_work_len};
use crate::options::Options;
use crate::outcome::Minimum;

/// The largest number of parameters of a curve.
const MAX_P: usize = 5;

/// A calibration curve model. The parameter forms are in the module documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Curve {
    /// Four-parameter logistic, `p = [a, b, ln c, d]`.
    Logistic4,
    /// Five-parameter (asymmetric) logistic, `p = [a, b, ln c, d, g]`.
    Logistic5,
    /// Michaelis-Menten, `p = [vmax, ln km]`.
    MichaelisMenten,
}

impl Curve {
    /// The number of parameters of the curve: 4, 5 or 2.
    ///
    /// # Usage
    ///
    /// Size the parameter slice, the covariance (`n * n`) and the gradient with it.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_optim_small::calibration::Curve;
    /// assert_eq!(Curve::Logistic5.param_count(), 5);
    /// ```
    ///
    /// # References
    ///
    /// - How it works: `docs/methods/calibration.md#curve-param_count`.
    /// - Kind: definition; the method section states the derivation or definition.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`curve_work_len`] sizes the work memory.
    #[must_use]
    pub const fn param_count(self) -> usize {
        match self {
            Self::Logistic4 => 4,
            Self::Logistic5 => 5,
            Self::MichaelisMenten => 2,
        }
    }

    const fn is_logistic(self) -> bool {
        !matches!(self, Self::MichaelisMenten)
    }
}

/// The value and the slope in `x` of a curve.
struct Eval<T> {
    f: T,
    dfdx: T,
}

/// True when `a > b`; false when either is NaN.
fn above<T: Float>(a: T, b: T) -> bool {
    a > b
}

fn ln<T: Float>(v: T) -> T {
    T::from_f64(libm::log(v.to_f64()))
}

fn exp_m1<T: Float>(v: T) -> T {
    T::from_f64(libm::expm1(v.to_f64()))
}

fn log_1p<T: Float>(v: T) -> T {
    T::from_f64(libm::log1p(v.to_f64()))
}

/// `ln(1 + exp(u))` and `exp(u) / (1 + exp(u))`, stable for large `|u|`.
fn softplus<T: Float>(u: T) -> (T, T) {
    if u > T::ZERO {
        let q = (-u).exp();
        (u + log_1p(q), T::ONE / (T::ONE + q))
    } else {
        let q = u.exp();
        (log_1p(q), q / (T::ONE + q))
    }
}

/// The value and the slope in `x`; the derivatives with respect to the parameters go into the
/// first `n` entries of `g`. `None` for a parameter slice of the wrong length, `g <= 0` or an
/// `x` outside the domain.
fn eval<T: Float>(curve: Curve, p: &[T], x: T, g: &mut [T; MAX_P]) -> Option<Eval<T>> {
    *g = [T::ZERO; MAX_P];
    if !(x > T::ZERO || (!curve.is_logistic() && x >= T::ZERO)) {
        return None;
    }
    match (curve, p) {
        (Curve::MichaelisMenten, &[vmax, lk]) => {
            let km = lk.exp();
            let den = km + x;
            let [g0, g1, ..] = g;
            *g0 = x / den;
            *g1 = -vmax * x * km / (den * den);
            Some(Eval {
                f: vmax * x / den,
                dfdx: vmax * km / (den * den),
            })
        }
        (Curve::Logistic4, &[a, b, lc, d]) => Some(logistic(a, b, lc, d, T::ONE, x, g)),
        (Curve::Logistic5, &[a, b, lc, d, gam]) if gam > T::ZERO => {
            Some(logistic(a, b, lc, d, gam, x, g))
        }
        _ => None,
    }
}

fn logistic<T: Float>(a: T, b: T, lc: T, d: T, gam: T, x: T, g: &mut [T; MAX_P]) -> Eval<T> {
    let lx = ln(x);
    let u = b * (lx - lc);
    let (ln_den, sigma) = softplus(u);
    let s = (-gam * ln_den).exp();
    let span = a - d;
    let du = -span * gam * s * sigma;
    let [ga, gb, glc, gd, gg] = g;
    *ga = s;
    *gb = du * (lx - lc);
    *glc = -du * b;
    *gd = -exp_m1(-gam * ln_den);
    *gg = -span * s * ln_den;
    Eval {
        f: d + span * s,
        dfdx: du * b / x,
    }
}

fn check_params<T: Float>(curve: Curve, p: &[T]) -> Result<(), Error<T>> {
    if p.len() != curve.param_count() {
        return Err(invalid("p", "length must equal Curve::param_count"));
    }
    if p.iter().any(|v| !v.is_finite()) {
        return Err(invalid("p", "must be finite"));
    }
    if curve.is_logistic() && p.get(1).is_none_or(|b| !above(b.abs(), T::ZERO)) {
        return Err(invalid("p", "the slope factor b must not be 0"));
    }
    if curve == Curve::Logistic5 && p.get(4).is_none_or(|g| !above(*g, T::ZERO)) {
        return Err(invalid("p", "the asymmetry factor g must be above 0"));
    }
    Ok(())
}

fn check_x<T: Float>(curve: Curve, x: T) -> Result<(), Error<T>> {
    let ok = x.is_finite() && (x > T::ZERO || (!curve.is_logistic() && x >= T::ZERO));
    if ok {
        Ok(())
    } else {
        Err(invalid(
            "x",
            "must be finite and above 0 (MichaelisMenten: 0 or more)",
        ))
    }
}

/// The value of a calibration curve at a concentration. Use it to draw a fitted curve or to
/// predict a signal.
///
/// `p` has [`Curve::param_count`] entries in the form of the module documentation. `x` is a
/// concentration in the units of the caller, above 0 (Michaelis-Menten: 0 or more); the result
/// is in the units of the response parameters.
///
/// # Usage
///
/// Call it with the fitted parameters. For the derivatives use [`curve_gradient`].
///
/// # Errors
///
/// Returns `InvalidInput` for a parameter slice of the wrong length or with a non-finite entry,
/// `b = 0` (logistic), `g <= 0` (five-parameter) or an `x` outside its range.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_value, Curve};
/// // The half response of a four-parameter curve is at x = c.
/// let p = [2.0_f64, 1.5, 1.0_f64.ln(), 0.0];
/// let y = curve_value(Curve::Logistic4, &p, 1.0)?;
/// assert!((y - 1.0).abs() < 1e-15);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_value`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_gradient`] gives the derivatives; [`curve_inverse`] solves for `x`.
pub fn curve_value<T: Float>(curve: Curve, p: &[T], x: T) -> Result<T, Error<T>> {
    check_params(curve, p)?;
    check_x(curve, x)?;
    let mut g = [T::ZERO; MAX_P];
    eval(curve, p, x, &mut g)
        .map(|e| e.f)
        .ok_or_else(|| invalid("p", "not valid"))
}

/// The derivatives of a calibration curve with respect to each parameter at a concentration,
/// and its value.
///
/// `grad` receives [`Curve::param_count`] entries in the order of `p`, in units of response per
/// parameter unit. The derivative with respect to `ln c` is the derivative per unit of the
/// natural logarithm.
///
/// # Usage
///
/// Use it as a row of the Jacobian. `grad` needs at least `curve.param_count()` entries; the
/// value `f(x)` is returned.
///
/// # Errors
///
/// The errors of [`curve_value`], and `InvalidInput` for a `grad` that is too short.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_gradient, Curve};
/// let p = [10.0_f64, 2.0, 0.0, 1.0];
/// let mut grad = [0.0; 4];
/// let y = curve_gradient(Curve::Logistic4, &p, 1.0, &mut grad)?;
/// assert!((y - 5.5).abs() < 1e-14);
/// assert!((grad[0] - 0.5).abs() < 1e-14);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_gradient`.
/// - Kind: derived; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_value`] gives the value alone; [`curve_fit`] uses these derivatives.
pub fn curve_gradient<T: Float>(
    curve: Curve,
    p: &[T],
    x: T,
    grad: &mut [T],
) -> Result<T, Error<T>> {
    check_params(curve, p)?;
    check_x(curve, x)?;
    let n = curve.param_count();
    if grad.len() < n {
        return Err(invalid("grad", "must hold Curve::param_count entries"));
    }
    let mut g = [T::ZERO; MAX_P];
    let e = eval(curve, p, x, &mut g).ok_or_else(|| invalid("p", "not valid"))?;
    for (out, v) in grad.iter_mut().zip(g.iter().take(n)) {
        *out = *v;
    }
    Ok(e.f)
}

fn check_data<T: Float>(curve: Curve, x: &[T], y: &[T]) -> Result<(), Error<T>> {
    if x.len() != y.len() {
        return Err(invalid("y", "must have the length of x"));
    }
    if x.len() < curve.param_count() {
        return Err(invalid("x", "needs at least Curve::param_count points"));
    }
    for v in x {
        check_x(curve, *v)?;
    }
    if y.iter().any(|v| !v.is_finite()) {
        return Err(invalid("y", "must be finite"));
    }
    Ok(())
}

/// Sums for a least-squares line.
#[derive(Default)]
struct Line<T> {
    n: T,
    sx: T,
    sy: T,
    sxx: T,
    sxy: T,
}

impl<T: Float> Line<T> {
    fn new() -> Self {
        Self {
            n: T::ZERO,
            sx: T::ZERO,
            sy: T::ZERO,
            sxx: T::ZERO,
            sxy: T::ZERO,
        }
    }

    fn add(&mut self, x: T, y: T) {
        self.n = self.n + T::ONE;
        self.sx = self.sx + x;
        self.sy = self.sy + y;
        self.sxx = self.sxx + x * x;
        self.sxy = self.sxy + x * y;
    }

    /// Slope and intercept, or `None` for fewer than 2 points or equal abscissae.
    fn fit(&self) -> Option<(T, T)> {
        let den = self.n * self.sxx - self.sx * self.sx;
        if !(above(self.n, T::ONE) && above(den, T::ZERO)) {
            return None;
        }
        let slope = (self.n * self.sxy - self.sx * self.sy) / den;
        let icpt = (self.sy - slope * self.sx) / self.n;
        (slope.is_finite() && icpt.is_finite()).then_some((slope, icpt))
    }
}

fn no_curve<T: Float>() -> Error<T> {
    invalid("y", "the data has no curve in it")
}

/// The indices of the smallest and of the largest `x`.
fn extremes<T: Float>(x: &[T]) -> Option<(usize, usize)> {
    let mut it = x.iter().enumerate();
    let (i0, v0) = it.next()?;
    let (mut lo, mut hi, mut vlo, mut vhi) = (i0, i0, *v0, *v0);
    for (i, v) in it {
        if *v < vlo {
            (lo, vlo) = (i, *v);
        }
        if *v > vhi {
            (hi, vhi) = (i, *v);
        }
    }
    Some((lo, hi))
}

fn start_logistic<T: Float>(x: &[T], y: &[T], p: &mut [T]) -> Result<(), Error<T>> {
    let (lo, hi) = extremes(x).ok_or_else(no_curve)?;
    let a = y.get(lo).copied().ok_or_else(no_curve)?;
    let d = y.get(hi).copied().ok_or_else(no_curve)?;
    let span = a - d;
    let scale = a.abs().max(d.abs());
    if !above(span.abs(), T::from_f64(16.0) * T::EPSILON * scale) {
        return Err(no_curve());
    }
    let mut line = Line::new();
    let mut mean = T::ZERO;
    for (&xi, &yi) in x.iter().zip(y) {
        let lx = ln(xi);
        mean = mean + lx / T::from_len(x.len());
        let t = (yi - d) / span;
        if t > T::ZERO && t < T::ONE {
            line.add(lx, ln((T::ONE - t) / t));
        }
    }
    let (b, lc) = match line.fit() {
        Some((slope, icpt)) if slope > T::ZERO => (slope, -icpt / slope),
        _ => (T::ONE, mean),
    };
    let init = [a, b, lc, d, T::ONE];
    for (out, v) in p.iter_mut().zip(init) {
        *out = v;
    }
    Ok(())
}

fn start_mm<T: Float>(x: &[T], y: &[T], p: &mut [T]) -> Result<(), Error<T>> {
    let mut line = Line::new();
    let (mut ymax, mut xmean) = (T::ZERO, T::ZERO);
    for (&xi, &yi) in x.iter().zip(y) {
        if xi > T::ZERO && yi.abs() > T::ZERO {
            line.add(T::ONE / xi, T::ONE / yi);
        }
        if yi.abs() > ymax.abs() {
            ymax = yi;
        }
        xmean = xmean + xi / T::from_len(x.len());
    }
    if !above(ymax.abs(), T::ZERO) {
        return Err(no_curve());
    }
    let (vmax, km) = match line.fit() {
        Some((slope, icpt)) if icpt.abs() > T::ZERO && slope / icpt > T::ZERO => {
            (T::ONE / icpt, slope / icpt)
        }
        _ => (ymax + ymax, xmean),
    };
    for (out, v) in p.iter_mut().zip([vmax, ln(km)]) {
        *out = v;
    }
    Ok(())
}

/// Start values for a fit, computed from the data. Use them as the first guess of
/// [`curve_fit`].
///
/// `x` are concentrations, `y` the responses, `p` receives [`Curve::param_count`] values. The
/// plateaus come from the responses at the smallest and the largest concentration; the slope
/// factor and the half-response concentration from a line through the normalized responses
/// (see the module documentation). `g` starts at 1.
///
/// # Usage
///
/// Needs `x.len() == y.len()` of at least `Curve::param_count()` points, finite responses and
/// concentrations above 0. Data with no curve in it (equal plateau responses, or for
/// Michaelis-Menten all responses 0) gives an error.
///
/// # Errors
///
/// Returns `InvalidInput` for mismatched or too short data, a non-finite entry, an `x` outside
/// its range, a `p` that is too short, or (name `"y"`) data with no curve in it.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_start, Curve};
/// let x = [0.1_f64, 0.3, 1.0, 3.0, 10.0, 30.0];
/// let y = [9.9, 9.5, 7.0, 3.0, 0.6, 0.15];
/// let mut p = [0.0; 4];
/// curve_start(Curve::Logistic4, &x, &y, &mut p)?;
/// assert!(p[0] > p[3]);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_start`.
/// - Kind: algorithm; the method section states the derivation or definition.
/// - Status: open: start values come from line fits with no source named; the method is not yet traced to a work.
///
/// # See also
///
/// [`curve_fit`] refines the start values.
pub fn curve_start<T: Float>(curve: Curve, x: &[T], y: &[T], p: &mut [T]) -> Result<(), Error<T>> {
    check_data(curve, x, y)?;
    if p.len() < curve.param_count() {
        return Err(invalid("p", "must hold Curve::param_count entries"));
    }
    if curve.is_logistic() {
        start_logistic(x, y, p)
    } else {
        start_mm(x, y, p)
    }
}

/// The size of the work memory of [`curve_fit`] and [`curve_covariance`] for `m` points.
///
/// The result is in numbers of `T`, the maximum of what the fit and the covariance need.
///
/// # Usage
///
/// Allocate a slice of this length and give it to both functions.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_work_len, Curve};
/// assert!(curve_work_len(Curve::Logistic4, 8) >= 8 * 4);
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_work_len`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_fit`] and [`curve_covariance`] use the memory.
#[must_use]
pub fn curve_work_len(curve: Curve, m: usize) -> usize {
    let n = curve.param_count();
    let cov = m.saturating_mul(n).saturating_add(n * n + n);
    lm_work_len(m, n).max(cov)
}

fn check_weights<T: Float>(weights: &[T], m: usize) -> Result<(), Error<T>> {
    if weights.len() != m || weights.iter().any(|w| !w.is_finite() || *w < T::ZERO) {
        return Err(invalid(
            "weights",
            "must have one finite nonnegative entry per point",
        ));
    }
    Ok(())
}

/// Fits a calibration curve to measurements by weighted nonlinear least squares. Use it to
/// find the curve parameters of an assay.
///
/// Minimizes `1/2 sum w_i (f(x_i; p) - y_i)^2` with
/// [`levenberg_marquardt_weighted`] and the analytic
/// derivatives of [`curve_gradient`]. `p` holds the start values (see [`curve_start`]) and
/// receives the best parameters. The returned cost is the minimum, in squared response units
/// times the weight units.
///
/// # Usage
///
/// Pass `weights` of ones for an unweighted fit. Give `work` at least
/// [`curve_work_len`]`(curve, x.len())` entries. Afterwards call [`curve_covariance`] with the
/// returned `value` as the cost. For a plain call use `Options::default()`.
///
/// # Errors
///
/// Returns `InvalidInput` for mismatched or short data, an `x` outside its range, bad `weights`
/// (name `"weights"`), a bad `p`, bad options or a short `work`; `NonFiniteValue` when the
/// start values give a non-finite response; `IterationLimit` with the best parameters in `p`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_fit, curve_start, curve_work_len, curve_value, Curve};
/// use ricemath_optim_small::Options;
/// let truth = [1.0_f64, 1.2, 0.5, 9.0];
/// let x = [0.05, 0.1, 0.3, 0.6, 1.0, 2.0, 5.0, 12.0, 30.0];
/// let mut y = [0.0; 9];
/// for (yi, xi) in y.iter_mut().zip(x) {
///     *yi = curve_value(Curve::Logistic4, &truth, xi)?;
/// }
/// let mut p = [0.0; 4];
/// curve_start(Curve::Logistic4, &x, &y, &mut p)?;
/// let mut work = vec![0.0; curve_work_len(Curve::Logistic4, 9)];
/// curve_fit(Curve::Logistic4, &x, &y, &[1.0; 9], &mut p, &Options::default(), &mut work)?;
/// assert!((p[1] - 1.2).abs() < 1e-6);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_fit`.
/// - Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; locator: missing; see-also; not read.
/// - Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; locator: missing; see-also; not read.
/// - Status: open: weighted Levenberg-Marquardt fit; the cited papers were not read (locator missing).
///
/// # See also
///
/// [`curve_start`] gives the start values; [`curve_covariance`] gives the parameter covariance.
pub fn curve_fit<T: Float>(
    curve: Curve,
    x: &[T],
    y: &[T],
    weights: &[T],
    p: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    check_data(curve, x, y)?;
    check_weights(weights, x.len())?;
    if p.len() != curve.param_count() {
        return Err(invalid("p", "length must equal Curve::param_count"));
    }
    let n = curve.param_count();
    let resid = |q: &[T], r: &mut [T]| {
        let mut g = [T::ZERO; MAX_P];
        for ((ri, &xi), &yi) in r.iter_mut().zip(x).zip(y) {
            *ri = eval(curve, q, xi, &mut g).map_or(T::NAN, |e| e.f) - yi;
        }
    };
    let jac = |q: &[T], j: &mut [T]| {
        let mut g = [T::ZERO; MAX_P];
        for (row, &xi) in j.chunks_exact_mut(n).zip(x) {
            let ok = eval(curve, q, xi, &mut g).is_some();
            for (out, v) in row.iter_mut().zip(g) {
                *out = if ok { v } else { T::NAN };
            }
        }
    };
    levenberg_marquardt_weighted(resid, jac, weights, p, x.len(), options, work)
}

/// The covariance matrix of the fitted parameters.
///
/// Builds the weighted Jacobian at `p` and calls [`covariance`](fn@crate::covariance) with the
/// cost of the fit, so the residual variance is estimated from the fit. `cov` receives the
/// `n * n` row-major matrix, `n = curve.param_count()`; entry `(i, j)` has the units of
/// parameter `i` times parameter `j` (the parameter `ln c` is dimensionless).
///
/// # Usage
///
/// Pass the same `x` and `weights` as the fit, the fitted `p`, the `value` of the returned
/// [`Minimum`] as `cost`, `cov` of at least `n * n` entries and `work` of at least
/// [`curve_work_len`]`(curve, x.len())` entries. It needs `x.len() > n`.
///
/// # Errors
///
/// Returns `InvalidInput` for bad data, weights, `p`, a short `cov` or `work`, and
/// `NotPositiveDefinite` when the parameters cannot be told apart by the data.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_covariance, curve_work_len, Curve};
/// let p = [0.0_f64, 1.0, 0.0, 1.0];
/// let x = [0.1, 0.5, 1.0, 2.0, 8.0, 20.0];
/// let mut cov = [0.0; 16];
/// let mut work = vec![0.0; curve_work_len(Curve::Logistic4, 6)];
/// curve_covariance(Curve::Logistic4, &x, &[1.0; 6], &p, 0.01, &mut cov, &mut work)?;
/// assert!(cov[0] > 0.0);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_covariance`.
/// - Kind: derived; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_fit`] gives the parameters and the cost; [`curve_inverse_u`] uses the matrix.
pub fn curve_covariance<T: Float>(
    curve: Curve,
    x: &[T],
    weights: &[T],
    p: &[T],
    cost: T,
    cov: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
    check_params(curve, p)?;
    check_weights(weights, x.len())?;
    let (m, n) = (x.len(), curve.param_count());
    let (jac, rest) = work
        .split_at_mut_checked(m.saturating_mul(n))
        .ok_or_else(|| invalid("work", "must hold curve_work_len entries"))?;
    let mut g = [T::ZERO; MAX_P];
    for ((row, &xi), &w) in jac.chunks_exact_mut(n).zip(x).zip(weights) {
        check_x(curve, xi)?;
        eval(curve, p, xi, &mut g).ok_or_else(|| invalid("p", "not valid"))?;
        for (out, v) in row.iter_mut().zip(g) {
            *out = v * w.sqrt();
        }
    }
    covariance(jac, m, n, cost, cov, rest)
}

fn check_cov<T: Float>(curve: Curve, cov: &[T]) -> Result<(), Error<T>> {
    let n = curve.param_count();
    if cov.len() < n * n || cov.iter().any(|v| !v.is_finite()) {
        return Err(invalid("cov", "must hold n * n finite entries"));
    }
    Ok(())
}

/// `v^T cov v` for the first `n` entries of `v`.
fn quad_form<T: Float>(cov: &[T], n: usize, v: &[T; MAX_P]) -> T {
    let mut s = T::ZERO;
    for (ci, vi) in cov.chunks_exact(n).zip(v) {
        for (cij, vj) in ci.iter().zip(v) {
            s = s + *vi * *cij * *vj;
        }
    }
    s.max(T::ZERO)
}

/// The value of a curve at a concentration and its first-order standard uncertainty from the
/// parameter covariance.
///
/// Returns `(f, sd)` with `sd^2 = g^T cov g`, `g` the derivatives of [`curve_gradient`]. The
/// uncertainty is of the curve, not of a new measurement.
///
/// # Usage
///
/// Use the covariance of [`curve_covariance`], `cov` of at least `n * n` finite entries.
///
/// # Errors
///
/// The errors of [`curve_value`], and `InvalidInput` for a bad `cov`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_value_u, Curve};
/// let p = [2.0_f64, 1.0, 0.0, 0.0];
/// let mut cov = [0.0; 16];
/// cov[0] = 0.04;
/// let (y, sd) = curve_value_u(Curve::Logistic4, &p, &cov, 1.0)?;
/// assert!((y - 1.0).abs() < 1e-14 && (sd - 0.1).abs() < 1e-14);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_value_u`.
/// - Kind: derived; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_value`] gives the value alone.
pub fn curve_value_u<T: Float>(curve: Curve, p: &[T], cov: &[T], x: T) -> Result<(T, T), Error<T>> {
    check_params(curve, p)?;
    check_x(curve, x)?;
    check_cov(curve, cov)?;
    let mut g = [T::ZERO; MAX_P];
    let e = eval(curve, p, x, &mut g).ok_or_else(|| invalid("p", "not valid"))?;
    Ok((e.f, quad_form(cov, curve.param_count(), &g).sqrt()))
}

/// The concentration at the normalized response `t`, `0 < t < 1`.
fn inverse_t<T: Float>(curve: Curve, p: &[T], t: T) -> Result<T, Error<T>> {
    let lx = match (curve, p) {
        (Curve::MichaelisMenten, &[_, lk]) => lk + ln(t / (T::ONE - t)),
        (Curve::Logistic4, &[_, b, lc, _]) => lc + ln((T::ONE - t) / t) / b,
        (Curve::Logistic5, &[_, b, lc, _, gam]) => lc + ln(exp_m1(-ln(t) / gam)) / b,
        _ => return Err(invalid("p", "length must equal Curve::param_count")),
    };
    Ok(lx.exp())
}

/// The normalized response of the signal `y`: 0 at the plateau `d` (0 for Michaelis-Menten)
/// and 1 at the plateau `a` (`vmax`). A signal on or outside a plateau is an error.
fn normalized<T: Float>(curve: Curve, p: &[T], y: T) -> Result<T, Error<T>> {
    check_params(curve, p)?;
    if !y.is_finite() {
        return Err(invalid("y", "must be finite"));
    }
    let (low, high) = match (curve, p) {
        (Curve::MichaelisMenten, &[vmax, _]) => (T::ZERO, vmax),
        (_, &[a, _, _, d, ..]) => (d, a),
        _ => return Err(invalid("p", "length must equal Curve::param_count")),
    };
    let t = (y - low) / (high - low);
    if t > T::ZERO && t < T::ONE {
        Ok(t)
    } else {
        Err(invalid("y", "the signal is outside the two plateaus"))
    }
}

/// The concentration that gives a signal: the inverse of the curve. Use it to read the
/// concentration of a sample from its measured response.
///
/// The signal `y` must lie strictly between the two plateaus (`d` and `a`; for
/// Michaelis-Menten 0 and `vmax`). The result is in the concentration units of the fit.
///
/// # Usage
///
/// Call it with the fitted `p`. A signal on or outside a plateau has no concentration and gives
/// an error, not a number. For the uncertainty use [`curve_inverse_u`].
///
/// # Errors
///
/// Returns `InvalidInput` for a bad `p`, a non-finite `y`, or (name `"y"`) a signal outside the
/// two plateaus or equal to one of them.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_inverse, curve_value, Curve};
/// let p = [0.1_f64, 1.3, 0.7, 4.0];
/// let y = curve_value(Curve::Logistic4, &p, 2.5)?;
/// let x = curve_inverse(Curve::Logistic4, &p, y)?;
/// assert!((x - 2.5).abs() < 1e-12);
/// assert!(curve_inverse(Curve::Logistic4, &p, 5.0).is_err());
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_inverse`.
/// - Kind: derived; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_inverse_u`] adds the uncertainty; [`curve_half_response`] is the case `t = 1/2`.
pub fn curve_inverse<T: Float>(curve: Curve, p: &[T], y: T) -> Result<T, Error<T>> {
    let t = normalized(curve, p, y)?;
    inverse_t(curve, p, t)
}

/// The concentration that gives a signal, with its first-order standard uncertainty.
///
/// Returns `(x, sd)`. With `dx/dp = -(df/dp)/(df/dx)` and `dx/dy = 1/(df/dx)` at `x`,
/// `sd^2 = (dx/dp)^T cov (dx/dp) + (sigma_y dx/dy)^2`. `sigma_y` is the standard uncertainty of
/// the signal, in response units. The rule is first order: it is poor near a plateau.
///
/// # Usage
///
/// Use `cov` from [`curve_covariance`] (`n * n` entries). Pass `sigma_y = 0` to leave out the
/// measurement noise of the sample.
///
/// # Errors
///
/// The errors of [`curve_inverse`], and `InvalidInput` for a bad `cov`, or a `sigma_y` that is
/// negative or non-finite.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_inverse_u, Curve};
/// let p = [0.0_f64, 1.0, 0.0, 10.0];
/// let cov = [0.0; 16];
/// // y = 5 is the half response, x = 1; df/dx = -2.5, so sd = 0.5 / 2.5.
/// let (x, sd) = curve_inverse_u(Curve::Logistic4, &p, &cov, 5.0, 0.5)?;
/// assert!((x - 1.0).abs() < 1e-14 && (sd - 0.2).abs() < 1e-14);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_inverse_u`.
/// - Kind: derived; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_inverse`] gives the concentration alone.
pub fn curve_inverse_u<T: Float>(
    curve: Curve,
    p: &[T],
    cov: &[T],
    y: T,
    sigma_y: T,
) -> Result<(T, T), Error<T>> {
    let x = curve_inverse(curve, p, y)?;
    check_cov(curve, cov)?;
    if !(sigma_y.is_finite() && sigma_y.abs() >= T::ZERO && !above(T::ZERO, sigma_y)) {
        return Err(invalid("sigma_y", "must be finite and not negative"));
    }
    let mut g = [T::ZERO; MAX_P];
    let e = eval(curve, p, x, &mut g).ok_or_else(|| invalid("p", "not valid"))?;
    if !(above(e.dfdx.abs(), T::ZERO) && e.dfdx.is_finite()) {
        return Err(invalid("y", "the curve is flat at this signal"));
    }
    let mut dxdp = [T::ZERO; MAX_P];
    for (out, v) in dxdp.iter_mut().zip(g) {
        *out = -v / e.dfdx;
    }
    let noise = sigma_y / e.dfdx;
    let var = quad_form(cov, curve.param_count(), &dxdp) + noise * noise;
    Ok((x, var.sqrt()))
}

/// The concentration at half response: where the curve is halfway between its two plateaus.
///
/// For the four-parameter curve and Michaelis-Menten it is `c` and `km`. For the
/// five-parameter curve it is `ln x = ln c + ln(2^(1/g) - 1) / b`.
///
/// # Usage
///
/// Call it with the fitted `p`; the result is in concentration units and is always above 0.
///
/// # Errors
///
/// Returns `InvalidInput` for a bad `p`, or when the two plateaus are equal.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_half_response, Curve};
/// let p = [0.0_f64, 2.0, 2.0_f64.ln(), 1.0];
/// let c = curve_half_response(Curve::Logistic4, &p)?;
/// assert!((c - 2.0).abs() < 1e-14);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_half_response`.
/// - Kind: derived; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_half_response_u`] adds the uncertainty; [`curve_inverse`] solves for any signal.
pub fn curve_half_response<T: Float>(curve: Curve, p: &[T]) -> Result<T, Error<T>> {
    check_params(curve, p)?;
    if let (true, Some(a), Some(d)) = (curve.is_logistic(), p.first(), p.get(3)) {
        if !above((*a - *d).abs(), T::ZERO) {
            return Err(invalid("p", "the two plateaus must differ"));
        }
    }
    inverse_t(curve, p, T::HALF)
}

/// The concentration at half response with its first-order standard uncertainty from the
/// parameter covariance.
///
/// Returns `(x, sd)` with `sd = x * sqrt(h^T cov h)`, where `h` holds the derivatives of
/// `ln x` with respect to the parameters: `ln x = ln c` (four-parameter),
/// `ln c + ln(2^(1/g) - 1) / b` (five-parameter), `ln km` (Michaelis-Menten).
///
/// # Usage
///
/// Use `cov` from [`curve_covariance`].
///
/// # Errors
///
/// The errors of [`curve_half_response`], and `InvalidInput` for a bad `cov`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::calibration::{curve_half_response_u, Curve};
/// let p = [5.0_f64, 3.0];
/// let mut cov = [0.0; 4];
/// cov[3] = 0.01; // variance of ln km
/// let (km, sd) = curve_half_response_u(Curve::MichaelisMenten, &p, &cov)?;
/// assert!((km - 3.0_f64.exp()).abs() < 1e-12);
/// assert!((sd - 0.1 * km).abs() < 1e-12);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_half_response_u`.
/// - Kind: derived; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_half_response`] gives the concentration alone.
pub fn curve_half_response_u<T: Float>(
    curve: Curve,
    p: &[T],
    cov: &[T],
) -> Result<(T, T), Error<T>> {
    let x = curve_half_response(curve, p)?;
    check_cov(curve, cov)?;
    let mut h = [T::ZERO; MAX_P];
    match (curve, p) {
        (Curve::MichaelisMenten, _) => h[1] = T::ONE,
        (Curve::Logistic4, _) => h[2] = T::ONE,
        (_, &[_, b, _, _, gam]) => {
            let r = (ln(T::TWO) / gam).exp();
            let lr = ln(r - T::ONE);
            h[1] = -lr / (b * b);
            h[2] = T::ONE;
            h[4] = -r * ln(T::TWO) / (gam * gam * (r - T::ONE) * b);
        }
        _ => return Err(invalid("p", "length must equal Curve::param_count")),
    }
    Ok((x, x * quad_form(cov, curve.param_count(), &h).sqrt()))
}
