//! Powell's direction-set method for a minimum without derivatives.
//!
//! The specification is in `spec/powell.yaml` and the tests are in `tests/powell.rs`. It uses
//! `crate::bracket::bracket_min` and `crate::brent::brent_min` for its line searches.
//!
//! Method signatures (kept exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn powell<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub const fn powell_work_len(n: usize) -> usize
//! ```
//!
//! `powell_work_len(n) = n n + 3 n`: the directions (row by row), the start point of the
//! iteration, the new direction and a trial point. Inputs, in this order: `x` not empty and
//! each value finite (`"x"`), `options.validate()`, `work.len() >= powell_work_len(n)`
//! (`"work"`). On return (also with `IterationLimit`) `x` holds the best point. Uses
//! `xtol_abs`, `xtol_rel` (line searches), `ftol_abs`, `ftol_rel`, `max_iter`, `max_evals`.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! directions u_0 .. u_{n-1} = the unit vectors;  fx = f(x)  (not finite: Err(NonFiniteValue { evaluations: 1 }))
//! loop:
//!     iterations >= max_iter or evaluations >= max_evals: Err(IterationLimit { x: NaN, value: fx, .. })
//!     iterations += 1;  xs = x;  fs = fx;  big = 0;  ib = 0
//!     for i in 0..n:  fp = fx;  line(u_i);  fp - fx > big: big = fp - fx, ib = i
//!     2 (fs - fx) <= ftol_rel (|fs| + |fx|) + ftol_abs: return value fx, stop Tolerance
//!     d = x - xs;  xt = x + d;  ft = value(f(xt))                          (componentwise)
//!     ft < fs:
//!         t = 2 (fs - 2 fx + ft) ((fs - fx - big)(fs - fx - big)) - big ((fs - ft)(fs - ft))
//!         t < 0:  line(d);  u_ib = u_{n-1};  u_{n-1} = d
//! line(u):  g(alpha) = f(x + alpha u) (componentwise x_j + alpha u_j)
//!     line options: the caller options with max_iter = 100 and max_evals = 200
//!     br = bracket_min(g, 0, 1, line options);  s = brent_min(g, br.a, br.c, line options)
//!     s.value < fx:  x_j = x_j + s.x u_j;  fx = s.value
//!     evaluations += br.evaluations + s.evaluations
//!     an error of bracket_min or brent_min: return it as Err(IterationLimit { x: NaN, value: fx, .. })
//! ```
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Fixture rows: `powell` (index `0..n`: the components of `x`, index `n`: the value).
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use crate::bracket::bracket_min;
use crate::brent::brent_min;
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Minimum, Stop, value};

/// Tells you how many spare numbers `powell` needs. Call it before you make the `work` slice.
///
/// Work length of [`powell`] for `n` variables: `n n + 3 n` values.
///
/// # Usage
///
/// Allocate this many values for the workspace passed to [`powell`].
/// The dimension arithmetic must fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::powell::powell_work_len;
/// assert_eq!(powell_work_len(2), 10);
/// ```
///
/// # How it fits
///
/// Call it before [`powell`](fn@crate::powell), with `n` equal to the length of `x`. [`nelder_mead_work_len`](fn@crate::nelder_mead_work_len) does the same for [`nelder_mead`](fn@crate::nelder_mead).
///
/// # References
///
/// - How it works: `docs/methods/powell.md#powell_work_len`.
/// - Kind: definition; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`powell`] uses this workspace for directions and line searches.
#[must_use]
pub const fn powell_work_len(n: usize) -> usize {
    n.saturating_mul(n).saturating_add(n.saturating_mul(3))
}

