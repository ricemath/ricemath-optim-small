//! Curve fits with errors in x and in y (orthogonal distance regression), also called total
//! least squares.
//!
//! Tests are in `tests/odr.rs`, the reference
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
use crate::diff::jacobian_fd;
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
#[derive(Clone, Copy, Debug)]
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
    let point = m
        .saturating_mul(m)
        .saturating_add(2_usize.saturating_mul(q).saturating_mul(q))
        .saturating_add(3_usize.saturating_mul(m).saturating_mul(q))
        .saturating_add(2_usize.saturating_mul(q).saturating_mul(p))
        .saturating_add(3_usize.saturating_mul(q))
        .saturating_add(2_usize.saturating_mul(m));
    n.saturating_mul(m)
        .saturating_add(p.saturating_mul(p).saturating_mul(2))
        .saturating_add(p.saturating_mul(4))
        .saturating_add(point)
}

/// The rest of the work memory; each `take` cuts a piece from the front.
struct Arena<'a, T> {
    rest: &'a mut [T],
}

impl<'a, T> Arena<'a, T> {
    fn take(&mut self, len: usize) -> &'a mut [T] {
        let all = core::mem::take(&mut self.rest);
        let (a, b) = all.split_at_mut(len.min(all.len()));
        self.rest = b;
        a
    }
}

