# ricemath-optim-small

Small optimizers in Rust for `f32` and `f64`: bounded 1-D minimization (golden section, Brent), a downhill
bracket search, Nelder-Mead and Powell for minimization without derivatives, Levenberg-Marquardt for
nonlinear least squares (with a caller Jacobian or a forward-difference Jacobian), the covariance of the
fitted parameters, and the helpers that these need (Cholesky solve, finite-difference gradient and
Jacobian). The caller gives the function as a closure and the work memory as slices: no allocation,
`no_std`, no unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 items are implemented and validated. Version 0.1.0 is ready for the owner;
nothing is on crates.io yet, and `publish = false` remains set. See the
[release checklist](docs/release-checklist-0.1.md) and [changelog](CHANGELOG.md).

Every method is checked against an mpmath oracle at 70 digits: the minimizer of each test problem in closed
form (or the root of its gradient), with a bound from the tolerances, the Hessian at the minimizer and the
rounding of the function; an independent mpmath route; scipy values as a coarse check; and evaluation counts
against a float mirror of the stated method.

```rust
use ricemath_optim_small::{Options, golden};

let m = golden(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &Options::default()).unwrap();
// m.x is close to 2; m.evaluations counts the calls of the closure.
```

Minimize a two-variable quadratic without derivatives. The work array is caller-owned:

```rust
use ricemath_optim_small::{Options, nelder_mead, nelder_mead_work_len};

let mut x = [0.0_f64, 0.0];
let mut work = [0.0; nelder_mead_work_len(2)];
let minimum = nelder_mead(
    |p| (p[0] - 1.0).powi(2) + (p[1] + 2.0).powi(2),
    &mut x,
    &Options::default(),
    &mut work,
).unwrap();
assert!((x[0] - 1.0).abs() < 1e-6 && (x[1] + 2.0).abs() < 1e-6);
assert!(minimum.value < 1e-12);
```

Fit `y = a x` to (1, 2), (2, 4), (3, 6), supplying the residuals and row-major Jacobian:

```rust
use ricemath_optim_small::{Options, levenberg_marquardt, lm_work_len};

let residual = |p: &[f64], r: &mut [f64]| {
    for (ri, xi) in r.iter_mut().zip([1.0, 2.0, 3.0]) {
        *ri = (p[0] - 2.0) * xi;
    }
};
let jacobian = |_p: &[f64], j: &mut [f64]| j.copy_from_slice(&[1.0, 2.0, 3.0]);
let mut p = [0.5_f64];
let mut work = [0.0; lm_work_len(3, 1)];
levenberg_marquardt(
    residual, jacobian, &mut p, 3, &Options::default(), &mut work,
).unwrap();
assert!((p[0] - 2.0).abs() < 1e-8);
```

The crate is unit-neutral: `x`, `f` and the tolerances are in the units of the caller.

## Functions

The summaries and input ranges below condense `spec/*.yaml`. Errors are the `worst` values in
[the validation report](docs/validation-report.json): the largest route O error
`|result - oracle| / (u * scale)` over each function's fixture rows, for each type.
Here `u` is the type's epsilon or 1, as specified by the row; the acceptance bound is `k`.
These are measured errors on the fixtures, not absolute errors or a global accuracy guarantee.
A dash means no separate numerical measurement; Cholesky factorization is measured with the solve.

| Item | What it gives | Stated range (short form) | O error f64 | O error f32 |
|---|---|---|---:|---:|
| `golden` | Closed-interval minimum by golden-section search | Finite, distinct endpoints; valid options | 7.559e-1 | 7.330e-1 |
| `brent_min` | Closed-interval minimum by golden and parabolic steps | Finite, distinct endpoints; valid options | 1.979e0 | 1.919e0 |
| `bracket_min` | Downhill bracket with f(b) <= f(a), f(c) | Finite, distinct starts; valid max_evals | 5.172e-1 | 4.329e-1 |
| `nelder_mead` | Derivative-free minimum by a simplex | Finite, nonempty x; valid options; sufficient work | 3.133e-1 | 2.021e-1 |
| `nelder_mead_work_len` | Work length for the simplex method | (n + 1)n + (n + 1) + 3n elements | — | — |
| `powell` | Derivative-free minimum by direction sets | Finite, nonempty x; valid options; sufficient work | 5.271e-3 | 8.128e-2 |
| `powell_work_len` | Work length for the direction-set method | n² + 3n elements | — | — |
| `cholesky_factor` | Factorization A = L Lᵀ | n >= 1; n² storage; positive definite | — (solve below) | — (solve below) |
| `cholesky_solve` | Solve using a Cholesky factor | n >= 1; n² factor; n right-hand-side values | 2.500e-1 | 5.349e-1 |
| `gradient_fd` | Central-difference gradient | Finite, nonempty x; n output values | 1.550e0 | 1.410e0 |
| `jacobian_fd` | Forward-difference Jacobian | Finite, nonempty x; nonempty r0; mn output; m work | 1.760e0 | 8.704e-1 |
| `levenberg_marquardt` | Nonlinear least squares with a caller Jacobian | Finite, nonempty x; m >= n; valid options; sufficient work | 7.106e-1 | 5.310e-1 |
| `levenberg_marquardt_fd` | Nonlinear least squares with a forward-difference Jacobian | Finite, nonempty x; m >= n; valid options; sufficient work | 5.412e-1 | 4.867e-1 |
| `lm_work_len` | Work length for either least-squares method | mn + 2m + 2n² + 3n elements | — | — |
| `covariance` | Parameter covariance s²(JᵀJ)⁻¹, s² = 2 cost / (m - n) | n >= 1; m > n; finite cost >= 0; mn Jacobian; n² output; n²+n work; positive definite JᵀJ | 9.467e-1 | 1.115e0 |
| `Float` | Sealed floating-point operations through libm | f32 and f64 | — | — |
| `Error` | Input, non-finite, iteration-limit and factorization errors | Generic over the value type; non-exhaustive | — | — |
| `Options` | Tolerances and iteration/evaluation limits | Finite, nonnegative tolerances; positive limits | — | — |
| `Stop` | Successful termination reason | Tolerance, Gradient, SmallStep, NoProgress | — | — |
| `Scalar` | 1-D point, value, bracket, counts and stop reason | Same units as the caller | — | — |
| `Bracket` | Three points, function values and evaluation count | Middle point brackets a downhill minimum | — | — |
| `Minimum` | n-D value, counts and stop reason | Best point returned in the caller's x | — | — |
| `VERSION` | Crate version from Cargo.toml | 0.1.0 | — | — |

For n-D methods, use the corresponding work-length helper. A non-finite starting value is an
error; non-finite trial values in minimizers compare as positive infinity. Finite-difference
helpers reject non-finite evaluations. `IterationLimit` carries the best value; slice methods
leave the best point in `x`. See the specs and API docs for the complete input checks.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
