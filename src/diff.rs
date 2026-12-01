//! Finite-difference derivatives: the central-difference gradient and the forward-difference
//! Jacobian.
//!
//! Status: planned. Row `FINITE-DIFFERENCES` writes this module and its test file
//! `tests/diff.rs`, and sets `status: implemented` in `spec/diff.yaml`. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn gradient_fd<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &mut [T], g: &mut [T]) -> Result<u32, Error<T>>
//! pub fn jacobian_fd<T: Float, F: FnMut(&[T], &mut [T])>(f: F, x: &mut [T], r0: &[T], jac: &mut [T], work: &mut [T]) -> Result<u32, Error<T>>
//! ```
//!
//! Both return the number of evaluations (`2 n` and `n`) and leave `x` unchanged (each
//! component is put back to its bits). `jac` is row-major: `jac[k n + j] = d r_k / d x_j`, `m =
//! r0.len()` rows. Inputs, in this order: `x` not empty and each value finite (`"x"`);
//! `gradient_fd`: `g.len() >= n` (`"g"`); `jacobian_fd`: `r0` not empty (`"r0"`),
//! `jac.len() >= m n` (`"jac"`), `work.len() >= m` (`"work"`). A value of `f` that is not
//! finite gives `Err(NonFiniteValue { evaluations })`.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! gradient_fd:  h0 = cbrt(EPSILON);  for j in 0..n:
//!     xj = x[j];  h = h0 |xj|;  h == 0: h = h0
//!     xp = xj + h;  xm = xj - h;  x[j] = xp: fp = f(x);  x[j] = xm: fm = f(x);  x[j] = xj
//!     g[j] = (fp - fm) / (xp - xm)
//! jacobian_fd:  h0 = sqrt(EPSILON);  for j in 0..n:
//!     xj = x[j];  h = h0 |xj|;  h == 0: h = h0
//!     x[j] = xj + h;  h = x[j] - xj  (the step that the float sum made);  f(x, work);  x[j] = xj
//!     for k in 0..m: jac[k n + j] = (work[k] - r0[k]) / h
//! ```
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Fixture rows: `gradient_fd` (index: the component of `g`) and `jacobian_fd` (index: the
//! row-major entry of `jac`; the test computes `r0` with the problem's residual function).
