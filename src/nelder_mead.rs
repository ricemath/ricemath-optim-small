//! The Nelder-Mead simplex method for a minimum without derivatives.
//!
//! Validated by `tests/nelder_mead.rs`. The spec holds the
//! formula, input rules, citations and validation routes.
//!
//! Public signatures:
//!
//! ```text
//! pub fn nelder_mead<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub const fn nelder_mead_work_len(n: usize) -> usize
//! ```
//!
//! `nelder_mead_work_len(n) = (n + 1) n + (n + 1) + 3 n`: the `n + 1` vertices (row by row),
//! Their values, the centroid, and two trial points. Inputs, in this order: `x` not empty and
//! each value finite (`"x"`), `options.validate()`, `work.len() >= nelder_mead_work_len(n)`
//! (`"work"`). On return (also with `IterationLimit`) `x` holds the best vertex. Uses
//! `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `max_iter`, `max_evals`.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! vertex 0 = x;  vertex i (1..=n) = x with x[i-1] + 0.05 max(|x[i-1]|, 1)
//! f0 = f(vertex 0)  (not finite: Err(NonFiniteValue { evaluations: 1 }));  fi = value(f(vertex i))
//! evaluations = n + 1
//! loop:
//!     b = the FIRST index of the smallest value;  w = the LAST index of the largest value
//!     s = the FIRST index of the largest value among the indices other than w
//!     size = max over i, j of |v_ij - v_bj|;  spread = f_w - f_b
//!     size <= options.x_tolerance(max_j |v_bj|) and spread <= options.f_tolerance(f_b):
//!         copy vertex b to x; return value f_b, stop Tolerance
//!     iterations >= max_iter or evaluations >= max_evals: copy vertex b to x; Err(IterationLimit { x: NaN, value: f_b, .. })
//!     iterations += 1
//!     c_j = (sum over i != w, rising i, of v_ij) / T::from_len(n)
//!     xr = c + (c - v_w);  fr = value(f(xr))                              (componentwise)
//!     fr < f_b:  xe = c + 2 (c - v_w);  fe = value(f(xe));  replace w by xe if fe < fr, else by xr
//!     else fr < f_s:  replace w by xr
//!     else fr < f_w:  xc = c + HALF (xr - c);  fc = value(f(xc));  fc <= fr: replace w by xc, else shrink
//!     else:           xc = c + HALF (v_w - c);  fc = value(f(xc));  fc < f_w: replace w by xc, else shrink
//!     shrink: for i != b (rising): v_i = v_b + HALF (v_i - v_b);  f_i = value(f(v_i))
//! ```
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`):
//! use `split_at_mut`, `chunks_exact(n)`, `chunks_exact_mut(n)`, `zip` and `get`. Fixture rows:
//! `nelder_mead` (index `0..n`: the components of `x`, index `n`: the value).
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Minimum, Stop, value};

/// Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` slice.
///
/// Work length for `n` variables: vertices, values, centroid and two trial points.
///
/// `n` is the length of the point passed to [`nelder_mead`].
///
/// # Usage
///
/// Allocate this many values for the workspace of [`nelder_mead`] or [`nelder_mead_bounded`].
///
/// # Errors
///
/// No error is returned; the arithmetic must fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::nelder_mead::nelder_mead_work_len;
/// assert_eq!(nelder_mead_work_len(2), 15);
/// ```
///
/// # How it fits
///
/// Call it before [`nelder_mead`](fn@crate::nelder_mead), with `n` equal to the length of `x`. [`powell_work_len`](fn@crate::powell_work_len) and [`lm_work_len`](fn@crate::lm_work_len) do the same for the other methods.
///
/// # References
///
/// - How it works: `docs/methods/nelder_mead.md#nelder_mead_work_len`.
/// - Kind: definition; the method section states the derivation.
/// - Status: complete.
///
/// # See also
///
/// [`nelder_mead`] and [`nelder_mead_bounded`] use the same workspace layout.
#[must_use]
pub const fn nelder_mead_work_len(n: usize) -> usize {
    let n1 = n.saturating_add(1);
    n1.saturating_mul(n)
        .saturating_add(n1)
        .saturating_add(n.saturating_mul(3))
}

