//! Curve fits with errors in x and in y (orthogonal distance regression), also called total
//! least squares.
//!
//! Row `OPTIM-FIT-WITH-ERRORS-IN-BOTH-AXES-RS`; tests are in `tests/odr.rs`, the reference
//! values come from `tools/oracle/gen_odr.py` (mpmath, full sum minimized over beta and all
//! corrections).
//!
//! ```text
//! pub fn odr_fit<T, F, D>(model: F, deriv: D, data: &OdrData<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
//! pub fn odr_fit_cov<T, F, D>(model: F, deriv: D, data: &OdrDataCov<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
//! pub fn odr_fit_fd<T, F>(model: F, data: &OdrData<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
//! pub fn odr_fit_implicit<T, F, D>(model: F, deriv: D, data: &OdrData<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
//! pub fn odr_fixed<T, F, D>(model: F, deriv: D, data: &OdrData<'_, T>, limits: &OdrLimits<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
//! pub const fn odr_work_len(n: usize, p: usize, m: usize, q: usize) -> usize
//! ```
//!
//! Method (derived for the task text by linear least squares with a constraint; the general
//! idea is in the Deming and York papers, `read: none`). The true point of data point `i` is
//! `x_i + delta_i`; `y_i - f(x_i + delta_i, beta)` is the error of y. With `X = df/dx` and
//! `G = df/dbeta` taken at `x_i + delta_i`:
//!
//! ```text
//! u     = y - f(x + delta, beta) + X delta
//! Omega = Syy + X Sxx X' - X Sxy - Sxy' X'
//! delta = (Sxx X' - Sxy) Omega^-1 u       (repeat at fixed beta, at most 50 times)
//! S     = sum u' Omega^-1 u
//! A = sum G' Omega^-1 G,  g = sum G' Omega^-1 u,  (A + lambda diag A) step = g
//! ```
//!
//! A step is accepted when `S` does not grow (`lambda` / 10), else `lambda` * 10. The
//! covariance of beta is `A^-1` at the end. `Omega` and `A` are factored by Cholesky; a
//! matrix of a point that is not positive definite gives `NotPositiveDefinite` with the
//! number of the point in `column`.

use crate::Stop;
use crate::error::invalid;
use crate::linalg::{cholesky_factor, cholesky_inverse, cholesky_solve};
use crate::{Error, Float, Options};

/// The largest number of parameters.
const MAX_P: usize = 32;
/// The largest number of x values (and of y values) of a point.
const MAX_M: usize = 8;
/// The largest number of responses of a point.
const MAX_Q: usize = 8;
/// The largest number of corrections of one point at a fixed beta.
const INNER: u32 = 50;

/// The data of a fit with standard deviations. All slices are row-major, one row per point.
#[derive(Clone, Copy, Debug)]
pub struct OdrData<'a, T> {
    /// The number of points.
    pub n: usize,
    /// The number of x values of a point (1 to 8).
    pub m: usize,
    /// The number of y values of a point (1 to 8; the implicit fit uses 1).
    pub q: usize,
    /// The x values, `n * m`, in the units of x.
    pub x: &'a [T],
    /// The y values, `n * q`, in the units of y (the implicit fit ignores them).
    pub y: &'a [T],
    /// The standard deviations of x, `n * m`; 0 is allowed.
    pub sigma_x: &'a [T],
    /// The standard deviations of y, `n * q`; 0 is allowed (the implicit fit ignores them).
    pub sigma_y: &'a [T],
}

/// The data of a fit with a full covariance matrix for each point.
#[derive(Clone, Copy, Debug)]
pub struct OdrDataCov<'a, T> {
    /// The number of points.
    pub n: usize,
    /// The number of x values of a point (1 to 8).
    pub m: usize,
    /// The number of y values of a point (1 to 8).
    pub q: usize,
    /// The x values, `n * m`.
    pub x: &'a [T],
    /// The y values, `n * q`.
    pub y: &'a [T],
    /// One symmetric matrix of side `m + q` for each point, row-major, in the order
    /// `[Sxx Sxy; Sxy' Syy]` (variances in squared units).
    pub cov: &'a [T],
}

