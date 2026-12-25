# Calibration curves (Rust): note for the language tasks

Module `ricemath_optim_small::calibration` (`src/calibration.rs`), spec `spec/calibration.yaml`,
tests `tests/calibration.rs`, reference rows `tests/data/calibration_curves.tsv` made by
`tools/oracle/gen_calibration_curves.py` (mpmath, 40 digits, no code shared with the crate).
No existing function was changed. `capi/` and the other language folders are not changed.

## Languages that have the functions now

Rust and Go (`go/calibration.go`, all 11 functions, replay of the same reference rows in
`go/calibration_test.go`). Ada: `Generic_Calibration` (with the weighted Levenberg-Marquardt and
`Generic_Covariance` it needs), all 11 functions, replay of the same reference rows with the same bounds in
`ada/tests/check_calibration.adb` (`Long_Float`; `Float` has the round trip), and a checked example on
`docs/ada.md`. WebAssembly and JavaScript: all 11 functions as `curveValue`, `curveFit` and so on (wire
functions 29 to 39 in `wasm/src/lib.rs`), replay of the same rows in `wasm/tests/calibration.mjs`, a section
with a checked example for each on `wasm/js/README.md`. The Excel add-in: all 11 as custom functions `CURVE_VALUE`, `CURVE_FIT` and so on
(`excel/src/functions.ts`), replay of the same rows in `excel/tests/calibration.test.ts`, a section with a
checked example for each on `docs/excel.md`.

## Parameter forms

With `u = b (ln x - ln c)`:

| `Curve` | Formula | `p` |
|---|---|---|
| `Logistic4` | `f = d + (a - d) / (1 + exp(u))` | `[a, b, ln c, d]` |
| `Logistic5` | `f = d + (a - d) / (1 + exp(u))^g`, `g > 0` | `[a, b, ln c, d, g]` |
| `MichaelisMenten` | `f = vmax x / (km + x)` | `[vmax, ln km]` |

`ln` is the natural logarithm; for a base-10 slope `b10` use `b = b10 ln 10`. For `b > 0` the response
runs from `a` (small `x`) to `d` (large `x`); the sign of the slope is carried by `a` against `d`. The
half response is `(a + d) / 2` (`vmax / 2`). For `Logistic5` it is at
`ln x = ln c + ln(2^(1/g) - 1) / b`, not at `x = c`. The parameter is `ln c`, so `c` stays positive in a fit.
Weights multiply the squared residuals (`w = 1 / s^2`). Logarithms and exponentials run in `f64` through
`libm` and are rounded to `T` (the same rule as `cholesky_logdet`).

## New signatures

`Curve` is `#[non_exhaustive] enum { Logistic4, Logistic5, MichaelisMenten }` with
`pub const fn param_count(self) -> usize` (4, 5, 2). The errors are `Error::InvalidInput` with the name of
the argument: `p`, `x`, `y`, `weights`, `grad`, `cov`, `sigma_y`, `work`; the other errors are those of
`levenberg_marquardt_weighted` and `covariance`.

```text
pub fn curve_value<T: Float>(curve: Curve, p: &[T], x: T) -> Result<T, Error<T>>
pub fn curve_gradient<T: Float>(curve: Curve, p: &[T], x: T, grad: &mut [T]) -> Result<T, Error<T>>
pub fn curve_start<T: Float>(curve: Curve, x: &[T], y: &[T], p: &mut [T]) -> Result<(), Error<T>>
pub fn curve_work_len(curve: Curve, m: usize) -> usize
pub fn curve_fit<T: Float>(curve: Curve, x: &[T], y: &[T], weights: &[T], p: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
pub fn curve_covariance<T: Float>(curve: Curve, x: &[T], weights: &[T], p: &[T], cost: T, cov: &mut [T], work: &mut [T]) -> Result<(), Error<T>>
pub fn curve_value_u<T: Float>(curve: Curve, p: &[T], cov: &[T], x: T) -> Result<(T, T), Error<T>>
pub fn curve_inverse<T: Float>(curve: Curve, p: &[T], y: T) -> Result<T, Error<T>>
pub fn curve_inverse_u<T: Float>(curve: Curve, p: &[T], cov: &[T], y: T, sigma_y: T) -> Result<(T, T), Error<T>>
pub fn curve_half_response<T: Float>(curve: Curve, p: &[T]) -> Result<T, Error<T>>
pub fn curve_half_response_u<T: Float>(curve: Curve, p: &[T], cov: &[T]) -> Result<(T, T), Error<T>>
```

A signal on or outside a plateau gives `InvalidInput` named `y` (no number). Data with no curve gives
`InvalidInput` named `y` from `curve_start` (equal end plateaus, or all-zero Michaelis-Menten responses).
`curve_work_len` is `max(lm_work_len(m, n), m n + n n + n)`. `curve_covariance` needs `m > n`. The
functions are not re-exported at the crate root; they are in `calibration`.

## Accuracy (the bounds the tests check against mpmath, 40 digits)

| Quantity | Bound |
|---|---|
| value | 1e-13 relative |
| derivatives | 1e-11 relative (floor `1e-13` times the largest derivative) |
| inverse (signal is the rounded `f64` value) | 1e-9 relative |
| value, inverse and half-response uncertainty | 1e-9, 1e-7 and 1e-7 relative |
| half response | 1e-10 relative |
| fit to exact data (`xtol` 1e-13) | 1e-6 |
| fit to fixed noise, against Gauss-Newton in mpmath | 1e-5 relative or absolute; cost 1e-6 |
| covariance of the fit | 1e-3 relative (floor `1e-3` times the largest entry) |

These are test bounds, not the smallest bounds that hold. The `f32` test checks a round trip to 1e-3.

## Left out, with the reason

- `_u` versions of `curve_gradient`, `curve_start`, `curve_fit`, `curve_covariance` and `curve_work_len`:
  they have no first-order uncertainty rule (the covariance and the uncertainty of the fit are the other
  functions).
- Separate functions for each curve (`logistic4_value`, and so on): one `Curve` argument replaces them, so
  a binding has 11 functions, not 33.
- Fit of a fixed `g`, bounded fits and robust loss for these curves: use `levenberg_marquardt_robust` with
  `curve_gradient` by hand.
- Prediction intervals of a new reading and the uncertainty at a plateau: the first-order rule is poor there.
- The `PLAN.md` "Later" list has no item of these curves, so no line was removed.
- No fitted constant was written from memory; every reference value comes from the generator.

## Languages that have the functions now

- C (`capi/`): all 11 functions, `f64` and `f32`, as `rm_optimsmall_curve_*`; the curve is a `uint32_t` code (0, 1, 2).
- C# (`csharp/`): `OptimSmall.Curve*` with the `Curve` enum; Java (`java/`): `OptimSmall.curve*` with the codes `LOGISTIC4`, `LOGISTIC5` and `MICHAELIS_MENTEN`.
- Python (`python/`, the ctypes module `curve_*` with `Curve`; the pyo3 module does not have them), Perl (`Math::RiceMath::OptimSmall`), MATLAB and Octave (`+ricemath/+optimsmall/curve_*`), R (`r/`), Fortran (`fortran/`).
- COBOL (`cobol/`): the C exports are called in `cobol/tests/check.cob` (`TEST-CURVES`: value, inverse, half response, one invalid curve code); the folder has no user page.
- Not offered: Excel XLL (no worksheet form; named with the reason in `docs/excel-xll.md`), and the pyo3 module.
