//! Golden-section search for a minimum on a closed interval.
//!
//! The specification is in `spec/golden.yaml` and the tests are in `tests/golden.rs`.
//!
//! The method (design point D7 of `PLAN.md`; the generator mirror `tools/oracle/mirror.py`
//! follows the same steps):
//!
//! ```text
//! (lo, hi) = (a, b) in rising order;  g = (3 - sqrt 5) / 2 = 0.3819660112501051
//! x1 = lo + g (hi - lo);  x2 = hi - g (hi - lo);  f1 = f(x1);  f2 = f(x2)
//! both f1 and f2 not finite: Err(NonFiniteValue); else a non-finite value counts as +inf
//! loop:
//!     (xb, fb) = (x1, f1) if f1 <= f2 else (x2, f2)
//!     hi - lo <= 2 (xtol_abs + xtol_rel |xb|): return xb, stop Tolerance
//!     iterations >= max_iter or evaluations >= max_evals: Err(IterationLimit)
//!     f1 <= f2: hi = x2; x2 = x1; f2 = f1; x1 = lo + g (hi - lo)
//!               x1 >= x2: return x2, stop NoProgress;  f1 = f(x1)
//!     else:     lo = x1; x1 = x2; f1 = f2; x2 = hi - g (hi - lo)
//!               x2 <= x1: return x1, stop NoProgress;  f2 = f(x2)
//! ```
//!
//! For a unimodal function the minimum stays in `[lo, hi]`; the result is within the x
//! tolerance of it, limited by the resolution of the function values near the minimum. A
//! minimum at an end of the interval is approached from the inside (the ends are never
//! evaluated).
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use core::cmp::Ordering;

use crate::error::{Error, check_finite, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Scalar, Stop, value};

/// The golden-section ratio `(3 - sqrt 5) / 2` as an `f64` literal.
const GOLDEN: f64 = 0.381_966_011_250_105_1;

/// Finds the lowest point of a curve with one valley, between two known limits. Use it when you want a safe search that does not need smooth curves.
///
/// Finds a minimum of `f` on the interval between `a` and `b` (either order) by
/// golden-section search.
///
/// Each iteration evaluates `f` once and shrinks the interval by the factor
/// `1 - g = 0.618...`. The stop rule: `hi - lo <= 2 * options.x_tolerance(xb)`, with `xb` the
/// better of the two inner points. Uses the fields `xtol_abs`, `xtol_rel`, `max_iter` and
/// `max_evals` of [`Options`].
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use for a unimodal scalar objective on a known interval; use
/// [`brent_min`](crate::brent_min) to also try parabolic steps.
/// `a` and `b` must be finite and distinct, in either order, in coordinate units.
/// `f` returns objective units; absolute x tolerances have coordinate units and
/// relative tolerances are dimensionless. Options must pass [`Options::validate`].
/// Endpoints are approached from inside. A large constant objective offset can
/// limit attainable position accuracy; a small tolerance alone cannot remove it.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite `a` or `b` (`"a"`, `"b"`), `a == b` (`"b"`) or an
/// invalid option; [`Error::NonFiniteValue`] when both first values are not finite;
/// [`Error::IterationLimit`] (with the best point) at `max_iter` or `max_evals`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{Options, golden};
/// let m = golden(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &Options::default()).unwrap();
/// assert!((m.x - 2.0).abs() < 1e-7);
/// ```
///
/// # How it fits
///
/// Call [`bracket_min`](fn@crate::bracket_min) first when you only have two guesses. Use [`brent_min`](fn@crate::brent_min) instead for a smooth curve and fewer calls. The method is [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search).
///
/// # References
///
/// - How it works: `docs/methods/golden.md#golden`.
/// - Kiefer, J. (1953), Sequential minimax search for a maximum, Proceedings of the American Mathematical Society 4(3), pages 502-506; locator: missing; see-also; not read.
/// - Status: complete.
///
/// # See also
///
/// [`brent_min`](crate::brent_min) adds parabolic interpolation;
/// [`bracket_min`](crate::bracket_min) finds bounds from two start points.
pub fn golden<T: Float, F: FnMut(T) -> T>(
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
    let g = T::from_f64(GOLDEN);
    let (mut lo, mut hi) = if a < b { (a, b) } else { (b, a) };
    let mut x1 = lo + g * (hi - lo);
    let mut x2 = hi - g * (hi - lo);
    let (v1, v2) = (f(x1), f(x2));
    let mut evaluations = 2_u32;
    if !v1.is_finite() && !v2.is_finite() {
        return Err(Error::NonFiniteValue { evaluations });
    }
    let (mut f1, mut f2) = (value(v1), value(v2));
    let mut iterations = 0_u32;
    let (x, v, stop) = loop {
        let (xb, fb) = if f1 <= f2 { (x1, f1) } else { (x2, f2) };
        if hi - lo <= T::TWO * options.x_tolerance(xb) {
            break (xb, fb, Stop::Tolerance);
        }
        if iterations >= options.max_iter || evaluations >= options.max_evals {
            return Err(Error::IterationLimit {
                x: xb,
                value: fb,
                iterations,
                evaluations,
            });
        }
        iterations += 1;
        if f1 <= f2 {
            hi = x2;
            x2 = x1;
            f2 = f1;
            x1 = lo + g * (hi - lo);
            if x1 >= x2 {
                break (x2, f2, Stop::NoProgress);
            }
            f1 = value(f(x1));
        } else {
            lo = x1;
            x1 = x2;
            f1 = f2;
            x2 = hi - g * (hi - lo);
            if x2 <= x1 {
                break (x1, f1, Stop::NoProgress);
            }
            f2 = value(f(x2));
        }
        evaluations += 1;
    };
    Ok(Scalar {
        x,
        value: v,
        bracket: (lo, hi),
        iterations,
        evaluations,
        stop,
    })
}

#[rustfmt::skip]
#[path = "generated/golden.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::golden;
    use crate::error::Error;
    use crate::options::Options;
    use crate::outcome::Stop;

    #[test]
    fn finds_the_vertex_of_a_parabola() {
        let o = Options::<f64>::default();
        let m = golden(|x: f64| (x - 1.0) * (x - 1.0), 3.0, -2.0, &o).unwrap();
        assert!((m.x - 1.0).abs() < 1e-7);
        assert_eq!(m.stop, Stop::Tolerance);
        assert_eq!(m.evaluations, m.iterations + 2);
        assert!(m.bracket.0 <= m.x && m.x <= m.bracket.1);
    }

    #[test]
    fn input_errors() {
        let o = Options::<f32>::default();
        let f = |x: f32| x * x;
        assert!(matches!(
            golden(f, f32::NAN, 1.0, &o),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            golden(f, 1.0, 1.0, &o),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            golden(|_x: f32| f32::NAN, 0.0, 1.0, &o),
            Err(Error::NonFiniteValue { evaluations: 2 })
        ));
    }

    #[test]
    fn zero_tolerance_ends_without_progress() {
        let o = Options::<f64> {
            xtol_abs: 0.0,
            xtol_rel: 0.0,
            ..Options::default()
        };
        let m = golden(|x: f64| (x - 0.5) * (x - 0.5), 0.0, 1.0, &o).unwrap();
        assert_eq!(m.stop, Stop::NoProgress);
        assert!((m.x - 0.5).abs() < 1e-7);
    }
}
