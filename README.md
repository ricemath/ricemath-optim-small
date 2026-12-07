# ricemath-optim-small

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 19:03:36 UTC
Development branch: `dev-001`
Commits main..dev-001: 98
Commits to the 500 close: 402

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 98 | 3 | 1 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `OPTIM-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Rust optimization for engineers and scientists: golden-section and Brent scalar minimization,
Nelder-Mead and Powell derivative-free minimization, and Levenberg-Marquardt nonlinear least squares,
with caller-defined units for parameters, objective values, and residuals.

A pure Go port of every function is in `go/` (package `optimsmall`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## What you can compute

Start at the [how-to guide index](docs/guide/index.md), which maps common questions to pages.

- [Minimize a scalar function within bounds](docs/guide/minimize-scalar-function.md): golden-section search and Brent's method; downhill bracketing from two starts.
- [Minimize a function without derivatives](docs/guide/minimize-without-derivatives.md): Nelder-Mead simplex and Powell direction-set methods.
- [Fit nonlinear least squares](docs/guide/fit-nonlinear-least-squares.md): Levenberg-Marquardt with a caller or finite-difference Jacobian.
- [Compute fitted parameter covariance](docs/guide/compute-parameter-covariance.md): linearized covariance from the final Jacobian and cost.
- [Compute finite-difference derivatives](docs/guide/compute-finite-difference-derivatives.md): central-difference gradient and forward-difference Jacobian.
- [Solve a positive definite linear system](docs/guide/solve-positive-definite-system.md): Cholesky factorization and solve.

## Install and minimize a scalar function

Release 0.1.0 is implemented but unpublished, with `publish = false`.
Add a local checkout dependency to your application's `Cargo.toml`; adjust the path to your checkout:

```toml
[dependencies]
ricemath-optim-small = { path = "../ricemath-optim-small" }
```

Find a bounded scalar minimum with Brent's method. This example uses a dimensionless quadratic.
`Scalar` contains the point, value, final bracket, evaluation and iteration counts, and stop reason.

```rust
use ricemath_optim_small::{Error, Options, brent_min};