/// A mask of fixed parameters and bounds, for [`odr_fixed`]. Each part is optional.
#[derive(Clone, Copy, Debug, Default)]
pub struct OdrLimits<'a, T> {
    /// `true` keeps the parameter at its start value (length `p`).
    pub fixed: Option<&'a [bool]>,
    /// Lower bounds (length `p`); use `-infinity` for none.
    pub lower: Option<&'a [T]>,
    /// Upper bounds (length `p`); use `infinity` for none.
    pub upper: Option<&'a [T]>,
}

/// The slices that the fit writes: the corrections and the covariance.
#[derive(Debug)]
pub struct OdrOut<'a, T> {
    /// The corrections `delta` of x, `n * m`, row-major.
    pub delta: &'a mut [T],
    /// The covariance of beta from the given errors (`A^-1`), `p * p`, row-major. Rows and
    /// columns of fixed parameters are 0. It is NaN when `A` is singular.
    pub cov: &'a mut [T],
}

/// The scalar results of a fit.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct OdrOutcome<T> {
    /// The sum of squares `S`.
    pub s: T,
    /// The degrees of freedom `n q - p` (`p` without the fixed parameters).
    pub dof: usize,
    /// `S / dof`, NaN when `dof` is 0. Multiply `cov` by it to scale the covariance.
    pub scale: T,
    /// The iterations made.
    pub iterations: u32,
    /// The calls of the model.
    pub evaluations: u32,
    /// Why the method stopped.
    pub stop: Stop,
}

/// How the errors are given.
#[derive(Clone, Copy)]
enum Errs<'a, T> {
    Sigma(&'a [T], &'a [T]),
    Full(&'a [T]),
}

/// The problem, as the core sees it.
#[derive(Clone, Copy)]
struct Prob<'a, T> {
    n: usize,
    m: usize,
    q: usize,
    p: usize,
    x: &'a [T],
    y: &'a [T],
    errs: Errs<'a, T>,
    implicit: bool,
}

/// The work memory of one point.
struct Scr<'a, T> {
    sxx: &'a mut [T],
    syy: &'a mut [T],
    sxy: &'a mut [T],
    xd: &'a mut [T],
    gm: &'a mut [T],
    wg: &'a mut [T],
    om: &'a mut [T],
    u: &'a mut [T],
    v: &'a mut [T],
    fv: &'a mut [T],
    xt: &'a mut [T],
    dn: &'a mut [T],
    k: &'a mut [T],
}

fn at<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::ZERO)
}

fn put<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(e) = s.get_mut(i) {
        *e = v;
    }
}

fn add<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(e) = s.get_mut(i) {
        *e = *e + v;
    }
}

/// The work length `n m` (trial corrections), `2 p p + 4 p` (`A`, its factor, `g`, step,
/// trial beta, mask) and the memory of one point.
///
/// # Usage
///
/// Allocate this many values before a call of any ODR function. `n` is the number of points,
/// `p` the parameters, `m` the x values and `q` the y values of a point. Saturates on
/// overflow. Layout: `n m + 2 p p + 4 p + (m m + 2 q q + 3 m q + 2 q p + 3 q + 2 m)`.
///
/// # Errors
/// None; this function does not validate the sizes.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_optim_small::odr::odr_work_len(10, 2, 1, 1), 41);
/// ```
///
/// # See also
///
/// [`odr_fit`], [`odr_fit_cov`], [`odr_fit_fd`], [`odr_fit_implicit`] and [`odr_fixed`].
#[must_use]
pub const fn odr_work_len(n: usize, p: usize, m: usize, q: usize) -> usize {
    let point = m * m + 2 * q * q + 3 * m * q + 2 * q * p + 3 * q + 2 * m;
    n.saturating_mul(m)
        .saturating_add(p.saturating_mul(p).saturating_mul(2))
        .saturating_add(p.saturating_mul(4))
        .saturating_add(point)
}

