//! The Nelder-Mead simplex method for a minimum without derivatives.
//!
//! Status: planned. Row `NELDER-MEAD` writes this module and its test file
//! `tests/nelder_mead.rs`, and sets `status: implemented` in `spec/nelder_mead.yaml`. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn nelder_mead<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub const fn nelder_mead_work_len(n: usize) -> usize
//! ```
//!
//! `nelder_mead_work_len(n) = (n + 1) n + (n + 1) + 3 n`: the `n + 1` vertices (row by row),
//! their values, the centroid, and two trial points. Inputs, in this order: `x` not empty and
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