let options = Options::<f64>::default();
let objective = |x: f64| (x - 2.0) * (x - 2.0);
let minimum = brent_min(objective, 0.0, 5.0, &options)?;
assert!((minimum.x - 2.0).abs() <= options.x_tolerance(2.0));
assert!(minimum.value >= 0.0);
assert!(minimum.evaluations > 0);
// Propagate input and convergence errors to the caller.
Ok::<(), Error<f64>>(())
```

For slice-based minimizers, allocate the work slice yourself using the corresponding length helper.
The library allocates nothing and leaves the best parameters in your mutable `x` slice.
See the [release checklist](docs/release-checklist-0.1.md) and [changelog](CHANGELOG.md).

## Function index

Every free function re-exported by [the crate root](src/lib.rs) appears below.
Units are caller-defined: `U_i` denotes parameter `x_i` units, `V` objective units, and `R`
common residual units. Scale residuals to compatible units before summing their squares.
`n` (parameters), `m` (residuals), evaluation counts, and workspace lengths are dimensionless counts.
Outputs written to slices are described even when the function returns `Result<(), Error<T>>`.

| Function | Returns or writes (units) | Main inputs (units) | Method and input note |
|---|---|---|---|
| `golden` | `Scalar`: point and bracket (`U`), value (`V`), counts and stop | Closure `f: U → V`; endpoints `a`, `b` (`U`); options | Kiefer golden-section search; finite distinct endpoints; assumes a unimodal objective for a minimum over the interval. |
| `brent_min` | `Scalar`: point and bracket (`U`), value (`V`), counts and stop | Closure `f: U → V`; endpoints `a`, `b` (`U`); options | Brent golden and parabolic steps; finite distinct endpoints; assumes a unimodal objective for a minimum over the interval. |
| `bracket_min` | `Bracket`: three points (`U`), their values (`V`), evaluation count | Closure `f: U → V`; starts `a`, `b` (`U`); options | Downhill golden-ratio growth; starts are not bounds; returns `fb <= fa` and `fb <= fc`. |
| `nelder_mead` | `Minimum`: value (`V`), counts and stop; best `x_i` (`U_i`) | Objective (`V`); mutable start `x_i` (`U_i`); options; work | Nelder-Mead simplex; finite nonempty start; no box constraints in this root function. |
| `nelder_mead_work_len` | Workspace length (elements) | Parameter count `n` | `(n + 1)n + (n + 1) + 3n`; reserve this many float elements. |
| `powell` | `Minimum`: value (`V`), counts and stop; best `x_i` (`U_i`) | Objective (`V`); mutable start `x_i` (`U_i`); options; work | Powell direction sets with bracket and Brent line searches; finite nonempty start. |
| `powell_work_len` | Workspace length (elements) | Parameter count `n` | `n² + 3n`; reserve this many float elements. |
| `levenberg_marquardt` | `Minimum`: cost `sum(r²)/2` (`R²`), counts and stop; best `x_i` (`U_i`) | Residual closure (`R`); Jacobian closure (`R/U_i`); start (`U_i`); `m`; options; work | Levenberg-Marquardt with caller Jacobian; row-major `m × n` Jacobian; `m >= n`. |
| `levenberg_marquardt_fd` | `Minimum`: cost `sum(r²)/2` (`R²`), counts and stop; best `x_i` (`U_i`) | Residual closure (`R`); start (`U_i`); `m`; options; work | Same damping method with forward differences; Jacobian residual calls count as evaluations. |
| `lm_work_len` | Workspace length (elements) | Residual count `m`, parameter count `n` | `mn + 2m + 2n² + 3n`; shared by both least-squares methods. |
| `covariance` | Row-major covariance entry `cov_ij` (`U_i U_j`); success `()` | Final Jacobian (`R/U_i`); `m`, `n`; cost (`R²`); output; work | `s²(JᵀJ)⁻¹`, `s² = 2 cost / (m - n)`; `m > n`; work `n² + n`; requires positive definite `JᵀJ`. |
| `gradient_fd` | Writes `g_i` (`V/U_i`); returns evaluation count | Objective (`V`); mutable `x_i` (`U_i`); output `g` | Central differences; `2n` evaluations; restores `x` bits, including on errors. |
| `jacobian_fd` | Writes row-major `J_ki` (`R/U_i`); returns evaluation count | Residual closure (`R`); mutable `x_i` (`U_i`); baseline `r0` (`R`); output; work | Forward differences; `n` evaluations; restores `x`; `m = r0.len()`; work `m`. |
| `cholesky_factor` | Writes lower factor `L` (`sqrt(A units)` for uniform-unit `A`); success `()` | Row-major symmetric positive definite `A` (caller units); order `n` | Cholesky `A = LLᵀ`; reads and overwrites only the lower triangle; requires `n²` storage. |
| `cholesky_solve` | Replaces `b` with solution (`b units / A units` for uniform-unit `A`); success `()` | Lower factor `L` (`sqrt(A units)`); order `n`; right-hand side `b` | Solves `LLᵀx = b`; supply the factor from `cholesky_factor`; `n²` factor entries and `n` right-hand-side entries. |

## Errors and input rules

Fallible functions return `Result<_, Error<T>>`. `Error<T>` is non-exhaustive; handle additional
variants with a fallback when matching. Length helpers return `usize` and do not validate dimensions.

| Error | When it occurs |
|---|---|
| `InvalidInput { name, reason }` | Non-finite scalar endpoints, equal endpoints, empty or non-finite parameter slices, invalid dimensions, short output/work slices, invalid options, or covariance cost that is negative or non-finite. The named argument identifies the failure. |
| `NonFiniteValue { evaluations }` | A minimizer's starting objective or residual is NaN/infinite, or a finite-difference helper samples a non-finite value. |
| `IterationLimit { x, value, iterations, evaluations }` | An iteration/evaluation limit, bracket growth overflow, or failed Powell line search. Carries the best value; scalar methods also carry the best point. Slice methods leave the best point in `x` and set this error's scalar `x` to NaN. |
| `NotPositiveDefinite { column }` | A Cholesky pivot is not positive in the selected arithmetic, including factorization of `JᵀJ` for covariance. Earlier factor columns may already be overwritten. |

Minimizers compare non-finite trial values as positive infinity. Finite-difference helpers instead
reject non-finite samples. Supply a valid factor to `cholesky_solve`; it assumes valid pivots.
Inputs are checked before computation; see [specs](spec/) and each function's rustdoc for check order.
Options require finite nonnegative tolerances and positive limits. Absolute position and objective
tolerances use parameter and objective units; relative tolerances are dimensionless. For least squares,
`gtol` applies to the largest component of `Jᵀr`; scale parameters and residuals consistently.

Use `f32` or `f64` throughout the closures and slices; the sealed `Float` trait supports those types.
`Options::<f32>::default()` and `Options::<f64>::default()` choose tolerances from the type's epsilon.
Disable the default `std` feature with `default-features = false` in the dependency table for `no_std`.
Work slices remain caller-owned. Transcendental operations go through `libm`.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 1,014 fixture rows: 545 for `f64`, 469 for `f32`, including 120 expected-error rows.
Route O compares against mpmath at 70 digits; independent route S checks the oracle during fixture generation.
Route X supplies scipy/numpy float64 comparisons where available: 264 report rows have an `x` comparison; bracketing and covariance use property checks instead.
Route P checks invariants and evaluation counts: 616 report rows have count checks against the float mirror, alongside method-specific properties.
`worst` is the largest route O ratio `|result - oracle| / (u × scale)`, compared with each fixture's factor `k`; it is not a global error bound. See [PLAN.md](PLAN.md) and [specs](spec/) for bounds and route details.

## C library

The C library `capi/` gives every function to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The crate `wasm/` builds a WebAssembly module with a small JavaScript wrapper that calls every function in f64 and f32.
It is not published. How to build it and call it from Node: [docs/wasm.md](docs/wasm.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## Python

The package `python/pyrmoptimsmall` uses standard-library ctypes to call the C library in f64 and f32.
The PyPI package is `pyrmoptimsmall`: a platform wheel with the C library inside (`pip install pyrmoptimsmall`). Setup and a checked example: [docs/python.md](docs/python.md).
The dist `perl/` (`Math::RiceMath::OptimSmall`) uses FFI::Platypus to call the C library. It is not on CPAN. Setup and a checked example: [docs/perl.md](docs/perl.md).

- MATLAB and Octave functions through a MEX gateway; not published. Setup, package and a checked example: [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record all method citations below as `read: none`, `locator: missing`.
No paper or book text was read to write these methods; the module docs state the mathematics used.

- Kiefer, J. (1953), *Sequential minimax search for a maximum*, Proceedings of the American Mathematical Society 4: golden-section search.
- Brent, R. P. (1973), *Algorithms for Minimization without Derivatives*, Prentice-Hall: scalar minimization.
- Nelder, J. A. and Mead, R. (1965), *A simplex method for function minimization*, The Computer Journal 7.
- Lagarias, J. C., Reeds, J. A., Wright, M. H. and Wright, P. E. (1998), *Convergence properties of the Nelder-Mead simplex method in low dimensions*, SIAM Journal on Optimization 9.
- Powell, M. J. D. (1964), *An efficient method for finding the minimum of a function of several variables without calculating derivatives*, The Computer Journal 7.
- Levenberg, K. (1944), *A method for the solution of certain non-linear problems in least squares*, Quarterly of Applied Mathematics 2.
- Marquardt, D. W. (1963), *An algorithm for least-squares estimation of nonlinear parameters*, Journal of the Society for Industrial and Applied Mathematics 11.
- Madsen, K., Nielsen, H. B. and Tingleff, O. (2004), *Methods for Non-Linear Least Squares Problems*, Technical University of Denmark: gain-ratio damping.
- Golub, G. H. and Van Loan, C. F., *Matrix Computations*: Cholesky factorization.

Bracketing, finite-difference step rules, and linearized covariance cite textbook mathematics without
an identified source text (`read: none`, `locator: missing`). Oracle software: mpmath 1.4.1,
numpy 2.5.5, scipy 1.18.1 (BSD-3-Clause); called for reference values only, source not read.
The specs record numpy/scipy entries as `read: none`, with route-use notes as locators.
See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) for the complete record.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
