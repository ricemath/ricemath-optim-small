//! Brent's method for a minimum on a closed interval: golden-section steps and parabolic steps.
//!
//! The specification is in `spec/brent.yaml` and the tests are in `tests/brent.rs`.
//!
//! Item to write (keep the signature exactly; the spec file holds the formula, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn brent_min<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Scalar<T>, Error<T>>
//! ```
//!
//! Inputs, in this order, as `crate::golden::golden` checks them: `a` finite (`"a"`), `b`
//! finite and not equal to `a` (`"b"`), then `options.validate()`. Use `crate::outcome::value`
//! for each value after the first. Uses `xtol_abs`, `xtol_rel`, `max_iter`, `max_evals`.
//!
//! The method (this operation order; `g = 0.3819660112501051` as in `src/golden.rs`; the
//! generator mirror follows these steps exactly):
//!
//! ```text
//! (lo, hi) = (a, b) in rising order
//! x = w = v = lo + g (hi - lo);  fx = f(x)  (not finite: Err(NonFiniteValue { evaluations: 1 }))
//! fw = fv = fx;  d = e = 0;  evaluations = 1;  iterations = 0
//! loop:
//!     mid = (lo + hi) / 2 computed as HALF * (lo + hi);  t1 = xtol_abs + xtol_rel |x|;  t2 = 2 t1
//!     |x - mid| <= t2 - HALF (hi - lo): return x, fx, bracket (lo, hi), stop Tolerance
//!     iterations >= max_iter or evaluations >= max_evals: Err(IterationLimit { x, value: fx, .. })
//!     iterations += 1;  parabolic = false
//!     |e| > t1:
//!         r = (x - w)(fx - fv);  q = (x - v)(fx - fw);  p = (x - v) q - (x - w) r;  q = 2 (q - r)
//!         q > 0: p = -p  else: q = -q
//!         |p| < |HALF q e| and p > q (lo - x) and p < q (hi - x):
//!             e = d;  d = p / q;  u = x + d
//!             u - lo < t2 or hi - u < t2: d = t1 if x < mid else -t1
//!             parabolic = true
//!     not parabolic: e = (hi - x) if x < mid else (lo - x);  d = g e
//!     u = x + d if |d| >= t1, else x + t1 if d > 0, else x - t1
//!     fu = value(f(u));  evaluations += 1
//!     fu <= fx: (u < x: hi = x else lo = x);  v, fv = w, fw;  w, fw = x, fx;  x, fx = u, fu
//!     else:     (u < x: lo = u else hi = u)
//!               fu <= fw or w == x: v, fv = w, fw;  w, fw = u, fu
//!               else if fu <= fv or v == x or v == w: v, fv = u, fu
//! ```
//!
//! Compare `w == x` and the other point equalities with `partial_cmp(..) == Some(Equal)` (the
//! lint `float_cmp` is an error). Fixture rows: `brent_min` (index 0: `x`, index 1: the value),
//! with the error rows of `golden`.
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use core::cmp::Ordering;

use crate::error::{Error, check_finite, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Scalar, Stop, value};

/// The golden-section ratio `(3 - sqrt 5) / 2`.
const GOLDEN: f64 = 0.381_966_011_250_105_1;

/// The interval, interpolation points and previous steps of the search.
struct Search<T> {
    lo: T,
    hi: T,
    x: T,
    w: T,
    v: T,
    fx: T,
    fw: T,
    fv: T,
    d: T,
    e: T,
}

impl<T: Float> Search<T> {
    /// Selects a parabolic step when acceptable, otherwise a golden-section step.
    fn trial(&mut self, mid: T, t1: T, t2: T) -> T {
        let mut parabolic = false;
        if self.e.abs() > t1 {
            let r = (self.x - self.w) * (self.fx - self.fv);
            let mut q = (self.x - self.v) * (self.fx - self.fw);
            let mut p = (self.x - self.v) * q - (self.x - self.w) * r;
            q = T::TWO * (q - r);
            if q > T::ZERO {
                p = -p;
            } else {
                q = -q;
            }
            if p.abs() < (T::HALF * q * self.e).abs()
                && p > q * (self.lo - self.x)
                && p < q * (self.hi - self.x)
            {
                self.e = self.d;
                self.d = p / q;
                let u = self.x + self.d;
                if u - self.lo < t2 || self.hi - u < t2 {
                    self.d = if self.x < mid { t1 } else { -t1 };
                }
                parabolic = true;
            }
        }
        if !parabolic {
            self.e = if self.x < mid {
                self.hi - self.x
            } else {
                self.lo - self.x
            };
            self.d = T::from_f64(GOLDEN) * self.e;
        }
        if self.d.abs() >= t1 {
            self.x + self.d
        } else if self.d > T::ZERO {
            self.x + t1
        } else {
            self.x - t1
        }
    }

