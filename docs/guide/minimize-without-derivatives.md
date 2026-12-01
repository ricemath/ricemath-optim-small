# Minimize a function without derivatives

Minimize a scalar objective of several variables without derivatives using the
Nelder-Mead simplex or Powell direction-set method, in caller-defined units.
Both methods write the best coordinates into your `x` slice.

## Minimize with Nelder-Mead and Powell

This dimensionless sphere has its minimum at the origin. Reserve workspace using
each method's length helper; the library allocates nothing.

```rust
use ricemath_optim_small::{Error, Options, nelder_mead, nelder_mead_work_len};
use ricemath_optim_small::{powell, powell_work_len};

let options = Options::<f64>::default();
let objective = |x: &[f64]| x.iter().map(|v| v * v).sum::<f64>();
let mut x = [1.0, 2.0, 3.0];
let mut work = vec![0.0; nelder_mead_work_len(x.len())];
let minimum = nelder_mead(objective, &mut x, &options, &mut work)?;
println!("Nelder-Mead: x={x:?} (dimensionless), f={}", minimum.value);
assert!(x.iter().all(|v| v.abs() <= options.x_tolerance(3.0)));
let mut x = [1.0, 2.0, 3.0];
let mut work = vec![0.0; powell_work_len(x.len())];
let minimum = powell(objective, &mut x, &options, &mut work)?;
println!("Powell: x={x:?} (dimensionless), f={}", minimum.value);
assert!(x.iter().all(|v| v.abs() <= options.x_tolerance(3.0)));
Ok::<(), Error<f64>>(())
```

## Inputs

Let `n = x.len()`, `U_i` be coordinate units, and `V` be objective units.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` | `U_i` | Nonempty, all finite | `InvalidInput` |
| `f(x)` | `V` | Finite at start | `NonFiniteValue`; non-finite trials compare as infinity |
| Nelder-Mead `work` | Float elements | At least `(n + 1)n + (n + 1) + 3n` | `InvalidInput` |
| Powell `work` | Float elements | At least `n² + 3n` | `InvalidInput` |
| Absolute x / f tolerances | Coordinate / `V` | Finite, nonnegative | `InvalidInput` |
| Relative tolerances, `gtol` | Dimensionless, gradient units | Finite, nonnegative | `InvalidInput` |
| Iteration / evaluation limits | Counts | Positive | `InvalidInput` |

## Errors

Use `?` to propagate errors. Correct `InvalidInput` using its `name` and `reason`.
Fix non-finite starting values. `IterationLimit` leaves the best point in `x`
and carries its value; its scalar `x` field is NaN. Powell can also return it
for a failed line search. Inspect progress before changing limits or scaling.
Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

[Report](../validation-report.json) `worst` ratios for `f64` / `f32`:
Nelder-Mead 0.3133 / 0.2021; Powell 0.005271 / 0.08128.
These fixture maxima are `|result - oracle| / (u × scale)`, compared with each
row's `k`, not general coordinate error bounds. Bounds include tolerances,
curvature, and objective rounding: [Nelder-Mead spec](../../spec/nelder_mead.yaml),
[Powell spec](../../spec/powell.yaml).

## Pitfalls

These methods have no box constraints. Scale coordinates to comparable magnitudes:
one x tolerance serves the whole slice. Nelder-Mead starts with offsets
`0.05 max(|x_i|, 1)`. Large objective offsets and `f32` rounding limit resolution.
A stop reason describes a stopping rule, not proof of a global minimum.

## Related

[Scalar line searches](minimize-scalar-function.md),
[least-squares fitting](fit-nonlinear-least-squares.md), [Options](../../src/options.rs).
