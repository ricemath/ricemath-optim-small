# Compute finite-difference derivatives

Compute a numerical gradient by central differences (`gradient_fd`) or a numerical Jacobian matrix by forward
differences (`jacobian_fd`), in objective or residual units per parameter unit. Neither needs an analytic derivative.

## Estimate a gradient and a Jacobian matrix

This dimensionless example differentiates `f = x0² + 3 x1` and residuals `[x0 x1, x0 - x1]` at `(2, 1)`.

```rust
use ricemath_optim_small::{Error, gradient_fd, jacobian_fd};

let mut x = [2.0_f64, 1.0];
let mut g = [0.0; 2];
let evaluations = gradient_fd(|v| v[0] * v[0] + 3.0 * v[1], &mut x, &mut g)?;
println!("gradient={g:?} (dimensionless), evaluations={evaluations}");
assert!((g[0] - 4.0).abs() < 1e-8 && (g[1] - 3.0).abs() < 1e-8);
let residual = |v: &[f64], r: &mut [f64]| r.copy_from_slice(&[v[0] * v[1], v[0] - v[1]]);
let mut r0 = [0.0; 2];
residual(&x, &mut r0);
let mut jac = [0.0; 4];
let mut work = [0.0; 2];
jacobian_fd(residual, &mut x, &r0, &mut jac, &mut work)?;
println!("row-major Jacobian={jac:?} (dimensionless)");
for (got, exact) in jac.iter().zip([1.0, 2.0, 1.0, -1.0]) {
    assert!((got - exact).abs() < 1e-6);
}
Ok::<(), Error<f64>>(())
```

## Inputs

Let `n = x.len()`, `m = r0.len()`, `U_j` be parameter units, `V` objective units, and `R_k` residual units.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | `U_j` | Nonempty, all finite | `InvalidInput` |
| `f(x)` | `V` or `R_k` | Finite at each sampled point | `NonFiniteValue` |
| `g` (output) | `V/U_j` | At least `n` entries | `InvalidInput` |
| `r0` | `R_k` | Nonempty residuals at the same `x`; values are not checked | Empty: `InvalidInput` |
| `jac` (output) | `R_k/U_j` | At least `mn` entries, row-major `J[k n + j]` | `InvalidInput` |
| `work` | `R_k` | At least `m` entries | `InvalidInput` |

## Errors

Use `?` to propagate errors. Correct `InvalidInput` using its `name` and `reason`. `NonFiniteValue { evaluations }`
means a sample was NaN or infinite: check the model's domain near `x`. The bits of `x` are restored, also on errors.
Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

[Report](../validation-report.json) `worst` ratios for `f64` / `f32`: `gradient_fd` 1.550 / 1.410; `jacobian_fd` 1.760
/ 0.8704. These are fixture maxima of `|result - oracle| / (u × scale)`, checked against each row's `k`, not global
bounds. The [spec](../../spec/diff.yaml) bounds scale with `eps^(2/3)` for the gradient and `sqrt(eps)` for the Jacobian.

## Pitfalls

Steps are `cbrt(eps) |x_j|` (gradient) and `sqrt(eps) |x_j|` (Jacobian), or the factor alone when the step is zero.
Samples can leave a constrained domain. A very small nonzero `x_j` gives a very small step. A stale `r0` gives a wrong
Jacobian. The gradient costs `2n` evaluations and the Jacobian `n`, plus your `r0` call.

## Related

[Fit nonlinear least squares](fit-nonlinear-least-squares.md), [parameter
covariance](compute-parameter-covariance.md), [guide index](index.md).
