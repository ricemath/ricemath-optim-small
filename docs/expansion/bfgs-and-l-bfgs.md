# BFGS and L-BFGS (Rust)

Module `ricemath_optim_small::bfgs`; spec `spec/bfgs.yaml`; tests `tests/bfgs.rs`; reference data
`tests/data/bfgs.tsv` from `tools/oracle/gen_bfgs.py` (mpmath, 70 digits). The next tasks for the other
languages read the signatures below.

## Signatures

```rust
pub fn bfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(f: F, x: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
pub fn bfgs_fd<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
pub fn lbfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(f: F, x: &mut [T], history: usize, options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
pub const fn bfgs_work_len(n: usize) -> usize      // n n + 7 n
pub const fn bfgs_fd_work_len(n: usize) -> usize   // n n + 8 n
pub const fn lbfgs_work_len(n: usize, history: usize) -> usize // 2 m n + 2 m + 6 n
```

`f(x, g)` writes the gradient into `g` and returns the value. The result is `Minimum<T>`: `jacobians` is the
count of gradient calls (the same as the calls of `f` for `bfgs` and `lbfgs`; for `bfgs_fd` `evaluations` =
`jacobians` * (2 n + 1)). Stop reasons: `Gradient` (`max |g_i| <= gtol`), `Tolerance` (both the value change and
the step below the tolerances); errors as for `powell`. The default `gtol` is 0: set it. `bfgs` leaves `H`, an
estimate of the inverse Hessian, in the first `n n` values of `work` (row by row); it is only an estimate.

## Measured accuracy (f64, `tests/bfgs.rs`)

- Convex quadratic, n = 1 to 20, `gtol` 1e-11: each component within 1e-9 of the mpmath solution (bfgs and
  lbfgs with history 40; both agree within 1e-9).
- Rosenbrock n = 2 and n = 100 from (-1.2, 1, -1.2, 1, ...), `gtol` 1e-8: within 1e-5 of all ones (bfgs; lbfgs with history 10).
- `bfgs_fd`, n = 5 quadratic, `gtol` 1e-6: within 1e-6.
- f32, n = 4 quadratic, `gtol` 1e-4: within 1e-4.
- A function without a lower limit (`f = x`, `f = -x^2 - x`) ends with `Error::IterationLimit` (the line search
  does not find a point that fits the Wolfe conditions in 30 calls).

## Choices and what was left out

- The value test of the line search has a slack of 4 `EPSILON |f(x)|`, so that a run near the minimum is not
  stopped by rounding of the value.
- The restart with `-g` happens when `p` is not a descent direction, and once more after a failed line search
  with a used history.
- No `_u` or `_propagate` version: the crate has none for `powell`, `nelder_mead` or the other minimizers, and
  a first-order rule for the minimizer needs the Hessian, which these methods do not give exactly.
- No `_f32` named versions: the functions are generic over `f32` and `f64` as the other functions of the crate.
- Languages that have the functions now: the C library (`double` and `f32`), C#, Java, Python (ctypes and pyo3),
  Perl, MATLAB and Octave, R, Fortran and COBOL (`double` only). The Excel XLL does not offer them: a cell cannot
  hold a rule (named on `docs/excel-xll.md`). Go, Ada and WebAssembly (JavaScript) have them too. Not done: calculator pages, Office.js.
- Not read: the code of any other library. The equations come from the task text (Wikipedia, "Limited-memory
  BFGS", read 2026-12-24, citation `read: via` in the spec).
