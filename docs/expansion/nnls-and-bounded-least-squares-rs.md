# NNLS and bounded least squares (Rust)

Task OPTIM-NNLS-AND-BOUNDED-LEAST-SQUARES-RS. Module `ricemath_optim_small::nnls` (`src/nnls.rs`), spec `spec/nnls.yaml`.
Later tasks for other languages read the signatures below.

## Signatures (`T` is `f32` or `f64`; row-major `a` with `m` rows and `n` columns; `1 <= n <= 64`)

```rust
pub const MAX_N: usize = 64;
pub struct NnlsOutcome<T> { pub residual_norm: T, pub iterations: u32, pub free_count: usize }
pub const fn nnls_work_len(m: usize, n: usize) -> usize; // m n + 2 m + 4 n
pub fn nnls<T: Float>(a: &[T], m: usize, n: usize, b: &[T], x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>;
pub fn nnls_weighted<T: Float>(a: &[T], m: usize, n: usize, b: &[T], sigma: &[T], x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>;
pub fn bounded_least_squares<T: Float>(a: &[T], m: usize, n: usize, b: &[T], lower: &[T], upper: &[T], x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>;
pub fn nnls_covariance<T: Float>(a: &[T], m: usize, n: usize, x: &[T], residual_norm: T, cov: &mut [T], work: &mut [T]) -> Result<(), Error<T>>; // work: 2 n n
pub fn nnls_with_sum_constraint<T: Float>(a: &[T], m: usize, n: usize, b: &[T], total: T, x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>; // work: nnls_work_len(m + 1, n)
```

The dual vector `w = A'(b - A x)` is returned in `work[..n]` (the task text said "the caller's buffer"; this is that buffer).
The crate has no `pub use` root exports for the new names (as for `calibration`); use the module path.

## Notes of the work

- Drafts: `docs/sverif/expansion.md` and `docs/sverif/proposed/` hold no draft for NNLS. No draft was moved.
- Methods: Lawson and Hanson (1974, chapter 23) and Stark and Parker (1995) were NOT read. The code follows the steps of the
  task text (`read: via`, the task as the way). The optimality conditions are derived in the task text. The Householder QR
  step is written from the definition of a reflection. No other library code was read.
- Bounded form: converged within `3 n + 10` passes on all 363 generated problems (3^n cases for n = 1 to 5), so it is kept.
  The limit is `3 n + 10` and not `3 n` because a start with unknowns released from an interior point needs a few extra passes for tiny `n`.
- Sum constraint: weight `1e6 ||A||_1`; the sum holds below 1e-6 relative in the test (kept).
- Rank deficiency: a free set with dependent columns gives `InvalidInput` for `a`; no least-norm solution is made. The 5 generated
  `rankdef` cases (duplicate columns) accept either that error or a result that meets the conditions.
- Covariance: for the fixed free set only; an unknown at zero has no symmetric uncertainty and near a bound the true distribution is
  cut off. Use a Monte Carlo run (repeat the fit on noisy data) for that case. The normal matrix is formed explicitly, so its
  condition number is squared.

## Measured accuracy

`tools/oracle/gen_nnls.py` (exact fractions, no shared code) writes `tests/data/nnls.tsv`: 80 NNLS cases (3x2 to 12x8), 5 rank-deficient
cases, 363 bounded cases. `tests/nnls.rs` checks x within 1e-10 relative (1e-9 for the bounded form), conditions within 1e-9 of
`||A||_1 ||b||_inf`, and 20 random 40 by 20 problems by the conditions only. All pass in about 0.1 s.

## Left out, with the reason

- `_u` and `_propagate` versions: the solution is piecewise linear in `b`; a first-order rule needs the free set and is given by
  `nnls_covariance` (data errors) so no separate function was added.
- `_f32` copies: the functions are generic in `T`; one `f32` test runs.
- `capi/` and the language folders: later tasks.

## Languages that have the functions now (task OPTIM-NNLS-AND-BOUNDED-LEAST-SQUARES-C-BINDINGS)

- C library (`capi/`): all five functions and `nnls_work_len`, for `double` and `float`.
- Python (ctypes), C#, Java, Perl, R: all of them. R has `double` only. Each language page lists its calls.
- Not yet: MATLAB and Octave, Fortran, COBOL, Excel XLL. These folders have no NNLS call yet; a later task adds them.
  The reason is the time limit of the run, not a limit of the language.

## Languages that have the functions now (task OPTIM-NNLS-AND-BOUNDED-LEAST-SQUARES-NATIVE-PORTS)

- Go (`go/nnls.go`): all five functions and `NnlsWorkLen`, generic in `float64` and `float32`. A native port of the Rust code.
- Ada (`ada/src/ricemath_optim_small-generic_nnls.ads`): all five functions and `Nnls_Work_Len`. A native port.
- JavaScript and WebAssembly (`wasm/`): all six, as function numbers 40 to 45 of the module and the members `nnls`, `nnlsWeighted`, `boundedLeastSquares`, `nnlsCovariance`, `nnlsWithSumConstraint` and `nnlsWorkLen`.
- Excel add-in (`excel/`): `NNLS`, `NNLS_WEIGHTED`, `BOUNDED_LEAST_SQUARES`, `NNLS_COVARIANCE`, `NNLS_WITH_SUM_CONSTRAINT` and `NNLS_WORK_LEN`. The matrix range gives `m` and `n`; the unknowns come back in a column.
- Still not: MATLAB and Octave, Fortran, COBOL, Excel XLL (see the note above).