fn split_point<'a, T>(w: &mut Arena<'a, T>, m: usize, q: usize, p: usize) -> Scr<'a, T> {
    Scr {
        sxx: w.take(m * m),
        syy: w.take(q * q),
        sxy: w.take(m * q),
        xd: w.take(q * m),
        gm: w.take(q * p),
        wg: w.take(q * p),
        om: w.take(q * q),
        u: w.take(q),
        v: w.take(q),
        fv: w.take(q),
        xt: w.take(m),
        dn: w.take(m),
        k: w.take(m * q),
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
                let v = if pr.implicit {
                    T::ZERO
                } else {
                    at(sy, i * q + b)
                };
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
    D: FnMut(&mut F, &[T], &[T], &mut [T], &mut [T]),
{
    let (m, q) = (pr.m, pr.q);
    for a in 0..m {
        put(s.xt, a, at(pr.x, i * m + a) + at(delta, a));
    }
    (cb.0)(s.xt, beta, s.fv);
    (cb.1)(&mut cb.0, s.xt, beta, s.gm, s.xd);
    *evals += 1;
    let bad =
        s.fv.iter()
            .chain(s.gm.iter())
            .chain(s.xd.iter())
            .any(|v| !v.is_finite());
    if bad {
        return Err(Error::NonFiniteValue {
            evaluations: *evals,
        });
    }
    for b in 0..q {
        let y = if pr.implicit {
            T::ZERO
        } else {
            at(pr.y, i * q + b)
        };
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
    D: FnMut(&mut F, &[T], &[T], &mut [T], &mut [T]),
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
    D: FnMut(&mut F, &[T], &[T], &mut [T], &mut [T]),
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
        self.lower
            .and_then(|f| f.get(i))
            .copied()
            .unwrap_or(-T::INFINITY)
    }

    fn hi(&self, i: usize) -> T {
        self.upper
            .and_then(|f| f.get(i))
            .copied()
            .unwrap_or(T::INFINITY)
    }

    /// A parameter that cannot move now: fixed, or at a bound with the step pointing out.
    fn frozen(&self, i: usize, beta: T, g: T) -> bool {
        self.is_fixed(i)
            || (beta <= self.lo(i) && g < T::ZERO)
            || (beta >= self.hi(i) && g > T::ZERO)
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
fn damped_step<T: Float>(
    mem: &mut Mem<'_, T>,
    p: usize,
    lambda: T,
    lim: &Lim<'_, T>,
    beta: &[T],
) -> bool {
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
    if lim
        .lower
        .is_some_and(|f| f.len() != p || f.iter().any(|v| v.is_nan()))
    {
        return Err(invalid("lower", "must have p values, none NaN"));
    }
    if lim
        .upper
        .is_some_and(|f| f.len() != p || f.iter().any(|v| v.is_nan()))
    {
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
                return Err(invalid(
                    "sigma_x",
                    "must have n m finite values, at least 0",
                ));
            }
            if !pr.implicit && !finite_nonneg(sy, n * q) {
                return Err(invalid(
                    "sigma_y",
                    "must have n q finite values, at least 0",
                ));
            }
        }
        Errs::Full(c) => {
            let side = m + q;
            let diag_ok = (0..n * side).all(|r| at(c, r * side + r % side) >= T::ZERO);
            if c.len() != n * side * side || c.iter().any(|v| !v.is_finite()) || !diag_ok {
                return Err(invalid(
                    "cov",
                    "must have n (m+q)^2 finite values, diagonal at least 0",
                ));
            }
        }
    }
    Ok(())
}

/// The scalars that change in the loop.
struct Ctl<T> {
    sum: T,
    lambda: T,
    evals: u32,
}

/// One damped step. `Some(stop)` ends the loop.
fn try_step<T, F, D>(
    pr: &Prob<'_, T>,
    cb: &mut (F, D),
    lim: &Lim<'_, T>,
    state: (&mut [T], &mut [T]),
    mem: &mut Mem<'_, T>,
    s: &mut Scr<'_, T>,
    ctl: &mut Ctl<T>,
    options: &Options<T>,
) -> Result<Option<Stop>, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &[T], &mut [T]),
    D: FnMut(&mut F, &[T], &[T], &mut [T], &mut [T]),
{
    let (beta, delta) = state;
    let p = pr.p;
    let ten = T::from_f64(10.0);
    if !damped_step(mem, p, ctl.lambda, lim, beta) {
        ctl.lambda = ctl.lambda * ten;
        return Ok(None);
    }
    let bmax = beta.iter().fold(T::ZERO, |acc, v| acc.max(v.abs()));
    let mut smax = T::ZERO;
    for i in 0..p {
        put(mem.bt, i, lim.clamp(i, at(beta, i) + at(mem.step, i)));
        smax = smax.max((at(mem.bt, i) - at(beta, i)).abs());
    }
    if smax <= options.x_tolerance(bmax) {
        return Ok(Some(Stop::SmallStep));
    }
    mem.dtrial.copy_from_slice(delta);
    let trial = total(pr, mem.bt, mem.dtrial, s, cb, &mut ctl.evals, None);
    let sn = trial.ok().filter(|v| v.is_finite()).unwrap_or(T::INFINITY);
    if sn > ctl.sum {
        ctl.lambda = ctl.lambda * ten;
        return Ok((ctl.lambda > T::from_f64(1e30)).then_some(Stop::Tolerance));
    }
    let small = ctl.sum - sn <= options.f_tolerance(ctl.sum);
    beta.copy_from_slice(mem.bt);
    delta.copy_from_slice(mem.dtrial);
    ctl.sum = sn;
    ctl.lambda = (ctl.lambda / ten).max(T::from_f64(1e-30));
    total(
        pr,
        beta,
        delta,
        s,
        cb,
        &mut ctl.evals,
        Some((&mut *mem.a, &mut *mem.g)),
    )?;
    Ok(small.then_some(Stop::Tolerance))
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
    D: FnMut(&mut F, &[T], &[T], &mut [T], &mut [T]),
{
    let free = check(pr, beta, out, lim, options, work.len())?;
    let (n, p, m, q) = (pr.n, pr.p, pr.m, pr.q);
    let mut w = Arena { rest: work };
    let mut mem = Mem {
        dtrial: w.take(n * m),
        a: w.take(p * p),
        l: w.take(p * p),
        g: w.take(p),
        step: w.take(p),
        bt: w.take(p),
        rhs: w.take(p),
    };
    let mut s = split_point(&mut w, m, q, p);
    let delta = out.delta.get_mut(..n * m).unwrap_or(&mut []);
    delta.fill(T::ZERO);
    for (i, b) in beta.iter_mut().enumerate() {
        *b = lim.clamp(i, *b);
    }
    let mut evals = 0_u32;
    let mut sum = total(
        pr,
        beta,
        delta,
        &mut s,
        cb,
        &mut evals,
        Some((&mut *mem.a, &mut *mem.g)),
    )?;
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
            return Err(Error::IterationLimit {
                x: T::NAN,
                value: sum,
                iterations,
                evaluations: evals,
            });
        }
        iterations += 1;
        let mut ctl = Ctl { sum, lambda, evals };
        let flow = try_step(
            pr,
            cb,
            lim,
            (beta, delta),
            &mut mem,
            &mut s,
            &mut ctl,
            options,
        )?;
        (sum, lambda, evals) = (ctl.sum, ctl.lambda, ctl.evals);
        if let Some(stop) = flow {
            break stop;
        }
    };
    finish_cov(&mut mem, p, lim, out.cov);
    let dof = n * q - free;
    let scale = if dof == 0 {
        T::NAN
    } else {
        sum / T::from_len(dof)
    };
    Ok(OdrOutcome {
        s: sum,
        dof,
        scale,
        iterations,
        evaluations: evals,
        stop,
    })
}