fn take<'a, T>(w: &mut &'a mut [T], len: usize) -> &'a mut [T] {
    let all = core::mem::take(w);
    let (a, b) = all.split_at_mut(len.min(all.len()));
    *w = b;
    a
}

fn split_point<'a, T>(w: &mut &'a mut [T], m: usize, q: usize, p: usize) -> Scr<'a, T> {
    Scr {
        sxx: take(w, m * m),
        syy: take(w, q * q),
        sxy: take(w, m * q),
        xd: take(w, q * m),
        gm: take(w, q * p),
        wg: take(w, q * p),
        om: take(w, q * q),
        u: take(w, q),
        v: take(w, q),
        fv: take(w, q),
        xt: take(w, m),
        dn: take(w, m),
        k: take(w, m * q),
    }
}

/// Fills `sxx`, `syy`, `sxy` of point `i`.
fn fill_cov<T: Float>(pr: &Prob<'_, T>, i: usize, s: &mut Scr<'_, T>) {
    let (m, q) = (pr.m, pr.q);
    match pr.errs {
        Errs::Sigma(sx, sy) => {
            s.sxx.fill(T::ZERO);
            s.syy.fill(T::ZERO);
            s.sxy.fill(T::ZERO);
            for a in 0..m {
                let v = at(sx, i * m + a);
                put(s.sxx, a * m + a, v * v);
            }
            for b in 0..q {
                let v = if pr.implicit { T::ZERO } else { at(sy, i * q + b) };
                put(s.syy, b * q + b, v * v);
            }
        }
        Errs::Full(c) => {
            let side = m + q;
            let base = i * side * side;
            for a in 0..m {
                for c2 in 0..m {
                    put(s.sxx, a * m + c2, at(c, base + a * side + c2));
                }
                for b in 0..q {
                    put(s.sxy, a * q + b, at(c, base + a * side + m + b));
                }
            }
            for b in 0..q {
                for c2 in 0..q {
                    put(s.syy, b * q + c2, at(c, base + (m + b) * side + m + c2));
                }
            }
        }
    }
}

/// `K = Sxx X' - Sxy` (`m` by `q`) and the lower `Omega`, factored.
fn build_omega<T: Float>(pr: &Prob<'_, T>, i: usize, s: &mut Scr<'_, T>) -> Result<(), Error<T>> {
    let (m, q) = (pr.m, pr.q);
    for a in 0..m {
        for b in 0..q {
            let mut t = -at(s.sxy, a * q + b);
            for c in 0..m {
                t = t + at(s.sxx, a * m + c) * at(s.xd, b * m + c);
            }
            put(s.k, a * q + b, t);
        }
    }
    for b in 0..q {
        for c in 0..q {
            let mut t = at(s.syy, b * q + c);
            for a in 0..m {
                t = t + at(s.xd, b * m + a) * at(s.k, a * q + c);
                t = t - at(s.xd, c * m + a) * at(s.sxy, a * q + b);
            }
            put(s.om, b * q + c, t);
        }
    }
    match cholesky_factor(s.om, q) {
        Ok(()) => Ok(()),
        Err(_) => Err(Error::NotPositiveDefinite { column: i }),
    }
}