/// Finds the inputs that give the lowest value of a function with a few inputs, without slopes. Use it for rough or noisy functions.
///
/// Minimize by reflection, expansion, contraction and shrink of a simplex.
///
/// Checks a nonempty finite `x`, valid options, then sufficient work memory.
/// Uses the x and f tolerances and both iteration and evaluation limits.
/// The best vertex is copied to `x`, including on an iteration limit.
/// Trial values that are not finite count as positive infinity.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use for a small scalar objective without derivatives; use
/// [`powell`](fn@crate::powell) to search along directions instead of using a simplex.
/// `x` must be nonempty and finite; options must pass [`Options::validate`] and
/// `work` must hold [`nelder_mead_work_len`]`(x.len())` entries.
/// Coordinates and objective values use caller units, as do their absolute tolerances;
/// relative tolerances are dimensionless. The best point overwrites `x`.
/// The initial simplex steps are `0.05 * max(abs(x[i]), 1)`; scale coordinates
/// accordingly. This function does not constrain trials to coordinate bounds.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for empty or non-finite `x`, invalid options,
/// or fewer than `nelder_mead_work_len(x.len())` work entries.
/// Returns [`Error::NonFiniteValue`] for a non-finite start value, or
/// [`Error::IterationLimit`] at `max_iter` or `max_evals`, leaving the best vertex in `x`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{Options, nelder_mead};
/// let mut x = [1.0_f64, 2.0];
/// let mut work = [0.0; 15];
/// let m = nelder_mead(|v| v.iter().map(|t| t * t).sum(),
///     &mut x, &Options::default(), &mut work)?;
/// assert!(m.value < 1e-12);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Size `work` with [`nelder_mead_work_len`](fn@crate::nelder_mead_work_len). Use [`powell`](fn@crate::powell) instead for a smooth function. For a fit to measurements, use [`levenberg_marquardt_fd`](fn@crate::levenberg_marquardt_fd). The method is the [Nelder-Mead method](https://en.wikipedia.org/wiki/Nelder%E2%80%93Mead_method).
///
/// # References
///
/// - How it works: `docs/methods/nelder_mead.md#nelder_mead`.
/// - Nelder, J. A. and Mead, R. (1965), A Simplex Method for Function Minimization, The Computer Journal 7(4), pages 308-313; locator: missing; see-also; not read.
/// - Lagarias, J. C. et al. (1998), Convergence Properties of the Nelder--Mead Simplex Method in Low Dimensions, SIAM Journal on Optimization 9(1), pages 112-147; locator: missing; see-also; not read.
/// - Status: complete.
///
/// # See also
///
/// [`powell`](fn@crate::powell) uses direction-set line searches;
/// [`nelder_mead_bounded`] clips a simplex to coordinate bounds;
/// [`nelder_mead_work_len`] gives the required workspace size.
pub fn nelder_mead<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    minimize(f, x, options, work, None)
}

/// Minimize within finite, inclusive coordinate bounds using a clipped simplex.
/// Clips trials and reverses initial steps beyond upper. Uses [`nelder_mead_work_len`].
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
/// Bounds and absolute x tolerances have coordinate units; objective values and absolute f tolerances have objective units.
///
/// # Usage
///
/// Pass one lower and upper bound per variable, with `lower <= x <= upper`.
/// Allocate workspace with [`nelder_mead_work_len`]; the best point is written to `x`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid x, bounds, options or work;
/// [`Error::NonFiniteValue`] for a nonfinite start value; [`Error::IterationLimit`]
/// at a limit, leaving the best vertex in `x`.
/// # Examples
/// ```
/// use ricemath_optim_small::{Options, nelder_mead::nelder_mead_bounded};
/// let mut x = [1.0_f64];
/// let m = nelder_mead_bounded(|v| v[0] * v[0], &mut x,
///     &[0.5], &[1.0], &Options::default(), &mut [0.0; 7])?;
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # References
///
/// - How it works: `docs/methods/nelder_mead.md#nelder_mead_bounded`.
/// - Nelder, J. A. and Mead, R. (1965), A Simplex Method for Function Minimization, The Computer Journal 7(4), pages 308-313; locator: missing; see-also; not read.
/// - Status: complete.
///
/// # See also
///
/// [`nelder_mead`] minimizes without coordinate bounds.
pub fn nelder_mead_bounded<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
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
    for ((v, l), u) in x.iter().zip(lower).zip(upper) {
        if l > u {
            return Err(invalid("lower", "must not exceed upper"));
        }
        if v < l || v > u {
            return Err(invalid("x", "must lie inside bounds"));
        }
    }
    minimize(f, x, options, work, Some((lower, upper)))
}