fn no_limits<'a, T>() -> Lim<'a, T> {
    Lim {
        fixed: None,
        lower: None,
        upper: None,
    }
}

/// Fits a model with errors in x and in y, when you can give the derivatives. Use it for a
/// calibration with a measured x, or any fit where x is not exact.
///
/// Minimizes `S`, the sum over the points of `u' Omega^-1 u` (see the module text), over
/// `beta` and all corrections of x. `model(x, beta, out)` writes the `q` values of the
/// model at the `m` values `x`. `deriv(x, beta, g, xd)` writes `G = df/dbeta` (`q` by `p`,
/// row-major) into `g` and `X = df/dx` (`q` by `m`, row-major) into `xd`, at the true point
/// `x`. `beta` is the start value and takes the result.
///
/// # Usage
///
/// Give `data` with `n` points, `m` x values and `q` y values per point (units of x and of y;
/// standard deviations in the same units; 0 is allowed when `Omega` stays positive definite).
/// Limits: `p <= 32`, `m <= 8`, `q <= 8`, `n q >= p`. `out.delta` has `n m` values, `out.cov`
/// has `p p` values, `work` has at least [`odr_work_len`]`(n, p, m, q)` values. Give a good
/// start value: `S` has several minima when the errors of x are large against the curvature of
/// the model. The covariance is a first-order value, the inverse of `A`. For a fit with no
/// error in x the result is the weighted Levenberg-Marquardt fit with weights `1/sigma_y^2`.
/// Uses `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol`, `max_iter` and `max_evals`.
/// The correction loop of a point stops after 50 repeats even when it has not converged.
///
/// # Errors
/// `InvalidInput` for a size outside the limits, a slice of the wrong length, a value that is
/// not finite or a negative standard deviation, or short `work`; `NonFiniteValue` when the
/// model or a derivative is not finite at the start; `NotPositiveDefinite` with the number of
/// the point in `column` when `Omega` of a point is singular; `IterationLimit` at `max_iter`
/// or `max_evals` (the best `beta` is in `beta`).
///
/// # Examples
/// ```
/// use ricemath_optim_small::odr::{OdrData, OdrOut, odr_fit, odr_work_len};
/// use ricemath_optim_small::Options;
/// let x = [0.0, 1.0, 2.0, 3.0];
/// let y = [1.0, 3.1, 4.9, 7.0];
/// let (sx, sy) = ([0.1; 4], [0.1; 4]);
/// let data = OdrData { n: 4, m: 1, q: 1, x: &x, y: &y, sigma_x: &sx, sigma_y: &sy };
/// let mut beta = [0.0_f64, 1.0];
/// let (mut delta, mut cov) = ([0.0; 4], [0.0; 4]);
/// let mut out = OdrOut { delta: &mut delta, cov: &mut cov };
/// let mut work = [0.0; 64];
/// assert!(work.len() >= odr_work_len(4, 2, 1, 1));
/// let r = odr_fit(
///     |x, b, o| o[0] = b[0] + b[1] * x[0],
///     |_x, _b, g, xd| { g[0] = 1.0; g[1] = _x[0]; xd[0] = _b[1]; },
///     &data, &mut beta, &mut out, &Options::default(), &mut work,
/// )?;
/// assert!((beta[1] - 2.0).abs() < 0.1 && r.dof == 2);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`odr_fit_cov`] takes full covariance blocks; [`odr_fit_fd`] needs no derivatives;
/// [`odr_fit_implicit`] fits an equation; [`odr_fixed`] fixes or bounds parameters;
/// [`levenberg_marquardt_weighted`](fn@crate::lm::levenberg_marquardt_weighted) takes no error in x.
pub fn odr_fit<T, F, D>(
    model: F,
    mut deriv: D,
    data: &OdrData<'_, T>,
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
    odr_fixed(
        model,
        &mut deriv,
        data,
        &OdrLimits {
            fixed: None,
            lower: None,
            upper: None,
        },
        beta,
        out,
        options,
        work,
    )
}