    /// Shrinks the interval and updates the interpolation points with the prescribed ties.
    fn update(&mut self, u: T, fu: T) {
        if fu <= self.fx {
            if u < self.x {
                self.hi = self.x;
            } else {
                self.lo = self.x;
            }
            (self.v, self.fv) = (self.w, self.fw);
            (self.w, self.fw) = (self.x, self.fx);
            (self.x, self.fx) = (u, fu);
        } else {
            if u < self.x {
                self.lo = u;
            } else {
                self.hi = u;
            }
            if fu <= self.fw || self.w.partial_cmp(&self.x) == Some(Ordering::Equal) {
                (self.v, self.fv) = (self.w, self.fw);
                (self.w, self.fw) = (u, fu);
            } else if fu <= self.fv
                || self.v.partial_cmp(&self.x) == Some(Ordering::Equal)
                || self.v.partial_cmp(&self.w) == Some(Ordering::Equal)
            {
                (self.v, self.fv) = (u, fu);
            }
        }
    }
}

/// Finds the lowest point of a curve with one valley, between two known limits, with few calls of your function. Use it when the curve is smooth.
///
/// Finds a minimum on the closed interval between finite, distinct `a` and `b`, in either
/// order, using Brent's parabolic interpolation and golden-section fallback steps.
///
/// For a unimodal function the minimum remains in the bracket. Steps have size at least
/// `t1 = options.x_tolerance(x)`, and the search stops when
/// `|x - mid| <= 2 * t1 - (hi - lo) / 2`. Uses `xtol_abs`, `xtol_rel`, `max_iter` and
/// `max_evals` of [`Options`]. Later non-finite function values count as positive infinity.
/// Endpoints are approached from inside the interval.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use for a unimodal scalar objective on a known interval; use
/// [`golden`](fn@crate::golden) for a search without parabolic interpolation.
/// `a` and `b` must be finite and distinct, in either order, in coordinate units.
/// `f` returns objective units; absolute x tolerances have coordinate units and
/// relative tolerances are dimensionless. Options must pass [`Options::validate`].
/// A minimum at an endpoint is approached from inside; multimodal inputs need not
/// yield the global minimum.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `a` or `b`, equal endpoints (`"b"`), or invalid
/// options, checked in that order; [`Error::NonFiniteValue`] when the first value is not
/// finite; [`Error::IterationLimit`] carrying the best point and value at either limit.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{Options, brent_min};
/// let m = brent_min(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &Options::default()).unwrap();
/// assert!((m.x - 2.0).abs() < 1e-7);
/// ```
///
/// # How it fits
///
/// Call [`bracket_min`](fn@crate::bracket_min) first when you do not know the limits. Use [`golden`](fn@crate::golden) for a search with golden-section steps alone. [`powell`](fn@crate::powell) calls this function for each line search. The method mixes [successive parabolic interpolation](https://en.wikipedia.org/wiki/Successive_parabolic_interpolation) with [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search) steps.
///
/// # References
///
/// - How it works: `docs/methods/brent.md#brent_min`.
/// - Brent, R. P. (1973), Algorithms for Minimization without Derivatives, Prentice-Hall; locator: missing; see-also; not read.
/// - Status: complete.
///
/// # See also
///
/// [`golden`](fn@crate::golden) uses golden-section steps alone;
/// [`bracket_min`](crate::bracket_min) searches for an enclosing interval.
pub fn brent_min<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Scalar<T>, Error<T>> {
    check_finite("a", a)?;
    check_finite("b", b)?;
    if a.partial_cmp(&b) == Some(Ordering::Equal) {
        return Err(invalid("b", "must differ from a"));
    }
    options.validate()?;
    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
    let x = lo + T::from_f64(GOLDEN) * (hi - lo);
    let fx = f(x);
    if !fx.is_finite() {
        return Err(Error::NonFiniteValue { evaluations: 1 });
    }
    let mut search = Search {
        lo,
        hi,
        x,
        w: x,
        v: x,
        fx,
        fw: fx,
        fv: fx,
        d: T::ZERO,
        e: T::ZERO,
    };
    let mut evaluations = 1_u32;
    let mut iterations = 0_u32;
    loop {
        let mid = T::HALF * (search.lo + search.hi);
        let t1 = options.x_tolerance(search.x);
        let t2 = T::TWO * t1;
        if (search.x - mid).abs() <= t2 - T::HALF * (search.hi - search.lo) {
            return Ok(Scalar {
                x: search.x,
                value: search.fx,
                bracket: (search.lo, search.hi),
                iterations,
                evaluations,
                stop: Stop::Tolerance,
            });
        }
        if iterations >= options.max_iter || evaluations >= options.max_evals {
            return Err(Error::IterationLimit {
                x: search.x,
                value: search.fx,
                iterations,
                evaluations,
            });
        }
        iterations += 1;
        let u = search.trial(mid, t1, t2);
        let fu = value(f(u));
        evaluations += 1;
        search.update(u, fu);
    }
}

