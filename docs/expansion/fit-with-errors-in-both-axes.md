# Fit with errors in both axes (Rust)

Module `ricemath_optim_small::odr` (`src/odr.rs`), spec `spec/odr.yaml`, tests `tests/odr.rs`, reference data
`tests/data/odr.tsv` from `tools/oracle/gen_odr.py` (mpmath, 80 digits, no code shared with the crate). No
existing function was changed. `capi/` and the other language folders are not changed except one line
"Not in this language" in each page. The next tasks for the other languages read the signatures below.

Languages that have the functions now: Rust, Go (`go/odr.go`), Ada (`Generic_Odr`) and JavaScript with WebAssembly (`odrFit` and the others, function numbers 52 to 57 of `wasm/src/lib.rs`; the test is `wasm/tests/odr.mjs`). The Excel add-in offers the six `ODR_` functions for the fixed models straight line, polynomial to degree 5, exponential, power law and circle (`excel/src/odr.ts`, test `excel/tests/odr.test.ts`); a cell cannot hold a model callback. The C library (`capi/`, `rm_optimsmall_odr_*` with `_f32` forms, and `rm_optimsmall_odr_fit_model` for the fixed models), Python (ctypes layer), C#, Java, Fortran, COBOL (only `odr_fit_model` and `odr_work_len`) and the Excel XLL (only `odr_fit_model`) have them too. Perl, MATLAB and Octave and R are not done yet.

## Signatures

```rust
pub struct OdrData<'a, T> { n, m, q, x: &[T] /*n m*/, y: &[T] /*n q*/, sigma_x: &[T] /*n m*/, sigma_y: &[T] /*n q*/ }
pub struct OdrDataCov<'a, T> { n, m, q, x, y, cov: &[T] /* n blocks of side m+q: [Sxx Sxy; Sxy' Syy] */ }
pub struct OdrLimits<'a, T> { fixed: Option<&[bool]>, lower: Option<&[T]>, upper: Option<&[T]> }
pub struct OdrOut<'a, T> { delta: &mut [T] /*n m*/, cov: &mut [T] /*p p*/ }
pub struct OdrOutcome<T> { s, dof, scale, iterations, evaluations, stop }
pub fn odr_fit<T, F, D>(model: F, deriv: D, data: &OdrData<T>, beta: &mut [T], out: &mut OdrOut<T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
pub fn odr_fit_cov<T, F, D>(model: F, deriv: D, data: &OdrDataCov<T>, beta, out, options, work) -> Result<OdrOutcome<T>, Error<T>>
pub fn odr_fit_fd<T, F>(model: F, data: &OdrData<T>, beta, out, options, work) -> Result<OdrOutcome<T>, Error<T>>
pub fn odr_fit_implicit<T, F, D>(model: F, deriv: D, data: &OdrData<T>, beta, out, options, work) -> Result<OdrOutcome<T>, Error<T>>
pub fn odr_fixed<T, F, D>(model: F, deriv: D, data: &OdrData<T>, limits: &OdrLimits<T>, beta, out, options, work) -> Result<OdrOutcome<T>, Error<T>>
pub const fn odr_work_len(n: usize, p: usize, m: usize, q: usize) -> usize
```

`model(x, beta, out)` writes the q values; `deriv(x, beta, g, xd)` writes `G = df/dbeta` (q by p) and `X = df/dx`
(q by m), row-major, at the true point `x + delta`. Limits: p <= 32, m <= 8, q <= 8, n q >= p. The results are
`beta` (in place), `out.delta`, `out.cov` (`A^-1`, first order; times `scale = S / dof` for the scaled form), and
the outcome. A singular `Omega` gives `NotPositiveDefinite` with the number of the point in `column`.
`odr_work_len = n m + 2 p p + 4 p + m m + 2 q q + 3 m q + 2 q p + 3 q + 2 m`.

## Measured accuracy (f64, `tests/odr.rs`)

- York line (10 points, weights of the task), tolerances 1e-14: `b0 = 5.47991022`, `b1 = -0.48053341`,
  `S = 11.866353194`, each within 1e-9 (relative) of the minimum of the full sum over beta and all
  corrections (mpmath). With the default tolerances (about 1.5e-8) the error is about 1e-8: set `xtol_abs`
  and `xtol_rel` smaller for 8 digits.
- Exponential, two responses with correlated errors, x scaled by 1e6, fixed parameter, active bound: within 1e-7.
- Circle and ellipse (implicit), and finite differences: within 1e-6.
- With `sigma_x = 0` the result agrees with `levenberg_marquardt_weighted` to 1e-8; the covariance equals the
  inverse of the weighted normal matrix to 1e-8.

## What was left out, and why

- `_u`, `_propagate` and `_f32` versions: the functions are generic over `f32` and `f64` (no `_f32` name is
  needed). A first-order `_u` rule is already the covariance in `out.cov`; no second function was added.
- A weighted-residual (`sigma = 0` in both x and y for one point) case is an error (`Omega` singular), by design.
- The correction loop of a point stops after 50 repeats without an error; a model that makes it diverge
  gives a large `S` and the step is not accepted.
- S has several minima when the errors of x are large against the curvature of the model: give a good start
  value. The covariance is a first-order value. For a straight line the crate `uncertain` of the same family has
  a special function.
- The bounds use projection of the step; the covariance ignores the bounds.
