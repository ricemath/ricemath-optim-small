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
/// overflow. Layout: `n m + 2 p p + 4 p + (m m + q q + 2 m q + 3 q m + 2 q p + 2 q q + 3 q + 2 m)`.
///
/// # Errors
/// None; this function does not validate the sizes.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_optim_small::odr::odr_work_len(10, 2, 1, 1), 59);
/// ```
///
/// # See also
///
/// [`odr_fit`], [`odr_fit_cov`], [`odr_fit_fd`], [`odr_fit_implicit`] and [`odr_fixed`].
#[must_use]
pub const fn odr_work_len(n: usize, p: usize, m: usize, q: usize) -> usize {
    let point = m * m + q * q + 2 * m * q + 3 * q * m + 2 * q * p + 2 * q * q + 3 * q + 2 * m;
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