/// Fits a model with errors in x and in y, with a full covariance matrix for each point.
/// Use it when the errors of x and y of a point are correlated.
///
/// Same method as [`odr_fit`]; the blocks `Sxx`, `Syy` and `Sxy` come from `data.cov`.
///
/// # Usage
///
/// As [`odr_fit`]. Each matrix of side `m + q` is symmetric (the code reads the whole matrix
/// and does not test the symmetry), has a diagonal of at least 0, and `Omega` must stay
/// positive definite. Units: the variances are in squared units of x and of y.
///
/// # Errors
/// As [`odr_fit`]; `InvalidInput` named `"cov"` for a bad matrix list.
///
/// # Examples
/// ```
/// use ricemath_optim_small::odr::{OdrDataCov, OdrOut, odr_fit_cov};
/// use ricemath_optim_small::Options;
/// let x = [0.0, 1.0, 2.0, 3.0];
/// let y = [1.0, 3.1, 4.9, 7.0];
/// let one = [0.01, 0.0, 0.0, 0.01];
/// let cov: Vec<f64> = (0..4).flat_map(|_| one).collect();
/// let data = OdrDataCov { n: 4, m: 1, q: 1, x: &x, y: &y, cov: &cov };
/// let mut beta = [0.0_f64, 1.0];
/// let (mut delta, mut c) = ([0.0; 4], [0.0; 4]);
/// let mut out = OdrOut { delta: &mut delta, cov: &mut c };
/// let r = odr_fit_cov(
///     |x, b, o| o[0] = b[0] + b[1] * x[0],
///     |x, b, g, xd| { g[0] = 1.0; g[1] = x[0]; xd[0] = b[1]; },
///     &data, &mut beta, &mut out, &Options::default(), &mut [0.0; 64],
/// )?;
/// assert!((beta[1] - 2.0).abs() < 0.1 && r.dof == 2);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`odr_fit`] takes standard deviations only.
pub fn odr_fit_cov<T, F, D>(
    model: F,
    mut deriv: D,
    data: &OdrDataCov<'_, T>,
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
    let pr = Prob {
        n: data.n,
        m: data.m,
        q: data.q,
        p: beta.len(),
        x: data.x,
        y: data.y,
        errs: Errs::Full(data.cov),
        implicit: false,
    };
    let mut cb = (
        model,
        |_: &mut F, x: &[T], b: &[T], g: &mut [T], xd: &mut [T]| deriv(x, b, g, xd),
    );
    run(&pr, &mut cb, &no_limits(), beta, out, options, work)
}

/// Fits a model with errors in x and in y, with the derivatives from finite differences
/// (see [`jacobian_fd`](fn@crate::jacobian_fd)). Use it when you cannot write the derivatives.
///
/// Same method as [`odr_fit`]. Each point costs `m + p + 1` model calls for the derivatives.
///
/// # Usage
///
/// As [`odr_fit`] without `deriv`. The model must be smooth near the data; the step of the
/// differences is the one of `jacobian_fd`, so the accuracy of the derivatives is about the
/// square root of the precision of the type.
///
/// # Errors
/// As [`odr_fit`]; also `NonFiniteValue` when the model is not finite at a shifted point.
///
/// # Examples
/// ```
/// use ricemath_optim_small::odr::{OdrData, OdrOut, odr_fit_fd};
/// use ricemath_optim_small::Options;
/// let x = [0.0, 1.0, 2.0, 3.0];
/// let y = [1.0, 3.1, 4.9, 7.0];
/// let (sx, sy) = ([0.1; 4], [0.1; 4]);
/// let data = OdrData { n: 4, m: 1, q: 1, x: &x, y: &y, sigma_x: &sx, sigma_y: &sy };
/// let mut beta = [0.0_f64, 1.0];
/// let (mut delta, mut cov) = ([0.0; 4], [0.0; 4]);
/// let mut out = OdrOut { delta: &mut delta, cov: &mut cov };
/// let r = odr_fit_fd(|x, b, o| o[0] = b[0] + b[1] * x[0],
///     &data, &mut beta, &mut out, &Options::default(), &mut [0.0; 64])?;
/// assert!((beta[1] - 2.0).abs() < 0.1 && r.dof == 2);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`odr_fit`] takes the derivatives from the caller.
pub fn odr_fit_fd<T, F>(
    model: F,
    data: &OdrData<'_, T>,
    beta: &mut [T],
    out: &mut OdrOut<'_, T>,
    options: &Options<T>,
    work: &mut [T],
) -> Result<OdrOutcome<T>, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &[T], &mut [T]),
{
    let pr = sigma_prob(data, beta.len(), false);
    let fd = |f: &mut F, x: &[T], b: &[T], g: &mut [T], xd: &mut [T]| fd_deriv(f, x, b, g, xd);
    let mut cb = (model, fd);
    run(&pr, &mut cb, &no_limits(), beta, out, options, work)
}

