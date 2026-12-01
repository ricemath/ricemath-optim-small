//! A downhill search for three points that bracket a minimum (golden-ratio growth).
//!
//! Status: planned. Row `BRACKET-MINIMUM` writes this module and its test file
//! `tests/bracket.rs`, and sets `status: implemented` in `spec/bracket.yaml`. Nothing else is
//! in this file yet.
//!
//! Item to write (keep the signature exactly; the spec file holds the formula, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn bracket_min<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Bracket<T>, Error<T>>
//! ```
//!
//! `a` and `b` are two start points (not an interval). Inputs, in this order: `a` finite
//! (`"a"`), `b` finite and not equal to `a` (`"b"`), then `options.validate()`. Uses only
//! `max_evals`. The result type is `crate::outcome::Bracket` (a struct literal inside the
//! crate).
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
//! Fixture rows: `bracket_min` (index 0 to 5: `a`, `b`, `c`, `fa`, `fb`, `fc`; unit eps: the
//! float run must equal the exact run to rounding), with the error rows `InvalidInput:a`,
//! `InvalidInput:b`, `NonFiniteValue` and `IterationLimit` (a function that falls without end).