/// Finds the inputs that give the lowest value of a function with a few inputs, without slopes. Use it when the function is smooth.
///
/// Minimizes `f` from the point in `x` by Powell's direction-set method.
///
/// Each iteration runs a line search (`bracket_min`, then `brent_min`) along each direction,
/// then replaces one direction by the net move when the extrapolation test accepts it. It
/// stops when `2 (fs - fx) <= ftol_rel (|fs| + |fx|) + ftol_abs`. `x` must not be empty and
/// must be finite, `options` must be valid and `work` must hold `powell_work_len(n)` values.
/// On return, also with `IterationLimit`, `x` holds the best point.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use to minimize a small scalar objective without derivatives using line searches;
/// use [`nelder_mead`](fn@crate::nelder_mead) for a simplex search.
/// `x` must be nonempty and finite; options must pass [`Options::validate`] and
/// `work` must hold [`powell_work_len`]`(x.len())` entries.
/// Coordinates and objective values use caller units; absolute x and f tolerances
/// use those respective units, and relative tolerances are dimensionless.
/// Line searches are unbounded: a finite start does not restrict later samples.
/// The best point overwrites `x`, including when a search reaches a limit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or non-finite `x`, invalid options, or fewer
/// than `powell_work_len(x.len())` work entries; [`Error::NonFiniteValue`] when
/// the starting `f(x)` is not finite; [`Error::IterationLimit`] at `max_iter`,
/// at `max_evals` or when a line search fails, leaving the best point in `x`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::Options;
/// use ricemath_optim_small::{powell, powell_work_len};
///
/// let mut x = [0.0_f64, 0.0];
/// let mut work = [0.0_f64; 10];
/// assert_eq!(work.len(), powell_work_len(2));
/// let f = |v: &[f64]| (v[0] - 1.0) * (v[0] - 1.0) + (v[1] - 3.0) * (v[1] - 3.0);
/// powell(f, &mut x, &Options::default(), &mut work).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-6 && (x[1] - 3.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// Size `work` with [`powell_work_len`](fn@crate::powell_work_len). Use [`nelder_mead`](fn@crate::nelder_mead) instead for a rough function. Each line search calls [`bracket_min`](fn@crate::bracket_min) and [`brent_min`](fn@crate::brent_min). The method is [Powell's method](https://en.wikipedia.org/wiki/Powell%27s_method).
///
/// # References
///
/// - How it works: `docs/methods/powell.md#powell`.
/// - Powell, M. J. D. (1964), An efficient method for finding the minimum of a function of several variables without calculating derivatives, The Computer Journal 7(2), pages 155-162; locator: missing; see-also; not read.
/// - Status: complete.
///
/// # See also
///
/// [`nelder_mead`](fn@crate::nelder_mead) uses a simplex;
/// [`bracket_min`] brackets each line minimum;
/// [`brent_min`] refines each line minimum;
/// [`powell_work_len`] gives the required workspace size.
pub fn powell<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    powell_impl(&mut f, x, options, work, None)
}

/// Minimizes inside finite inclusive box bounds; uses [`powell_work_len`] workspace.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Bounds and absolute x tolerances have coordinate units; objective values and absolute f tolerances have objective units.
///
/// # Usage
/// Use for a small derivative-free objective; non-unimodal lines can cause stagnation.
/// # Errors
/// Checks finite matching `lower`, then `upper`, then `lower <= upper` (named `lower`),
/// then `x` inside the box, then [`powell`] inputs. Returns the same errors as [`powell`].
/// # Examples
/// ```
/// use ricemath_optim_small::{Options, powell::powell_bounded};
/// let mut x = [0.0_f64];
/// powell_bounded(|v| (v[0] - 2.0).powi(2), &mut x, &[0.0], &[1.0],
///     &Options::default(), &mut [0.0; 4]).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-6);
/// ```
/// # References
///
/// - How it works: `docs/methods/powell.md#powell_bounded`.
/// - Powell, M. J. D. (1964), An efficient method for finding the minimum of a function of several variables without calculating derivatives, The Computer Journal 7(2), pages 155-162; locator: missing; see-also; not read.
/// - Status: complete.
///
/// # See also
/// [`powell`] searches without bounds; [`powell_work_len`] gives workspace size.
pub fn powell_bounded<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    x: &mut [T],
    lower: &[T],
    upper: &[T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    for (name, bound) in [("lower", lower), ("upper", upper)] {
        if bound.len() != x.len() || bound.iter().any(|v| !v.is_finite()) {
            return Err(invalid(name, "must match x and be finite"));
        }
    }
    if lower.iter().zip(upper).any(|(l, u)| l > u) {
        return Err(invalid("lower", "must not exceed upper"));
    }
    let outside = x
        .iter()
        .zip(lower)
        .zip(upper)
        .any(|((v, l), u)| v < l || v > u);
    if outside {
        return Err(invalid("x", "must be inside the box"));
    }
    powell_impl(&mut f, x, options, work, Some((lower, upper)))
}