#[rustfmt::skip]
#[path = "generated/brent.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::Search;

    // Three points on (x - target)^2 give an exact interpolating vertex.
    fn parabola(target: f64, lo: f64, hi: f64) -> Search<f64> {
        Search {
            lo,
            hi,
            x: 0.0,
            w: -1.0,
            v: 1.0,
            fx: target * target,
            fw: (-1.0 - target) * (-1.0 - target),
            fv: (1.0 - target) * (1.0 - target),
            d: 0.25,
            e: 4.0,
        }
    }

    #[test]
    fn previous_step_equal_to_tolerance_uses_golden_step() {
        let mut s = parabola(0.0, -2.0, 2.0);
        s.e = 0.5;
        assert!(s.trial(0.0, 0.5, 1.0) < -0.7);
    }

    #[test]
    fn parabolic_step_equal_to_half_previous_step_is_rejected() {
        let mut s = parabola(0.5, -2.0, 2.0);
        s.e = 1.0;
        assert!(s.trial(0.0, 0.125, 0.25) < 0.0);
    }

    #[test]
    fn parabolic_vertex_on_either_endpoint_is_rejected() {
        let mut left = parabola(-0.25, -0.25, 2.0);
        assert!(left.trial(0.875, 0.0625, 0.125) > 0.5);
        let mut right = parabola(0.25, -2.0, 0.25);
        assert!(right.trial(-0.875, 0.0625, 0.125) < -0.5);
    }

    #[test]
    fn exact_endpoint_safety_distance_keeps_parabolic_direction() {
        let mut left = parabola(-0.25, -1.25, 2.0);
        assert_eq!(left.trial(0.375, 0.5, 1.0), -0.5);
        let mut right = parabola(0.25, -2.0, 1.25);
        assert_eq!(right.trial(-0.375, 0.5, 1.0), 0.5);
    }

    #[test]
    fn midpoint_ties_choose_negative_safety_and_golden_steps() {
        let mut safety = parabola(0.875, -1.0, 1.0);
        assert_eq!(safety.trial(0.0, 0.125, 0.25), -0.125);
        let mut golden = parabola(0.0, -1.0, 1.0);
        golden.e = 0.0;
        assert!(golden.trial(0.0, 0.125, 0.25) < 0.0);
    }

    #[test]
    fn rounded_trial_equal_to_current_point_updates_the_prescribed_side() {
        let mut accepted = parabola(0.0, -2.0, 2.0);
        accepted.update(0.0, 0.0);
        assert_eq!((accepted.lo, accepted.hi), (0.0, 2.0));
        let mut rejected = parabola(0.0, -2.0, 2.0);
        rejected.update(0.0, 2.0);
        assert_eq!((rejected.lo, rejected.hi), (-2.0, 0.0));
    }

    #[test]
    fn first_rejected_trial_replaces_duplicate_interpolation_point() {
        let mut s = parabola(0.0, -2.0, 2.0);
        s.v = s.x;
        s.fv = s.fx;
        s.fw = 0.5;
        s.update(0.5, 2.0);
        assert_eq!((s.v, s.fv), (0.5, 2.0));
    }
}