fn clip<T: Float>(point: &mut [T], bounds: Option<(&[T], &[T])>) {
    if let Some((lower, upper)) = bounds {
        for ((v, l), u) in point.iter_mut().zip(lower).zip(upper) {
            *v = v.max(*l).min(*u);
        }
    }
}

fn minimize<T: Float, F: FnMut(&[T]) -> T>(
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
    if work.len() < nelder_mead_work_len(n) {
        return Err(invalid("work", "must hold the simplex and trial points"));
    }
    let (vertices, rest) = work.split_at_mut((n + 1) * n);
    let (values, rest) = rest.split_at_mut(n + 1);
    let (centroid, rest) = rest.split_at_mut(n);
    let (reflected, rest) = rest.split_at_mut(n);
    let (trial, _) = rest.split_at_mut(n);
    let mut simplex = Simplex {
        vertices,
        values,
        n,
        bounds,
    };
    simplex.initialize(&mut f, x)?;
    let mut evaluations = u32::try_from(n + 1).unwrap_or(u32::MAX);
    let mut iterations = 0;
    loop {
        let (b, w, s) = simplex.rank();
        let best = simplex.vertex(b);
        let fb = simplex.value(b);
        let scale = best.iter().fold(T::ZERO, |a, v| a.max(v.abs()));
        let size = simplex
            .vertices
            .chunks_exact(n)
            .flat_map(|v| v.iter().zip(best))
            .fold(T::ZERO, |a, (v, b)| a.max((*v - *b).abs()));
        let converged =
            size <= options.x_tolerance(scale) && simplex.value(w) - fb <= options.f_tolerance(fb);
        if converged || iterations >= options.max_iter || evaluations >= options.max_evals {
            x.copy_from_slice(best);
            return if converged {
                Ok(Minimum {
                    value: fb,
                    iterations,
                    evaluations,
                    jacobians: 0,
                    stop: Stop::Tolerance,
                })
            } else {
                Err(Error::IterationLimit {
                    x: T::NAN,
                    value: fb,
                    iterations,
                    evaluations,
                })
            };
        }
        iterations += 1;
        centroid.fill(T::ZERO);
        for (i, v) in simplex.vertices.chunks_exact(n).enumerate() {
            if i != w {
                for (c, v) in centroid.iter_mut().zip(v) {
                    *c = *c + *v;
                }
            }
        }
        for c in centroid.iter_mut() {
            *c = *c / T::from_len(n);
        }
        for ((r, c), v) in reflected
            .iter_mut()
            .zip(centroid.iter())
            .zip(simplex.vertex(w))
        {
            *r = *c + (*c - *v);
        }
        clip(reflected, simplex.bounds);
        let fr = value(f(reflected));
        evaluations += 1;
        evaluations += simplex.step(&mut f, (b, w, s), centroid, reflected, trial, fr);
    }
}

struct Simplex<'a, T> {
    vertices: &'a mut [T],
    values: &'a mut [T],
    n: usize,
    bounds: Option<(&'a [T], &'a [T])>,
}

