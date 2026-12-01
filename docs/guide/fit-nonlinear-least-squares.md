# Fit nonlinear least squares

Fit residuals with Levenberg-Marquardt using a caller Jacobian or forward
differences. Parameters use caller-defined units; cost is half the sum of
squared residuals, in squared residual units.

## Fit with a supplied or estimated Jacobian

This dimensionless example fits `y = a x` at `(1, 2), (2, 4), (3, 6)`.
The same API accepts nonlinear residuals. Each callback must fill every entry.

```rust
use ricemath_optim_small::{Error, Options, levenberg_marquardt};
use ricemath_optim_small::{levenberg_marquardt_fd, lm_work_len};

let residual = |p: &[f64], r: &mut [f64]| {
    for (ri, t) in r.iter_mut().zip([1.0, 2.0, 3.0]) {
        *ri = p[0] * t - 2.0 * t;
    }
};
let jacobian = |_: &[f64], j: &mut [f64]| j.copy_from_slice(&[1.0, 2.0, 3.0]);
let options = Options::<f64>::default();
let mut work = vec![0.0; lm_work_len(3, 1)];
let mut p = [0.5];
let fit = levenberg_marquardt(residual, jacobian, &mut p, 3, &options, &mut work)?;
println!("supplied J: a={} (dimensionless), cost={}", p[0], fit.value);
assert!((p[0] - 2.0).abs() <= options.x_tolerance(2.0));
let mut p = [0.5];
let fit = levenberg_marquardt_fd(residual, &mut p, 3, &options, &mut work)?;
println!("estimated J: a={} (dimensionless), cost={}", p[0], fit.value);
assert!((p[0] - 2.0).abs() <= options.x_tolerance(2.0));
Ok::<(), Error<f64>>(())
```

## Inputs

Let `n = x.len()`, `m` be residual count, `U_i` parameter units, and `R` residual units.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `x`, `m` | `U_i`, count | Finite nonempty `x`; `m >= n` | `InvalidInput` |
| Residual callback | `R` | Fill all `m` entries; finite at start | `NonFiniteValue` at start; non-finite trials have infinite cost |
| Jacobian callback | `R/U_i` | Fill all `mn` entries, row-major | No separate entry validation; supply finite, correct derivatives |
| `work` | Float elements | At least `mn + 2m + 2n² + 3n` | `InvalidInput` |
| `xtol_abs`, `xtol_rel`, `gtol` | Coordinate, dimensionless, `R²/U_i` | Finite, nonnegative | `InvalidInput` |
| f tolerances; iteration / evaluation limits | `R²`, dimensionless; counts | Finite nonnegative tolerances; positive limits | `InvalidInput` |

## Errors

Propagate with `?`, or correct the input named by `InvalidInput` before retrying.
Fix non-finite starting residuals. Finite-difference Jacobian samples can also
return `NonFiniteValue`. `IterationLimit` carries best cost and leaves best parameters
in `x`; its scalar `x` field is NaN. Inspect those before raising limits.
Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

[Report](../validation-report.json) `worst` ratios for `f64` / `f32`:
caller Jacobian 0.7106 / 0.5310; forward differences 0.5412 / 0.4867.
These are fixture maxima of `|result - oracle| / (u × scale)`, checked against
each row's `k`, not universal fit accuracy. See [LM spec](../../spec/lm.yaml).

## Pitfalls

Return residuals, not squared residuals or cost. Use compatible residual units.
Scale parameters consistently; `gtol` bounds the largest component of `Jᵀr`.
This gain-ratio damping is not MINPACK's scaled trust region. `f32` finite
differences and large residual offsets limit resolution. No box constraints apply.
Only x tolerances, `gtol`, and limits control LM; f tolerances are still validated.

## Related

[Parameter covariance](compute-parameter-covariance.md),
[derivative-free minimization](minimize-without-derivatives.md), [Jacobian helper](../../src/diff.rs).