/// The linearization of point `i` at `delta`: `u`, the factor of `Omega`, `v = Omega^-1 u`,
/// `G`, `X`, `K`.
fn linearize<T, F, D>(
    pr: &Prob<'_, T>,
    i: usize,
    beta: &[T],
    delta: &[T],
    s: &mut Scr<'_, T>,
    cb: &mut (F, D),
    evals: &mut u32,
) -> Result<(), Error<T>>
where
    T: Float,
    F: FnMut(&[T], &[T], &mut [T]),
    D: FnMut(&[T], &[T], &mut [T], &mut [T]),
{
    let (m, q) = (pr.m, pr.q);
    for a in 0..m {
        put(s.xt, a, at(pr.x, i * m + a) + at(delta, a));
    }
    (cb.0)(s.xt, beta, s.fv);
    (cb.1)(s.xt, beta, s.gm, s.xd);
    *evals += 1;
    let bad = s.fv.iter().chain(s.gm.iter()).chain(s.xd.iter()).any(|v| !v.is_finite());
    if bad {
        return Err(Error::NonFiniteValue { evaluations: *evals });
    }
    for b in 0..q {
        let y = if pr.implicit { T::ZERO } else { at(pr.y, i * q + b) };
        let mut t = y - at(s.fv, b);
        for a in 0..m {
            t = t + at(s.xd, b * m + a) * at(delta, a);
        }
        put(s.u, b, t);
        put(s.v, b, t);
    }
    build_omega(pr, i, s)?;
    cholesky_solve(s.om, q, s.v)
}

/// Solves the corrections of point `i` at a fixed `beta` and returns the term of `S`.
fn point_solve<T, F, D>(
    pr: &Prob<'_, T>,
    i: usize,
    beta: &[T],
    delta: &mut [T],
    s: &mut Scr<'_, T>,
    cb: &mut (F, D),
    evals: &mut u32,
) -> Result<T, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &[T], &mut [T]),
    D: FnMut(&[T], &[T], &mut [T], &mut [T]),
{
    let (m, q) = (pr.m, pr.q);
    let tol = T::EPSILON * T::from_f64(16.0);
    for _ in 0..INNER {
        linearize(pr, i, beta, delta, s, cb, evals)?;
        let mut same = true;
        for a in 0..m {
            let mut t = T::ZERO;
            for b in 0..q {
                t = t + at(s.k, a * q + b) * at(s.v, b);
            }
            put(s.dn, a, t);
            let old = at(delta, a);
            same = same && (t - old).abs() <= tol * (at(pr.x, i * m + a).abs() + t.abs());
        }
        for a in 0..m {
            put(delta, a, at(s.dn, a));
        }
        if same {
            break;
        }
    }
    linearize(pr, i, beta, delta, s, cb, evals)?;
    let mut sum = T::ZERO;
    for b in 0..q {
        sum = sum + at(s.u, b) * at(s.v, b);
    }
    Ok(sum)
}

/// Adds `G' Omega^-1 G` to `a` and `G' Omega^-1 u` to `g` (uses the factor in `s.om`).
fn accumulate<T: Float>(pr: &Prob<'_, T>, s: &mut Scr<'_, T>, a: &mut [T], g: &mut [T]) {
    let (p, q) = (pr.p, pr.q);
    let mut col = [T::ZERO; MAX_Q];
    for j in 0..p {
        for (b, c) in col.iter_mut().enumerate().take(q) {
            *c = at(s.gm, b * p + j);
        }
        let colv = col.get_mut(..q).unwrap_or(&mut []);
        if cholesky_solve(s.om, q, colv).is_err() {
            continue;
        }
        for (b, c) in colv.iter().enumerate() {
            put(s.wg, b * p + j, *c);
        }
    }
    for j in 0..p {
        for l in 0..p {
            for b in 0..q {
                add(a, j * p + l, at(s.gm, b * p + j) * at(s.wg, b * p + l));
            }
        }
        for b in 0..q {
            add(g, j, at(s.gm, b * p + j) * at(s.v, b));
        }
    }
}

