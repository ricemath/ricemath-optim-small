//! Powell's direction-set method for a minimum without derivatives.
//!
//! Status: planned. Row `POWELL` writes this module and its test file `tests/powell.rs`, and
//! sets `status: implemented` in `spec/powell.yaml`. Nothing else is in this file yet. It uses
//! `crate::bracket::bracket_min` and `crate::brent::brent_min` (rows `BRACKET-MINIMUM` and
//! `BRENT-MINIMIZE`) for its line searches.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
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