/// The derivatives of the model by forward differences on the joined vector `(x, beta)`.
fn fd_deriv<T: Float, F: FnMut(&[T], &[T], &mut [T])>(
    f: &mut F,
    x: &[T],
    beta: &[T],
    g: &mut [T],
    xd: &mut [T],
) {
    let (m, p) = (x.len(), beta.len());
    let q = xd.len() / m.max(1);
    let mut z = [T::ZERO; MAX_M + MAX_P];
    let mut jac = [T::ZERO; MAX_Q * (MAX_M + MAX_P)];
    let (mut r0, mut wk) = ([T::ZERO; MAX_Q], [T::ZERO; MAX_Q]);
    let (Some(zv), Some(r0v), Some(jv), Some(wv)) = (
        z.get_mut(..m + p),
        r0.get_mut(..q),
        jac.get_mut(..q * (m + p)),
        wk.get_mut(..q),
    ) else {
        return;
    };
    zv.get_mut(..m).unwrap_or(&mut []).copy_from_slice(x);
    zv.get_mut(m..).unwrap_or(&mut []).copy_from_slice(beta);
    let mut call =
        |v: &[T], r: &mut [T]| f(v.get(..m).unwrap_or(&[]), v.get(m..).unwrap_or(&[]), r);
    call(zv, r0v);
    if jacobian_fd(&mut call, zv, r0v, jv, wv).is_err() {
        g.fill(T::NAN);
        return;
    }
    for b in 0..q {
        for a in 0..m {
            put(xd, b * m + a, at(jv, b * (m + p) + a));
        }
        for j in 0..p {
            put(g, b * p + j, at(jv, b * (m + p) + m + j));
        }
    }
}

fn sigma_prob<'a, T>(data: &OdrData<'a, T>, p: usize, implicit: bool) -> Prob<'a, T> {
    Prob {
        n: data.n,
        m: data.m,
        q: if implicit { 1 } else { data.q },
        p,
        x: data.x,
        y: data.y,
        errs: Errs::Sigma(data.sigma_x, data.sigma_y),
        implicit,
    }
}

/// Fits an implicit model `f(x, beta) = 0` with errors in x only. Use it for a circle or an
/// ellipse through measured points.
///
/// The model writes one value (the residual of the equation at the true point) and `deriv`
/// writes `G` (1 by `p`) and `X` (1 by `m`). There is no y: `y = 0`, `Syy = 0`, `Sxy = 0`,
/// `q = 1`; `data.q`, `data.y` and `data.sigma_y` are ignored.
///
/// # Usage
///
/// As [`odr_fit`]. Give `sigma_x` of every x value, all positive or such that
/// `X Sxx X'` stays above 0. The degrees of freedom are `n - p`. Give a start value near the
/// answer: an implicit model often has several solutions.
///
/// # Errors
/// As [`odr_fit`]; `NotPositiveDefinite` when `X Sxx X'` of a point is 0.
///
/// # Examples
/// ```
/// use ricemath_optim_small::odr::{OdrData, OdrOut, odr_fit_implicit};
/// use ricemath_optim_small::Options;
/// // A circle (x - a)^2 + (y - b)^2 - r^2 = 0 through five points.
/// let x = [1.0, 0.0, -1.0, 0.0, 0.7071, 0.0, 0.0, 1.0, 0.0, -1.0];
/// let xs: Vec<f64> = (0..5).flat_map(|i| [x[i * 2 % 10], x[(i * 2 + 5) % 10]]).collect();
/// let sx = [0.01; 10];
/// let data = OdrData { n: 5, m: 2, q: 1, x: &xs, y: &[], sigma_x: &sx, sigma_y: &[] };
/// let mut beta = [0.1, -0.1, 0.9];
/// let (mut delta, mut cov) = ([0.0; 10], [0.0; 9]);
/// let mut out = OdrOut { delta: &mut delta, cov: &mut cov };
/// let r = odr_fit_implicit(
///     |x, b, o| o[0] = (x[0] - b[0]).powi(2) + (x[1] - b[1]).powi(2) - b[2] * b[2],
///     |x, b, g, xd| {
///         g[0] = -2.0 * (x[0] - b[0]); g[1] = -2.0 * (x[1] - b[1]); g[2] = -2.0 * b[2];
///         xd[0] = 2.0 * (x[0] - b[0]); xd[1] = 2.0 * (x[1] - b[1]);
///     },
///     &data, &mut beta, &mut out, &Options::default(), &mut [0.0; 128],
/// )?;
/// assert!(r.dof == 2 && beta[2].abs() > 0.5);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`odr_fit`] fits an explicit model with a y.
pub fn odr_fit_implicit<T, F, D>(
    model: F,
    mut deriv: D,
    data: &OdrData<'_, T>,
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
    let pr = sigma_prob(data, beta.len(), true);
    let mut cb = (
        model,
        |_: &mut F, x: &[T], b: &[T], g: &mut [T], xd: &mut [T]| deriv(x, b, g, xd),
    );
    run(&pr, &mut cb, &no_limits(), beta, out, options, work)
}

