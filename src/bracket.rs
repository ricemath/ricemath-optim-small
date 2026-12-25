//! A downhill search for three points that bracket a minimum (golden-ratio growth).
//!
//! The specification is in `spec/bracket.yaml` and the tests are in `tests/bracket.rs`.
//! Design point D9 of `PLAN.md`.
//!
//! The method (this operation order; `phi = 1.618033988749895` as an `f64` literal; the
//! generator runs these steps in exact arithmetic for route O and in floats for the mirror):
//!
//! ```text
//! fa = f(a)  (not finite: Err(NonFiniteValue { evaluations: 1 }));  fb = value(f(b))
//! fb > fa: swap (a, fa) and (b, fb)            (now the step from a to b goes downhill)
//! c = b + phi (b - a);  fc = value(f(c));  evaluations = 3
//! while fc < fb:
//!     evaluations >= max_evals: Err(IterationLimit { x: c, value: fc, iterations: 0, evaluations })
//!     a, fa = b, fb;  b, fb = c, fc;  c = b + phi (b - a)
//!     c not finite: Err(IterationLimit { x: b, value: fb, iterations: 0, evaluations })
//!     fc = value(f(c));  evaluations += 1
//! return Bracket { a, b, c, fa, fb, fc, evaluations }
//! ```
//!
//! A unimodal function has its minimum between `a` and `c`. The middle value is the smallest
//! of the three (`fb <= fa` and `fb <= fc`). Equal values do not swap and do not grow.
//!
//! Source provenance for the method citations in the spec: read: none; locator: missing.
//! The method descriptions here state the implemented mathematics; no source text was read.

use core::cmp::Ordering;

use crate::error::{Error, check_finite, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Bracket, value};

/// The golden-ratio growth factor `(1 + sqrt(5)) / 2` as an `f64` literal.
const PHI: f64 = 1.618_033_988_749_895;

/// Finds an interval that holds a valley, when you only know two start points. Use it before a one-input minimizer when you do not know where to search.
///
/// Finds three points that bracket a minimum of `f` by downhill golden-ratio growth.
///
/// `a` and `b` are start points, not an interval. Inputs are checked in this order: `a`
/// finite (`"a"`), `b` finite and different from `a` (`"b"`), then [`Options::validate`].
/// Only `max_evals` limits the search. The points are ordered so that the step from `a` to
/// `b` goes downhill (`f(b) > f(a)` swaps the pair; equal values stay). Then
/// `c = b + phi * (b - a)` with `phi = 1.618033988749895`, and the triple shifts forward
/// while `f(c) < f(b)`. An equal value stops. After `f(a)`, a value that is not finite
/// counts as `+infinity`.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// Use before a scalar minimization when no enclosing interval is known; use
/// [`brent_min`](crate::brent_min) directly when bounds are already known.
/// `a` and `b` must be finite and distinct, in the caller's coordinate units;
/// `f` returns the caller's objective units. Options must pass [`Options::validate`].
/// Only `max_evals` limits growth. The start points do not constrain the search:
/// a monotone objective may exhaust the budget without producing a bracket.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite `a` or `b`, for `a == b`, or for an invalid
/// option. [`Error::NonFiniteValue`] when `f(a)` is not finite, with one evaluation.
/// [`Error::IterationLimit`] (iterations `0`, the best point so far) when the next growth
/// step would pass `max_evals`, or when that next `c` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::Options;
/// use ricemath_optim_small::bracket_min;
/// let found = bracket_min(|x: f64| (x - 2.0) * (x - 2.0), 5.0, 4.0, &Options::default()).unwrap();
/// assert!(found.fb <= found.fa && found.fb <= found.fc);
/// let lo = found.a.min(found.c);
/// let hi = found.a.max(found.c);
/// assert!(lo < 2.0 && 2.0 < hi);
/// ```
///
/// # How it fits
///
/// Call it before [`golden`](fn@crate::golden) or [`brent_min`](fn@crate::brent_min) and give them the outer points `a` and `c` as limits. [`powell`](fn@crate::powell) calls it for each line search. The growth steps use the [golden ratio](https://en.wikipedia.org/wiki/Golden_ratio).
///
/// # References
///
/// - How it works: `docs/methods/bracket.md#bracket_min`.
/// - Kind: algorithm; the method section states the derivation or definition.
/// - Status: open: textbook bracket search with golden-ratio growth; no source named or read.
///
/// # See also
///
/// [`brent_min`](crate::brent_min) refines a bounded minimum;
/// [`golden`](fn@crate::golden) uses only golden-section steps.
pub fn bracket_min<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    mut a: T,
    mut b: T,
    options: &Options<T>,
) -> Result<Bracket<T>, Error<T>> {
    check_finite("a", a)?;
    check_finite("b", b)?;
    if a.partial_cmp(&b) == Some(Ordering::Equal) {
        return Err(invalid("b", "must differ from a"));
    }
    options.validate()?;
    let mut fa = f(a);
    let mut evaluations = 1_u32;
    if !fa.is_finite() {
        return Err(Error::NonFiniteValue { evaluations });
    }
    let mut fb = value(f(b));
    evaluations += 1;
    if fb > fa {
        (a, b, fa, fb) = (b, a, fb, fa);
    }
    let phi = T::from_f64(PHI);
    let mut c = b + phi * (b - a);
    let mut fc = value(f(c));
    evaluations += 1;
    while fc < fb {
        if evaluations >= options.max_evals {
            return Err(Error::IterationLimit {
                x: c,
                value: fc,
                iterations: 0,
                evaluations,
            });
        }
        (a, fa, b, fb) = (b, fb, c, fc);
        c = b + phi * (b - a);
        if !c.is_finite() {
            return Err(Error::IterationLimit {
                x: b,
                value: fb,
                iterations: 0,
                evaluations,
            });
        }
        fc = value(f(c));
        evaluations += 1;
    }
    Ok(Bracket {
        a,
        b,
        c,
        fa,
        fb,
        fc,
        evaluations,
    })
}
