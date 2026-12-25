# Move from scipy.odr

SciPy removed its module `scipy.odr`. The Rust functions of this crate fit a curve when both x and y have
errors (orthogonal distance regression). This page shows which call replaces which part of `scipy.odr`.
The numbers are checked against an independent oracle: see [Validation of the fits with errors in x and in y](validation-odr.md).

## Which call does which job

| What you did with `scipy.odr` | Call here |
|---|---|
| Explicit fit `y = f(x, beta)`, with slopes | `odr_fit` (one y), `odr_fit_cov` (errors that are linked) |
| Explicit fit, without slopes | `odr_fit_fd` |
| Implicit fit `F(x, beta) = 0`, such as a circle or an ellipse | `odr_fit_implicit` |
| Ordinary least squares (no error in x) | `odr_fit` with `sigma_x` = 0 for each point, or `levenberg_marquardt_weighted` |
| Fixed parameters (`ifixb`) and bounds | `odr_fixed` with `OdrLimits` (explicit fits) |
| Size of the work list | `odr_work_len(n, p, m, q)` |

Two differences in the call: the model here is `model(x, beta, out)` (x first, the reverse of `scipy.odr`), and
the derivative function writes both `df/dbeta` and `df/dx`.

## Weights and standard deviations

This crate takes standard deviations, not weights. With `scipy.odr` weights `weight = 1 / standard deviation^2`, so
give `sigma = 1 / sqrt(weight)`. A standard deviation of a measured value that comes from the uncertainty
types of the crate goes in as it is: the standard deviation of the x value is `sigma_x`, and the
standard deviation of the y value is `sigma_y`. A value of 0 means that the value is exact; two zeros for one point
make the matrix of that point singular and the fit stops with an error that names the point.

## The two covariances

`out.cov` is the covariance from the given errors (first order, not scaled). `out.cov * outcome.scale`
is the scaled covariance, where `scale = S / (n q - p)`. A program that scales the covariance by the residual
variance matches the scaled one; a program that does not matches `out.cov`. To find which one you have, compare
its standard deviations with `sqrt(diag(out.cov))` and with `sqrt(diag(out.cov) * scale)`.

## Example 1: explicit fit (the York line)

```rust
let wx = [1000.0, 1000.0, 500.0, 800.0, 200.0, 80.0, 60.0, 20.0, 1.8, 1.0];
let wy = [1.0, 1.8, 4.0, 8.0, 20.0, 20.0, 70.0, 70.0, 100.0, 500.0];
let sx: Vec<f64> = wx.iter().map(|w| 1.0 / f64::sqrt(*w)).collect();
let sy: Vec<f64> = wy.iter().map(|w| 1.0 / f64::sqrt(*w)).collect();
let data = OdrData { n: 10, m: 1, q: 1, x: &x, y: &y, sigma_x: &sx, sigma_y: &sy };
let model = |x: &[f64], b: &[f64], o: &mut [f64]| o[0] = b[0] + b[1] * x[0];
let deriv = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
    g.copy_from_slice(&[1.0, x[0]]);
    xd[0] = b[1];
};
let mut beta = [5.0, -0.5];
let r = odr_fit(model, deriv, &data, &mut beta, &mut out, &options, &mut work)?;
// beta = [5.47991022, -0.48053341], r.s = 11.866353194
```

Test: `given_the_guide_explicit_example_when_run_then_the_york_values_come_out` in `tests/odr_validation.rs`.

## Example 2: implicit fit (a circle)

The model gives `F(x, beta)`; there is no y, so `q = 1`, `y` is empty and `m = 2`.

```rust
let model = |x: &[f64], b: &[f64], o: &mut [f64]| {
    o[0] = (x[0] - b[0]).powi(2) + (x[1] - b[1]).powi(2) - b[2] * b[2];
};
let r = odr_fit_implicit(model, deriv, &data, &mut beta, &mut out, &options, &mut work)?;
```

Test: `given_the_guide_implicit_example_when_run_then_the_circle_values_come_out`.

## Example 3: ordinary fit

With `sigma_x` = 0 for each point, `odr_fit` gives the weighted least squares answer, and `out.delta` is 0.

```rust
let zero = vec![0.0; n];
let data = OdrData { n, m: 1, q: 1, x: &x, y: &y, sigma_x: &zero, sigma_y: &sy };
```

Test: `given_the_guide_ordinary_example_when_run_then_it_equals_weighted_least_squares`; it compares the
result with `levenberg_marquardt_weighted`.

## What we do not have

- The job codes, the report files and the restart of ODRPACK. There is no check of the derivative function.
- Fixed parameters and bounds in implicit fits: `odr_fixed` is for explicit fits.
- Other output lists of `scipy.odr` (`sd_beta`, `res_var`, `delta`, `eps`): take `sqrt(diag(out.cov))`,
  `outcome.scale` and `out.delta`; `eps` is not given.
- Weights as input (use standard deviations), and a matrix of weights for each point (use `odr_fit_cov` with the covariance).
- Other languages: the functions are in Rust only for now.
- Start values: give a good one. S can have several minima when the errors of x are large against the curvature of the model.