/// `S` over all points at `beta`; with `acc` also `A` and `g`.
fn total<T, F, D>(
    pr: &Prob<'_, T>,
    beta: &[T],
    delta: &mut [T],
    s: &mut Scr<'_, T>,
    cb: &mut (F, D),
    evals: &mut u32,
    mut acc: Option<(&mut [T], &mut [T])>,
) -> Result<T, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &[T], &mut [T]),
    D: FnMut(&[T], &[T], &mut [T], &mut [T]),
{
    if let Some((a, g)) = acc.as_mut() {
        a.fill(T::ZERO);
        g.fill(T::ZERO);
    }
    let mut sum = T::ZERO;
    for (i, d) in delta.chunks_exact_mut(pr.m).enumerate().take(pr.n) {
        fill_cov(pr, i, s);
        sum = sum + point_solve(pr, i, beta, d, s, cb, evals)?;
        if let Some((a, g)) = acc.as_mut() {
            accumulate(pr, s, a, g);
        }
    }
    Ok(sum)
}

/// The limits of the free parameters.
#[derive(Clone, Copy)]
struct Lim<'a, T> {
    fixed: Option<&'a [bool]>,
    lower: Option<&'a [T]>,
    upper: Option<&'a [T]>,
}

impl<T: Float> Lim<'_, T> {
    fn is_fixed(&self, i: usize) -> bool {
        self.fixed.and_then(|f| f.get(i)).copied().unwrap_or(false)
    }

    fn lo(&self, i: usize) -> T {
        self.lower.and_then(|f| f.get(i)).copied().unwrap_or(-T::INFINITY)
    }

    fn hi(&self, i: usize) -> T {
        self.upper.and_then(|f| f.get(i)).copied().unwrap_or(T::INFINITY)
    }

    /// A parameter that cannot move now: fixed, or at a bound with the step pointing out.
    fn frozen(&self, i: usize, beta: T, g: T) -> bool {
        self.is_fixed(i) || (beta <= self.lo(i) && g < T::ZERO) || (beta >= self.hi(i) && g > T::ZERO)
    }

    fn clamp(&self, i: usize, v: T) -> T {
        v.max(self.lo(i)).min(self.hi(i))
    }
}

/// The state of the loop that is not the point memory.
struct Mem<'a, T> {
    a: &'a mut [T],
    l: &'a mut [T],
    g: &'a mut [T],
    step: &'a mut [T],
    bt: &'a mut [T],
    rhs: &'a mut [T],
    dtrial: &'a mut [T],
}

/// Writes the damped system with frozen rows as identity rows and solves it.
/// Returns `false` when the matrix is not positive definite.
fn damped_step<T: Float>(mem: &mut Mem<'_, T>, p: usize, lambda: T, lim: &Lim<'_, T>, beta: &[T]) -> bool {
    for i in 0..p {
        let frozen = lim.frozen(i, at(beta, i), at(mem.g, i));
        for j in 0..p {
            let v = if frozen || lim.frozen(j, at(beta, j), at(mem.g, j)) {
                if i == j { T::ONE } else { T::ZERO }
            } else if i == j {
                at(mem.a, i * p + j) * (T::ONE + lambda)
            } else {
                at(mem.a, i * p + j)
            };
            put(mem.l, i * p + j, v);
        }
        put(mem.rhs, i, if frozen { T::ZERO } else { at(mem.g, i) });
    }
    if cholesky_factor(mem.l, p).is_err() {
        return false;
    }
    for i in 0..p {
        put(mem.step, i, at(mem.rhs, i));
    }
    cholesky_solve(mem.l, p, mem.step).is_ok()
}

/// The covariance `A^-1` of the free parameters into `cov`; NaN when `A` is singular.
fn finish_cov<T: Float>(mem: &mut Mem<'_, T>, p: usize, lim: &Lim<'_, T>, cov: &mut [T]) {
    for i in 0..p {
        for j in 0..p {
            let keep = !lim.is_fixed(i) && !lim.is_fixed(j);
            let v = if keep {
                at(mem.a, i * p + j)
            } else if i == j {
                T::ONE
            } else {
                T::ZERO
            };
            put(mem.l, i * p + j, v);
        }
    }
    let ok = cholesky_factor(mem.l, p).is_ok() && cholesky_inverse(mem.l, p, cov).is_ok();
    for i in 0..p {
        for j in 0..p {
            if !ok {
                put(cov, i * p + j, T::NAN);
            } else if lim.is_fixed(i) || lim.is_fixed(j) {
                put(cov, i * p + j, T::ZERO);
            }
        }
    }
}