impl<T: Float> Simplex<'_, T> {
    fn initialize<F: FnMut(&[T]) -> T>(&mut self, f: &mut F, x: &[T]) -> Result<(), Error<T>> {
        for (i, v) in self.vertices.chunks_exact_mut(self.n).enumerate() {
            v.copy_from_slice(x);
            for (j, component) in v.iter_mut().enumerate() {
                if i == j + 1 {
                    let mut step = T::from_f64(0.05) * component.abs().max(T::ONE);
                    let upper = self.bounds.and_then(|(_, u)| u.get(j));
                    if upper.is_some_and(|u| *component + step > *u) {
                        step = -step;
                    }
                    *component = *component + step;
                }
            }
            clip(v, self.bounds);
        }
        for (i, (v, fv)) in self
            .vertices
            .chunks_exact(self.n)
            .zip(self.values.iter_mut())
            .enumerate()
        {
            let raw = f(v);
            if i == 0 && !raw.is_finite() {
                return Err(Error::NonFiniteValue { evaluations: 1 });
            }
            *fv = value(raw);
        }
        Ok(())
    }

    fn vertex(&self, i: usize) -> &[T] {
        self.vertices.split_at(i * self.n).1.split_at(self.n).0
    }

    fn value(&self, i: usize) -> T {
        self.values.get(i).copied().unwrap_or(T::INFINITY)
    }

    fn rank(&self) -> (usize, usize, usize) {
        let (mut b, mut w) = (0, 0);
        for (i, v) in self.values.iter().enumerate() {
            if *v < self.value(b) {
                b = i;
            }
            if *v >= self.value(w) {
                w = i;
            }
        }
        let mut s = usize::from(w == 0);
        for (i, v) in self.values.iter().enumerate() {
            if i != w && *v > self.value(s) {
                s = i;
            }
        }
        (b, w, s)
    }

    fn replace(&mut self, i: usize, point: &[T], fv: T) {
        self.vertices
            .split_at_mut(i * self.n)
            .1
            .split_at_mut(self.n)
            .0
            .copy_from_slice(point);
        if let Some(v) = self.values.get_mut(i) {
            *v = fv;
        }
    }

    fn step<F: FnMut(&[T]) -> T>(
        &mut self,
        f: &mut F,
        (b, w, s): (usize, usize, usize),
        centroid: &[T],
        reflected: &[T],
        trial: &mut [T],
        fr: T,
    ) -> u32 {
        if fr < self.value(b) {
            for ((t, c), v) in trial.iter_mut().zip(centroid).zip(self.vertex(w)) {
                *t = *c + T::TWO * (*c - *v);
            }
            clip(trial, self.bounds);
            let fe = value(f(trial));
            if fe < fr {
                self.replace(w, trial, fe);
            } else {
                self.replace(w, reflected, fr);
            }
            return 1;
        }
        if fr < self.value(s) {
            self.replace(w, reflected, fr);
            return 0;
        }
        let outside = fr < self.value(w);
        let target = if outside { reflected } else { self.vertex(w) };
        for ((t, c), v) in trial.iter_mut().zip(centroid).zip(target) {
            *t = *c + T::HALF * (*v - *c);
        }
        clip(trial, self.bounds);
        let fc = value(f(trial));
        if (outside && fc <= fr) || (!outside && fc < self.value(w)) {
            self.replace(w, trial, fc);
            return 1;
        }
        // Reuse the trial buffer for the best vertex throughout the shrink.
        trial.copy_from_slice(self.vertex(b));
        let mut evaluations = 1;
        for (i, (v, fv)) in self
            .vertices
            .chunks_exact_mut(self.n)
            .zip(self.values.iter_mut())
            .enumerate()
        {
            if i != b {
                for (v, best) in v.iter_mut().zip(trial.iter()) {
                    *v = *best + T::HALF * (*v - *best);
                }
                clip(v, self.bounds);
                *fv = value(f(v));
                evaluations += 1;
            }
        }
        evaluations
    }
}

#[rustfmt::skip]
#[path = "generated/nelder_mead.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::Simplex;

    #[test]
    fn ranking_keeps_first_best_and_first_second_worst() {
        let mut vertices = [0.0_f64; 6];
        let mut values = [1.0, 1.0, 1.0];
        let simplex = Simplex {
            vertices: &mut vertices,
            values: &mut values,
            n: 2,
            bounds: None,
        };
        assert_eq!(simplex.rank(), (0, 2, 0));
    }

    #[test]
    fn equal_expansion_value_keeps_reflected_point() {
        let mut vertices = [0.0_f64, 2.0];
        let mut values = [0.0, 2.0];
        let mut simplex = Simplex {
            vertices: &mut vertices,
            values: &mut values,
            n: 1,
            bounds: None,
        };
        let mut calls = 0;
        let used = simplex.step(
            &mut |_| {
                calls += 1;
                -1.0
            },
            (0, 1, 0),
            &[0.0],
            &[-2.0],
            &mut [0.0],
            -1.0,
        );
        assert_eq!((used, calls), (1, 1));
        assert_eq!(simplex.vertex(1), &[-2.0]);
    }

    #[test]
    fn failed_contraction_shrinks_toward_nonzero_best_and_counts_calls() {
        let mut vertices = [2.0_f64, 0.0, 4.0, 0.0, 2.0, 4.0];
        let mut values = [0.0, 1.0, 2.0];
        let mut simplex = Simplex {
            vertices: &mut vertices,
            values: &mut values,
            n: 2,
            bounds: None,
        };
        let mut calls = 0;
        let used = simplex.step(
            &mut |_| {
                calls += 1;
                3.0
            },
            (0, 2, 1),
            &[3.0, 0.0],
            &[4.0, -4.0],
            &mut [0.0; 2],
            4.0,
        );
        assert_eq!((used, calls), (3, 3));
        assert_eq!(simplex.vertex(0), &[2.0, 0.0]);
        assert_eq!(simplex.vertex(1), &[3.0, 0.0]);
        assert_eq!(simplex.vertex(2), &[2.0, 2.0]);
    }
}
