# PLAN: ricemath-optim-small

Status 2026-12-01: all rows of release 0.1 are done; release 0.1.0 is ready for the owner to
publish. Nothing is published; `publish = false` remains in place. Plan source: the owner's
`ricemathplan` directory (domains/num-numerics-core.md row NUM-8).

## Scope of release 0.1

Small, dense optimization problems for `f32` and `f64` (a few to a few dozen variables):

- Bounded 1-D minimization: golden-section search (`golden`, seed) and Brent's method (`brent_min`).
- A downhill bracket search from two start points (`bracket_min`), for an unbounded 1-D problem and for
  the line searches of Powell's method.
- Minimization without derivatives: Nelder-Mead (`nelder_mead`) and Powell's direction-set method
  (`powell`).
- Nonlinear least squares: Levenberg-Marquardt with a caller Jacobian (`levenberg_marquardt`) or a
  forward-difference Jacobian (`levenberg_marquardt_fd`), and the covariance of the fitted parameters
  (`covariance`).
- Helpers that the methods need and that callers can use: the Cholesky factorization and solve
  (`cholesky_factor`, `cholesky_solve`), the central-difference gradient (`gradient_fd`) and the
  forward-difference Jacobian (`jacobian_fd`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation (the caller gives the work memory as
slices); no unsafe code; `publish = false` until the owner publishes; dependency `libm` only, no
dev-dependency; lint standard v1 from the first commit.

The crate is unit-neutral: `x`, `f` and the residuals are in the units of the caller, and the tolerances of
`Options` are in the same units.

### Why this crate, after the overlap check (plan row NUM-8: "check `argmin` overlap")

The check was made from what is known of `argmin` (no network in the seed session; its code was not read):
1. `argmin` is a framework (solver traits, executors, observers, math back ends) for `std` with heap
   allocation; this crate is `no_std`, allocates nothing and runs on a microcontroller target.
2. This crate gives bit-identical results for `f32` and `f64` on every platform (all math through `libm`).
3. Each method is pinned to a method text in its stub doc, with mpmath fixtures, an independent route S,
   scipy as route X, and evaluation-count checks (plan file 14 provenance and validation).
4. The small API (a closure and slices) suits bindings (C ABI, WebAssembly) of later releases.
Stop point: if the owner finds that `argmin` (or `scirs2-optimize`) covers `no_std` and `f32` with
fixtures, this crate stays at the scope above and adds no general framework.

### Adjustments to the plan row NUM-8 (2026-12-01; the owner can change each one)

1. No LP/QP in 0.1 (WAVE6 brief). The plan row names Clarabel for it; a dependency on Clarabel breaks the
   `libm`-only rule and `no_std`. Later, after an owner decision.
2. No BOBYQA in 0.1: the paper was not read, and the method (quadratic models, trust region, bounds) is
   larger than a size-m row. Later, from the paper.
3. Added: `bracket_min`, `cholesky_*`, `gradient_fd`, `jacobian_fd` and `covariance` (small items that the
   methods need or that a curve fit needs; they give the rows disjoint files).
4. The start simplex of Nelder-Mead is `x + 0.05 max(|x_i|, 1) e_i`. The usual rule "5 percent of `x_i`, or
   0.00025 at 0" made a tiny simplex at `x = 0` and stopped far from the minimum in the fixture tests
   (f32 sphere: error 0.07); the rule here keeps a start size of at least 0.05.
5. The Levenberg-Marquardt damping is the gain-ratio rule (`mu = mu max(1/3, 1 - (2 rho - 1)^3)`, `nu`
   doubling on a rejected step) with `A + mu I`, not the scaled MINPACK trust region (MINPACK code was not
   read).
6. `IterationLimit` is an error that carries the best value (1-D: also the best point; a method on a slice
   leaves the best point in the slice). A caller that wants the point after the limit reads it there.
7. A function value that is NaN or infinite counts as `+infinity` at a trial point; only a non-finite value
   at the start point is an error (`NonFiniteValue`).
8. Bounds for the n-D methods (box constraints) are not in 0.1.

## Design points

| Point | Rule |
|---|---|
| D1 | `Float` (`src/float.rs`): a sealed trait for `f32` and `f64` with the constants and the `libm` functions the crate needs (`sqrt`, `cbrt`, `exp`, `cos`); `from_f64` rounds to the type; `from_len` gives a length as a value. |
| D2 | No allocation: each method on a slice takes `work: &mut [T]` of the length its `*_work_len` function gives. The best point is written to the caller's `x`. |
| D3 | `Error<T>` (`src/error.rs`, `#[non_exhaustive]`): `InvalidInput { name, reason }`, `NonFiniteValue { evaluations }`, `IterationLimit { x, value, iterations, evaluations }`, `NotPositiveDefinite { column }`. Inputs are checked first, in the order of the arguments; the options after the point arguments (each stub doc gives the order). |
| D4 | Non-finite values: `crate::outcome::value` maps NaN and the infinities to `+infinity` for every comparison; a non-finite value at the start point gives `NonFiniteValue`. |
| D5 | `Options<T>` (`src/options.rs`): `xtol_abs`, `xtol_rel` (default `sqrt(EPSILON)`), `ftol_abs`, `ftol_rel` (default `EPSILON`), `gtol` (0), `max_iter` (10000), `max_evals` (100000, checked at the start of each iteration); `x_tolerance(s) = xtol_abs + xtol_rel |s|`, `f_tolerance(f) = ftol_abs + ftol_rel |f|`; `validate()`. |
| D6 | Results (`src/outcome.rs`): `Stop` (`Tolerance`, `Gradient`, `SmallStep`, `NoProgress`); `Scalar<T>` (1-D: `x`, `value`, `bracket`, counts, `stop`); `Bracket<T>` (`a`, `b`, `c`, `fa`, `fb`, `fc`, `evaluations`); `Minimum<T>` (`value`, `iterations`, `evaluations`, `jacobians`, `stop`). |
| D7 | `golden`: golden-section search on `[a, b]`; stop at `hi - lo <= 2 x_tolerance(xb)`; `NoProgress` when no new inner point exists (the module doc gives every step). |
| D8 | `brent_min`: Brent's golden and parabolic steps with the minimum step `t1 = x_tolerance(x)`; stop at `|x - mid| <= 2 t1 - (hi - lo) / 2`. |
| D9 | `bracket_min`: downhill from `a` to `b`, growth factor `phi = 1.618...`, no parabolic step; result `fb <= fa`, `fb <= fc`. |
| D10 | `nelder_mead`: coefficients 1, 2, 1/2, 1/2; tie rules (first best, last worst, first second-worst); stop when the simplex size and the value spread meet both tolerances. Work `(n + 1) n + (n + 1) + 3 n`. |
| D11 | `powell`: line searches by `bracket_min` from `(0, 1)` and `brent_min` (limits 100 iterations, 200 evaluations); direction replacement by the extrapolation test; stop when `2 (fs - fx) <= ftol_rel (|fs| + |fx|) + ftol_abs`. Work `n n + 3 n`. |
| D12 | `cholesky_factor` / `cholesky_solve`: row-major lower triangle, `NotPositiveDefinite` at the first pivot that is not greater than 0. `gradient_fd`: central differences, `h = cbrt(EPSILON) |x_j|`; `jacobian_fd`: forward differences, `h = sqrt(EPSILON) |x_j|` made exact (`(x_j + h) - x_j`); both put `x` back. |
| D13 | `levenberg_marquardt`: cost `F = sum r_k^2 / 2`; `(J^T J + mu I) dx = -J^T r` by Cholesky; `mu0 = 1e-3 max a_ii`; gain ratio rule of adjustment 5; stops `Gradient` (`max |g_i| <= gtol`) and `SmallStep` (`max |dx_i| <= x_tolerance(max |x_i|)`). Work `m n + 2 m + 2 n n + 3 n`. |
| D14 | `covariance`: `s^2 (J^T J)^-1`, `s^2 = 2 cost / (m - n)`, by Cholesky and `n` solves. Work `n n + n`. |
| D15 | Accuracy. Each fixture row holds its bound `|y - o| <= k * u * scale` (rules in the fixture header). Minimizer rows: unit 1 (abs), scale from the tolerances, the Hessian at the minimizer and the rounding of `f` (`xtol (1 + |o|) + 4 eps |o| + sqrt(2 ftol (1 + |f*|) / lmin) + sqrt(8 eps |f*| / lmin)`); finite-difference rows: `eps^(2/3)` and `sqrt(eps)` scales; Cholesky, covariance, bracket and problem rows: unit eps with the rounding scale. `k` is the smallest power of two at least 4 times the error of the float mirror (`tools/oracle/mirror.py`) of the stated method, at least 2 (abs) or 16 (eps). The evaluations of a method may be at most `max(2 e, e + 30)` of the mirror. |

One public module per row, declared in the seed. A stub holds only its doc (row, signatures, input order,
the method step by step, fixture rows). Only the seed items are re-exported at the crate root now; the report
row adds the other re-exports, so no function row edits `src/lib.rs`.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites the paper of its
method with `read: none` and no locator. No code of `argmin`, `scipy.optimize`, MINPACK or netlib was read
or copied (`PROVENANCE.md`). The methods are written from their mathematics; each stub doc states the
method step by step, and the float mirror in `tools/oracle/mirror.py` follows the same text.

| Route | What | Where |
|---|---|---|
| O | mpmath at 70 digits, with the constants of each test problem rounded to the type: the minimizer in closed form where it exists (parabola, cosine, exp_lin, recip, offset, far, edge, every n-D problem, rosen_ls), else the root of `J^T r` by `mpmath.findroot`; the exact gradient and Jacobian; `mpmath.lu_solve`; `s^2 (J^T J)^-1` by `mpmath.inverse`; `bracket_min` as the method in exact arithmetic | `tools/oracle/formulas.py`, the `o` column |
| S | Independent mpmath calculations: `mpmath.findroot` of the derivative or the gradient (numerical differentiation); Gauss-Newton iterations; the inverse matrix; `R^-1 R^-T` from `mpmath.qr`; the bracket property. The generator stops when O and S differ by more than 1e-40 (largest difference 6.7e-67) | the generator only |
| X | scipy `minimize_scalar` (bounded), `minimize` (Nelder-Mead, Powell), `least_squares` (lm), `approx_fprime`, `numpy.linalg.solve`, float64: a coarse check | the `x` column |
| P | Evaluation counts against the mirror; the bracket and the result inside it; `x` unchanged after a finite difference; input error rows for every argument; the test problems of `tests/common/problems.rs` against the oracle (function rows `problem`) | `tests/common/`, the test files |

Test problems (`tests/common/problems.rs` mirrors `formulas.py`; the seed test `tests/problems.rs` checks
each against the oracle): 1-D parabola, cosine, `exp(x) - 2x`, `x + 1/x`, `1000 + (x - 0.3)^2`,
`(x - 1000.25)^2`, `x` on `[1, 3]`; n-D sphere (3), Rosenbrock, Beale, Booth, an ellipse with condition
1000 (4), a far quadratic, an offset quadratic; least squares Rosenbrock, an exponential fit (8 points), a
quadratic fit (6 points), a circle fit (6 points). Hard cases: a minimum at the end of the interval, a large
constant offset (the resolution of `f` limits `x`: the bound has the `sqrt(8 eps |f*| / lmin)` term), a
minimum far from the origin (relative tolerance), a tolerance below the resolution (golden and brent with
`xtol = 1e-12`), an ill-conditioned ellipse, the Rosenbrock valley, a nonzero-residual fit, a Hilbert matrix
of order 4, a matrix with condition 1e12, a NaN function, an exponential that overflows at the start.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
items are set from a float mirror of the method stated in the stub doc, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (problem, variant, options, index), the largest measured
error in units of the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `golden`, oracle, fixtures, stubs, specs, gate | - |
| BRENT-MINIMIZE | `brent`: `brent_min` | - |
| BRACKET-MINIMUM | `bracket`: `bracket_min` | - |
| NELDER-MEAD | `nelder_mead`: `nelder_mead`, `nelder_mead_work_len` | - |
| CHOLESKY-SOLVE | `linalg`: `cholesky_factor`, `cholesky_solve` | - |
| FINITE-DIFFERENCES | `diff`: `gradient_fd`, `jacobian_fd` | - |
| POWELL | `powell`: `powell`, `powell_work_len` | BRENT-MINIMIZE, BRACKET-MINIMUM |
| LEVENBERG-MARQUARDT | `lm`: `levenberg_marquardt`, `levenberg_marquardt_fd`, `lm_work_len` | CHOLESKY-SOLVE, FINITE-DIFFERENCES |
| PARAMETER-COVARIANCE | `covariance`: `covariance` | CHOLESKY-SOLVE |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 15 functions in f64 and f32 with C callbacks, error details, generated header, C smoke test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| OPTIM-WASM-1 to -4 | WebAssembly `wasm/`: module with numbered calls, JavaScript wrapper, types check and fixture replay in the gate, docs/wasm.md with a gate-checked Node example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the five
rows without a dependency run in parallel without conflicts.

| OPTIM-PYTHON-1 to -4 | Python `python/ricemath_optim_small`: ctypes bindings, fixture and thread parity tests, docs/python.md with a checked example; not published, no wheel | C-LIBRARY-1 to -7 |

## Later (not 0.1)

LP and QP (owner decision on Clarabel), BOBYQA and other trust-region methods from the paper, bounds and
constraints for the n-D methods, quasi-Newton methods (BFGS, L-BFGS) with a caller gradient, a scaled
(MINPACK-style) trust region for least squares, robust loss functions, weighted least squares, the Python
package, calculator pages, other languages, the platform matrix.

## Not measured or not done in the seed

- The fixtures of the stub items were checked with the float mirror (`tools/oracle/mirror.py`), which is an
  implementation of each stub doc in numpy; no Rust implementation of the stubs was written in the seed.
  The error rows were checked against the documented input order and, for `IterationLimit`, with the mirror.
- The mirror uses the C library of the host for `exp`, `cos`, `sqrt` and `cbrt`; the crate uses `libm`; the
  factor 4 of `k` covers the difference. The n-D problems use only `+ - *`, so a correct Rust method gives
  the same path as the mirror.
- Route X for `bracket_min` and `covariance` is a property check (no independent library value).
- No comparison with `argmin` (not on this machine; no network).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
