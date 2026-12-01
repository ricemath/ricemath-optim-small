# Compute fitted parameter covariance

Compute linearized least-squares parameter covariance with `covariance` from the final Jacobian and fit cost. Entry `(i,
j)` has parameter `i` units times parameter `j` units; diagonal entries are variances, not standard deviations.

## Estimate covariance after a fit

For a dimensionless constant fit to observations `[1, 2, 3]`, the fitted mean is `2`. Its residuals are `[1, 0, -1]`,
cost is `1`, and Jacobian is all ones. The example uses these final-fit quantities, not an optimizer's scratch buffer.

```rust
use ricemath_optim_small::{Error, covariance};

let jacobian = [1.0_f64, 1.0, 1.0];
let residuals = [1.0_f64, 0.0, -1.0];
let cost = residuals.iter().map(|r| r * r).sum::<f64>() / 2.0;
let mut cov = [0.0];
let mut work = [0.0; 2];
covariance(&jacobian, 3, 1, cost, &mut cov, &mut work)?;
println!("variance={} (dimensionless squared)", cov[0]);
assert!((cov[0] - 1.0 / 3.0).abs() <= f64::EPSILON);
Ok::<(), Error<f64>>(())
```

## Inputs

The method is `s²(JᵀJ)⁻¹`, with `s² = 2 cost / (m - n)`. Let `R` denote common residual units and `U_i` parameter units.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n`, `m` | Counts | `n >= 1`, `m > n` | `InvalidInput` |
| `jac` | `R/U_i` | At least `mn` entries, row-major final Jacobian; `JᵀJ` positive definite | Short: `InvalidInput`; failed pivot: `NotPositiveDefinite` |
| `cost` | `R²` | Finite, nonnegative; half the residual sum of squares | `InvalidInput` |
| `cov` | `U_i U_j` | At least `n²` output entries | `InvalidInput` |
| `work` | Float elements | At least `n² + n` | `InvalidInput` |

## Errors

Use `?` to propagate errors, or inspect `InvalidInput { name, reason }` and fix dimensions, cost, or buffer lengths.
`NotPositiveDefinite { column }` identifies the first failed Cholesky pivot. Check for dependent parameters or zero
Jacobian columns and rescale the model before retrying. Work may already be overwritten. Include a fallback arm when
matching the non-exhaustive `Error` enum.

## Accuracy

[Report](../validation-report.json) has `worst` ratios 0.9467 (`f64`) and 1.115 (`f32`). These fixture maxima are
`|result - oracle| / (u × scale)`, compared with each row's `k`, not statistical confidence levels or global bounds. The
[spec](../../spec/covariance.yaml) scales the rounding bound by `eps × s² (|A⁻¹| |A| |A⁻¹|)_ij`, where `A = JᵀJ`. Route
X checks symmetry and `A cov = s² I`; it has no independent library value.

## Pitfalls

Pass half the sum of squares, not the full sum. Recompute the Jacobian at the returned parameters; LM workspace is
scratch memory. An exactly determined fit (`m = n`) cannot supply this residual variance estimate. Zero cost gives zero
covariance only when the normal matrix factors. Ill-conditioning and `f32` rounding can destroy positive definiteness.
This is a linearized estimate.

## Related

[Fit nonlinear least squares](fit-nonlinear-least-squares.md), [finite-difference Jacobian](../../src/diff.rs),
[Cholesky helpers](../../src/linalg.rs).