/// Fits as [`odr_fit`], with some parameters fixed and with bounds. Use it when a parameter
/// is known, or must stay in a range.
///
/// `limits.fixed[i] = true` keeps `beta[i]` at its start value. The bounds act by projection
/// of the step: a parameter on its bound with the step pointing outward is held at the bound
/// (its row and column leave the step equation), and a step that leaves the range is clipped.
///
/// # Usage
///
/// Each part of `limits` is optional; a given part has `p` values. A lower bound must not
/// exceed the upper bound. A start value outside the range is moved into it. The degrees of
/// freedom are `n q` minus the number of free parameters, and the covariance has 0 in the
/// rows and columns of fixed parameters. The covariance ignores the bounds.
///
/// # Errors
/// As [`odr_fit`]; `InvalidInput` named `"fixed"`, `"lower"` or `"upper"` for a bad part.
///
/// # Examples
/// ```
/// use ricemath_optim_small::odr::{OdrData, OdrLimits, OdrOut, odr_fixed};
/// use ricemath_optim_small::Options;
/// let x = [0.0, 1.0, 2.0, 3.0];
/// let y = [1.0, 3.1, 4.9, 7.0];
/// let (sx, sy) = ([0.1; 4], [0.1; 4]);
/// let data = OdrData { n: 4, m: 1, q: 1, x: &x, y: &y, sigma_x: &sx, sigma_y: &sy };
/// let fixed = [true, false]; // the intercept stays 1
/// let limits = OdrLimits { fixed: Some(&fixed), lower: None, upper: None };
/// let mut beta = [1.0, 1.0];
/// let (mut delta, mut cov) = ([0.0; 4], [0.0; 4]);
/// let mut out = OdrOut { delta: &mut delta, cov: &mut cov };
/// let r = odr_fixed(
///     |x, b, o| o[0] = b[0] + b[1] * x[0],
///     |x, b, g, xd| { g[0] = 1.0; g[1] = x[0]; xd[0] = b[1]; },
///     &data, &limits, &mut beta, &mut out, &Options::default(), &mut [0.0; 64],
/// )?;
/// assert!(beta[0] == 1.0 && r.dof == 3);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # See also
///
/// [`odr_fit`] fits all parameters without bounds.
pub fn odr_fixed<T, F, D>(
    model: F,
    mut deriv: D,
    data: &OdrData<'_, T>,
    limits: &OdrLimits<'_, T>,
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
    let pr = sigma_prob(data, beta.len(), false);
    let lim = Lim {
        fixed: limits.fixed,
        lower: limits.lower,
        upper: limits.upper,
    };
    let mut cb = (
        model,
        |_: &mut F, x: &[T], b: &[T], g: &mut [T], xd: &mut [T]| deriv(x, b, g, xd),
    );
    run(&pr, &mut cb, &lim, beta, out, options, work)
}