/// The checks of the sizes and values; returns the number of free parameters.
fn check<T: Float>(
    pr: &Prob<'_, T>,
    beta: &[T],
    out: &OdrOut<'_, T>,
    lim: &Lim<'_, T>,
    options: &Options<T>,
    work: usize,
) -> Result<usize, Error<T>> {
    let (n, p, m, q) = (pr.n, pr.p, pr.m, pr.q);
    if !(1..=MAX_P).contains(&p) {
        return Err(invalid("beta", "must have 1 to 32 values"));
    }
    if !(1..=MAX_M).contains(&m) {
        return Err(invalid("m", "must be 1 to 8"));
    }
    if !(1..=MAX_Q).contains(&q) {
        return Err(invalid("q", "must be 1 to 8"));
    }
    if n == 0 || n.saturating_mul(q) < p {
        return Err(invalid("n", "must give n q >= p"));
    }
    check_data(pr)?;
    if beta.iter().any(|v| !v.is_finite()) {
        return Err(invalid("beta", "must be finite"));
    }
    if out.delta.len() < n * m {
        return Err(invalid("delta", "must have n m values"));
    }
    if out.cov.len() < p * p {
        return Err(invalid("cov", "must have p p values"));
    }
    check_limits(p, lim)?;
    options.validate()?;
    if work < odr_work_len(n, p, m, q) {
        return Err(invalid("work", "shorter than odr_work_len"));
    }
    Ok(p - (0..p).filter(|&i| lim.is_fixed(i)).count())
}

fn check_limits<T: Float>(p: usize, lim: &Lim<'_, T>) -> Result<(), Error<T>> {
    if lim.fixed.is_some_and(|f| f.len() != p) {
        return Err(invalid("fixed", "must have p values"));
    }
    if lim.lower.is_some_and(|f| f.len() != p || f.iter().any(|v| v.is_nan())) {
        return Err(invalid("lower", "must have p values, none NaN"));
    }
    if lim.upper.is_some_and(|f| f.len() != p || f.iter().any(|v| v.is_nan())) {
        return Err(invalid("upper", "must have p values, none NaN"));
    }
    if (0..p).any(|i| lim.lo(i) > lim.hi(i)) {
        return Err(invalid("lower", "must not exceed upper"));
    }
    Ok(())
}

fn finite_nonneg<T: Float>(s: &[T], len: usize) -> bool {
    s.len() == len && s.iter().all(|v| v.is_finite() && *v >= T::ZERO)
}

fn check_data<T: Float>(pr: &Prob<'_, T>) -> Result<(), Error<T>> {
    let (n, m, q) = (pr.n, pr.m, pr.q);
    if pr.x.len() != n * m || pr.x.iter().any(|v| !v.is_finite()) {
        return Err(invalid("x", "must have n m finite values"));
    }
    if !pr.implicit && (pr.y.len() != n * q || pr.y.iter().any(|v| !v.is_finite())) {
        return Err(invalid("y", "must have n q finite values"));
    }
    match pr.errs {
        Errs::Sigma(sx, sy) => {
            if !finite_nonneg(sx, n * m) {
                return Err(invalid("sigma_x", "must have n m finite values, at least 0"));
            }
            if !pr.implicit && !finite_nonneg(sy, n * q) {
                return Err(invalid("sigma_y", "must have n q finite values, at least 0"));
            }
        }
        Errs::Full(c) => {
            let side = m + q;
            let diag_ok = (0..n * side).all(|r| at(c, r * side + r % side) >= T::ZERO);
            if c.len() != n * side * side || c.iter().any(|v| !v.is_finite()) || !diag_ok {
                return Err(invalid("cov", "must have n (m+q)^2 finite values, diagonal at least 0"));
            }
        }
    }
    Ok(())
}