fn powell_impl<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    bounds: Option<(&[T], &[T])>,
) -> Result<Minimum<T>, Error<T>> {
    let n = x.len();
    if x.is_empty() || x.iter().any(|v| !v.is_finite()) {
        return Err(invalid("x", "must be nonempty and finite"));
    }
    options.validate()?;
    if work.len() < powell_work_len(n) {
        return Err(invalid("work", "must hold the directions and trial points"));
    }
    let (dirs, rest) = work.split_at_mut(n * n);
    let (xs, rest) = rest.split_at_mut(n);
    let (d, rest) = rest.split_at_mut(n);
    let (trial, _) = rest.split_at_mut(n);
    unit_rows(dirs, n);
    let mut fx = f(x);
    let mut evaluations = 1_u32;
    if !fx.is_finite() {
        return Err(Error::NonFiniteValue { evaluations });
    }
    let line_options = Options {
        max_iter: 100,
        max_evals: 200,
        ..*options
    };
    let mut iterations = 0_u32;
    loop {
        if iterations >= options.max_iter || evaluations >= options.max_evals {
            return Err(limit(fx, iterations, evaluations));
        }
        iterations += 1;
        xs.copy_from_slice(x);
        let fs = fx;
        let mut big = T::ZERO;
        let mut ib = 0;
        for (i, u) in dirs.chunks_exact(n).enumerate() {
            let fp = fx;
            let Some(used) = line(&mut f, x, &mut fx, u, trial, &line_options, bounds) else {
                return Err(limit(fx, iterations, evaluations));
            };
            evaluations = evaluations.saturating_add(used);
            if fp - fx > big {
                big = fp - fx;
                ib = i;
            }
        }
        if T::TWO * (fs - fx) <= options.ftol_rel * (fs.abs() + fx.abs()) + options.ftol_abs {
            return Ok(Minimum {
                value: fx,
                iterations,
                evaluations,
                jacobians: 0,
                stop: Stop::Tolerance,
            });
        }
        for ((dj, xj), sj) in d.iter_mut().zip(x.iter()).zip(xs.iter()) {
            *dj = *xj - *sj;
        }
        for ((tj, xj), dj) in trial.iter_mut().zip(x.iter()).zip(d.iter()) {
            *tj = *xj + *dj;
        }
        clip(trial, bounds);
        let ft = value(f(trial));
        evaluations = evaluations.saturating_add(1);
        if ft < fs {
            let a = fs - fx - big;
            let b = fs - ft;
            let t = T::TWO * (fs - T::TWO * fx + ft) * (a * a) - big * (b * b);
            if t < T::ZERO {
                let Some(used) = line(&mut f, x, &mut fx, d, trial, &line_options, bounds) else {
                    return Err(limit(fx, iterations, evaluations));
                };
                evaluations = evaluations.saturating_add(used);
                replace_row(dirs, n, ib, d);
            }
        }
    }
}

/// Sets the rows of `dirs` to the unit vectors.
fn unit_rows<T: Float>(dirs: &mut [T], n: usize) {
    for (i, row) in dirs.chunks_exact_mut(n).enumerate() {
        row.fill(T::ZERO);
        for (j, c) in row.iter_mut().enumerate() {
            if i == j {
                *c = T::ONE;
            }
        }
    }
}

/// Row `ib` takes the last row, then the last row takes `d`.
fn replace_row<T: Float>(dirs: &mut [T], n: usize, ib: usize, d: &[T]) {
    let (head, last) = dirs.split_at_mut((n - 1) * n);
    if let Some(row) = head.chunks_exact_mut(n).nth(ib) {
        row.copy_from_slice(last);
    }
    last.copy_from_slice(d);
}

fn limit<T: Float>(value: T, iterations: u32, evaluations: u32) -> Error<T> {
    Error::IterationLimit {
        x: T::NAN,
        value,
        iterations,
        evaluations,
    }
}

/// One line search along `u` from `x`. Returns the evaluations used, or `None` on a failed
/// search. Moves `x` and `fx` only when the line minimum is below `fx`.
fn line<T: Float, F: FnMut(&[T]) -> T>(
    f: &mut F,
    x: &mut [T],
    fx: &mut T,
    u: &[T],
    trial: &mut [T],
    options: &Options<T>,
    bounds: Option<(&[T], &[T])>,
) -> Option<u32> {
    let mut amin = -T::MAX;
    let mut amax = T::MAX;
    if let Some((lower, upper)) = bounds {
        for (((xj, uj), l), h) in x.iter().zip(u).zip(lower).zip(upper) {
            if uj.abs() > T::ZERO {
                let a = (*l - *xj) / *uj;
                let b = (*h - *xj) / *uj;
                amin = amin.max(a.min(b));
                amax = amax.min(a.max(b));
            }
        }
        if amin >= amax || u.iter().all(|v| v.abs() <= T::ZERO) {
            return Some(0);
        }
    }
    let mut g = |alpha: T| {
        for ((t, xj), uj) in trial.iter_mut().zip(x.iter()).zip(u.iter()) {
            *t = *xj + alpha * *uj;
        }
        clip(trial, bounds);
        f(trial)
    };
    let (a, b, used) = if bounds.is_some() {
        (amin, amax, 0)
    } else {
        let br = bracket_min(&mut g, T::ZERO, T::ONE, options).ok()?;
        (br.a, br.c, br.evaluations)
    };
    let s = brent_min(&mut g, a, b, options).ok()?;
    if s.value < *fx {
        for (xj, uj) in x.iter_mut().zip(u.iter()) {
            *xj = *xj + s.x * *uj;
        }
        clip(x, bounds);
        *fx = s.value;
    }
    Some(used + s.evaluations)
}

fn clip<T: Float>(x: &mut [T], bounds: Option<(&[T], &[T])>) {
    if let Some((lower, upper)) = bounds {
        for ((v, l), u) in x.iter_mut().zip(lower).zip(upper) {
            *v = v.max(*l).min(*u);
        }
    }
}

#[rustfmt::skip]
#[path = "generated/powell.rs"]
mod forms;
pub use forms::*;
