//! Brent's method for a minimum on a closed interval: golden-section steps and parabolic steps.
//!
//! Status: planned. Row `BRENT-MINIMIZE` writes this module and its test file `tests/brent.rs`,
//! and sets `status: implemented` in `spec/brent.yaml`. Nothing else is in this file yet.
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