/// The Levenberg-Marquardt loop on beta.
fn run<T, F, D>(
    pr: &Prob<'_, T>,
    cb: &mut (F, D),
    lim: &Lim<'_, T>,
    beta: &mut [T],
    out: &mut OdrOut<'_, T>,
    options: &Options<T>,
    work: &mut [T],
) -> Result<OdrOutcome<T>, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &[T], &mut [T]),
    D: FnMut(&[T], &[T], &mut [T], &mut [T]),
{
    let free = check(pr, beta, out, lim, options, work.len())?;
    let (n, p, m, q) = (pr.n, pr.p, pr.m, pr.q);
    let mut w = work;
    let mut mem = Mem {
        dtrial: take(&mut w, n * m),
        a: take(&mut w, p * p),
        l: take(&mut w, p * p),
        g: take(&mut w, p),
        step: take(&mut w, p),
        bt: take(&mut w, p),
        rhs: take(&mut w, p),
    };
    let mut s = split_point(&mut w, m, q, p);
    let delta = out.delta.get_mut(..n * m).unwrap_or(&mut []);
    delta.fill(T::ZERO);
    for (i, b) in beta.iter_mut().enumerate() {
        *b = lim.clamp(i, *b);
    }
    let mut evals = 0_u32;
    let mut sum = total(pr, beta, delta, &mut s, cb, &mut evals, Some((&mut *mem.a, &mut *mem.g)))?;
    if !sum.is_finite() {
        return Err(Error::NonFiniteValue { evaluations: evals });
    }
    let mut lambda = T::from_f64(1e-3);
    let mut iterations = 0_u32;
    let stop = loop {
        let gmax = (0..p)
            .filter(|&i| !lim.frozen(i, at(beta, i), at(mem.g, i)))
            .fold(T::ZERO, |acc, i| acc.max(at(mem.g, i).abs()));
        if gmax <= options.gtol {
            break Stop::Gradient;
        }
        if iterations >= options.max_iter || evals >= options.max_evals {
            return Err(Error::IterationLimit { x: T::NAN, value: sum, iterations, evaluations: evals });
        }
        iterations += 1;
        if !damped_step(&mut mem, p, lambda, lim, beta) {
            lambda = lambda * T::from_f64(10.0);
            continue;
        }
        let bmax = beta.iter().fold(T::ZERO, |acc, v| acc.max(v.abs()));
        let mut smax = T::ZERO;
        for i in 0..p {
            put(mem.bt, i, lim.clamp(i, at(beta, i) + at(mem.step, i)));
            smax = smax.max((at(mem.bt, i) - at(beta, i)).abs());
        }
        if smax <= options.x_tolerance(bmax) {
            break Stop::SmallStep;
        }
        mem.dtrial.copy_from_slice(delta);
        let trial = total(pr, mem.bt, mem.dtrial, &mut s, cb, &mut evals, None);
        let sn = trial.ok().filter(|v| v.is_finite()).unwrap_or(T::INFINITY);
        if sn <= sum {
            let small = sum - sn <= options.f_tolerance(sum);
            beta.copy_from_slice(mem.bt);
            delta.copy_from_slice(mem.dtrial);
            sum = sn;
            lambda = (lambda / T::from_f64(10.0)).max(T::from_f64(1e-30));
            total(pr, beta, delta, &mut s, cb, &mut evals, Some((&mut *mem.a, &mut *mem.g)))?;
            if small {
                break Stop::Tolerance;
            }
        } else {
            lambda = lambda * T::from_f64(10.0);
            if lambda > T::from_f64(1e30) {
                break Stop::Tolerance;
            }
        }
    };
    finish_cov(&mut mem, p, lim, out.cov);
    let dof = (n * q).saturating_sub(p - free + free) - (p - free);
    let scale = if dof == 0 { T::NAN } else { sum / T::from_len(dof) };
    Ok(OdrOutcome { s: sum, dof, scale, iterations, evaluations: evals, stop })
}
