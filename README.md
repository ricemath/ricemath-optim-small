# ricemath-optim-small

Small optimizers in Rust for `f32` and `f64`: bounded 1-D minimization (golden section, Brent), a downhill
bracket search, Nelder-Mead and Powell for minimization without derivatives, Levenberg-Marquardt for
nonlinear least squares (with a caller Jacobian or a forward-difference Jacobian), the covariance of the
fitted parameters, and the helpers that these need (Cholesky solve, finite-difference gradient and
Jacobian). The caller gives the function as a closure and the work memory as slices: no allocation,
`no_std`, no unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, golden-section search, the oracle fixtures of every planned item
and the gate. The SkyBuild factory writes the other items row by row (`PLAN.md`). Nothing is on crates.io;
the crate has `publish = false`.

Every method is checked against an mpmath oracle at 70 digits: the minimizer of each test problem in closed
form (or the root of its gradient), with a bound from the tolerances, the Hessian at the minimizer and the
rounding of the function; an independent mpmath route; scipy values as a coarse check; and evaluation counts
against a float mirror of the stated method.

```rust
use ricemath_optim_small::{Options, golden};

let m = golden(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &Options::default()).unwrap();
// m.x is close to 2; m.evaluations counts the calls of the closure.
```

The crate is unit-neutral: `x`, `f` and the tolerances are in the units of the caller.

## Functions

The release row fills this table (item, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
