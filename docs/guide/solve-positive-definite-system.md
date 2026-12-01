# Solve a positive definite linear system

Solve `A x = b` for a symmetric positive definite (SPD) matrix by Cholesky factorization `A = L Lᵀ`
(`cholesky_factor`, then `cholesky_solve`). The solution has right-hand side units divided by matrix units.

## Factor with Cholesky and solve

This dimensionless 2 by 2 system has the solution `[0.5, 0]`. Both calls overwrite their slice.

```rust
use ricemath_optim_small::{Error, cholesky_factor, cholesky_solve};

let mut a = [4.0_f64, 2.0, 2.0, 3.0];
let mut b = [2.0, 1.0];
cholesky_factor(&mut a, 2)?;
cholesky_solve(&a, 2, &mut b)?;
println!("x={b:?} (dimensionless)");
assert!((b[0] - 0.5).abs() <= 4.0 * f64::EPSILON);
assert!(b[1].abs() <= 4.0 * f64::EPSILON);
Ok::<(), Error<f64>>(())
```

## Inputs

Let `A` and `B` be the units of the matrix and the right-hand side, with one unit for all entries of each.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Count | `n >= 1` | `InvalidInput` |
| `a` | `A` | At least `n²` row-major entries; symmetric positive definite | Short: `InvalidInput`; failed pivot: `NotPositiveDefinite` |
| `l` | `sqrt(A)` | At least `n²` entries; the factor from `cholesky_factor` | Short: `InvalidInput`; pivots are not checked |
| `b` | `B` in, `B/A` out | At least `n` entries | `InvalidInput` |

## Errors

Use `?` to propagate errors. Correct `InvalidInput` using its `name` and `reason`. `NotPositiveDefinite { column }`
names the first pivot that is not greater than zero (NaN included): the matrix is singular or indefinite in the chosen
arithmetic. Earlier columns may already be overwritten, so keep a copy if you need `A` again. Include a fallback arm
when matching the non-exhaustive `Error` enum.

## Accuracy

[Report](../validation-report.json) `worst` ratios for `cholesky_solve`: 0.2500 (`f64`) and 0.5349 (`f32`). These are
fixture maxima of `|result - oracle| / (u × scale)`, checked against each row's `k`, not global bounds. The
[spec](../../spec/linalg.yaml) bound scales with `eps × (|A⁻¹| (|A| |x| + |b|))_i`.

## Pitfalls

Only the lower triangle of `a` is read; symmetry is not checked, and the upper triangle stays unchanged. Pass the
factor, not the original matrix, to `cholesky_solve`. Reuse one factor for several right-hand sides. Do not use this
method for a matrix that is not symmetric.

## Related

[Parameter covariance](compute-parameter-covariance.md), [Cholesky source](../../src/linalg.rs), [guide
index](index.md).
