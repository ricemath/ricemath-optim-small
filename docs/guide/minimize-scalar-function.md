# Minimize a scalar function within bounds

Find a bounded scalar minimum with Brent's method (`brent_min`) or Kiefer's
golden-section search (`golden`), in caller-defined coordinate and objective units.
Use `bracket_min` to search downhill from two starts when bounds are unknown.

## Find a bounded or bracketed minimum

This dimensionless quadratic returns points, values, brackets, counts, and stop reasons.

```rust
use ricemath_optim_small::{Error, Options, bracket_min, brent_min, golden};

let options = Options::<f64>::default();
let objective = |x: f64| (x - 2.0) * (x - 2.0);
let bounded = brent_min(objective, 0.0, 5.0, &options)?;
let section = golden(objective, 0.0, 5.0, &options)?;
let bracket = bracket_min(objective, 0.0, 1.0, &options)?;
let searched = brent_min(objective, bracket.a, bracket.c, &options)?;
for result in [bounded, section, searched] {
    println!("x={} (dimensionless), f={}", result.x, result.value);
    assert!((result.x - 2.0).abs() <= options.x_tolerance(2.0));
}
assert!(bracket.fb <= bracket.fa && bracket.fb <= bracket.fc);
Ok::<(), Error<f64>>(())
```

## Inputs

Let `U` be coordinate units and `V` objective units.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `a`, `b` | `U` | Finite, distinct; either order | `InvalidInput` |
| `f(x)` | `V` | Unimodal for an interval minimum; start rule below | `NonFiniteValue` at start; trials compare as infinity |
| `xtol_abs`, `xtol_rel` | `U`, dimensionless | Finite, nonnegative | `InvalidInput` |
| Other option tolerances | Field units | Finite, nonnegative | `InvalidInput` |
| `max_iter`, `max_evals` | Counts | Positive | `InvalidInput` |

## Errors

Propagate errors with `?`, as above, or inspect `InvalidInput { name, reason }`
and correct that input. Brent requires a finite first value; bracketing requires
finite `f(a)`. Golden returns `NonFiniteValue` only if both first inner values
are non-finite. Fix the objective or starting interval before retrying.
`IterationLimit` carries the best point and value; inspect them before increasing limits.
Bracketing uses the evaluation limit; growth overflow also returns `IterationLimit`.
`Error` is non-exhaustive: include a fallback arm when matching.

## Accuracy

[Report](../validation-report.json) `worst` ratios for `f64` / `f32` are
`golden`: 0.7559 / 0.7330; `brent_min`: 1.979 / 1.919;
`bracket_min`: 0.5172 / 0.4329. These are fixture maxima of
`|result - oracle| / (u × scale)`, checked against each row's `k`, not global bounds.
See [scalar spec](../../spec/brent.yaml) and [bracket spec](../../spec/bracket.yaml).

## Pitfalls

Bracket starts are not bounds; the search can leave them. Multiple minima defeat
the unimodal assumption. Endpoint minima and large objective offsets limit coordinate
resolution. `f32` has its own epsilon-based defaults; smaller tolerances cannot remove
rounding. A successful `NoProgress` stop can mean no representable inner point remains.

## Related

[Nelder-Mead and Powell](minimize-without-derivatives.md),
[golden-section spec](../../spec/golden.yaml), [Options](../../src/options.rs).
