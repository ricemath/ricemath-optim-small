# Python package

## Status

The platform wheel `pyrmathoptimsmall` holds two layers: the compiled pyo3 module
`pyrmathoptimsmall._native_pyo3` (abi3, Python 3.11 and newer) and the ctypes layer
over the C library in `pyrmathoptimsmall/_lib/`. The wheel uses the compiled module:
`import pyrmathoptimsmall` takes each public function from
`pyrmathoptimsmall._native_pyo3`, and falls back to the ctypes function only when the
pyo3 module does not import (for example a checkout without a built module). Both
layers raise the same error classes. Both f64 and f32 calls are available. The
checkout tests use pytest.

## Install

```sh
pip install pyrmathoptimsmall
```

```python
import pyrmathoptimsmall
```

The package needs Python 3.11 or newer. The wheel uses abi3, so one wheel
works on all Python versions from 3.11. Wheels are built for Linux x86_64 and
aarch64 (manylinux), macOS x86_64 and arm64 (macOS 11.0 or newer) and Windows
AMD64. The wheel needs no runtime dependency.

### Build from source

maturin builds the wheel from `python/pyproject.toml` (`bindings = "pyo3"`,
`module-name = "pyrmathoptimsmall._native_pyo3"`, abi3). First copy the C
library of `capi/` to `python/pyrmathoptimsmall/_lib/`. Then run maturin in
`python/`. On Linux, from the checkout root:

```sh
cargo build --release --locked -p ricemath-optim-small-capi
mkdir -p python/pyrmathoptimsmall/_lib
cp target/release/libricemath_optim_small_capi.so python/pyrmathoptimsmall/_lib/
(cd python && maturin build --release --locked)
```

`tools/python/wheel_step.sh` (a gate step) does both steps. It also installs
the wheel in a fresh virtual environment and replays the fixtures through the
pyo3 module.

## Why ctypes

Standard-library ctypes calls the existing C ABI without adding a binding
framework or another numerical implementation. The C library calls the Rust
core. Python owns the callback references, temporary arrays and error details
for the duration of each call. See [the C API](c-api.md) for numerical contracts
and validation order.

## Call overhead: ctypes and pyo3

Each ctypes call converts every argument through ctypes objects, builds the
`RmOptimsmall*` structures and calls each Python callback through a ctypes
function pointer. The pyo3 module converts the arguments once in Rust and calls
the Python callback directly, so its fixed cost per call and per callback is
lower. The numerical work is the same Rust core in both layers, so the results
are equal bits; for long runs the callback (your Python function) dominates the
time in both layers. Public names that the pyo3 module does not export yet use
the ctypes function.

## Setup

From the checkout root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-optim-small-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader tries `RICEMATH_OPTIM_SMALL_LIB`, then `_lib/` next to the
installed package (wheel), then `target/release` relative to the checkout. It
selects `libricemath_optim_small_capi.so` on Linux,
`libricemath_optim_small_capi.dylib` on macOS, or
`ricemath_optim_small_capi.dll` on Windows. To use another build, set
`RICEMATH_OPTIM_SMALL_LIB` to its full shared-library path before importing:

```sh
PYTHONPATH=python RICEMATH_OPTIM_SMALL_LIB=/absolute/path/libricemath_optim_small_capi.so python3 python/examples/example.py
```

`PYTHONPATH` locates the Python package; `RICEMATH_OPTIM_SMALL_LIB` selects the
native library. Setting the latter does not replace the former. A missing
library raises `LibraryNotFoundError` at import time.

## API

All names below are exported by `pyrmathoptimsmall.__all__`. Functions without
`_f32` use f64. The suffix selects f32 native arrays, options and callbacks;
returned floating values are Python floats. The work-length helpers in both
precisions call the same unsuffixed C function.

| Python name | C function or corresponding type | Returns or writes |
|---|---|---|
| `options_default`, `options_default_f32` | `rm_optimsmall_options_default`, `rm_optimsmall_options_default_f32` | Options with precision-specific defaults |
| `golden`, `golden_f32` | `rm_optimsmall_golden`, `rm_optimsmall_golden_f32` | Scalar |
| `brent_min`, `brent_min_f32` | `rm_optimsmall_brent_min`, `rm_optimsmall_brent_min_f32` | Scalar |
| `bracket_min`, `bracket_min_f32` | `rm_optimsmall_bracket_min`, `rm_optimsmall_bracket_min_f32` | Bracket |
| `nelder_mead`, `nelder_mead_f32` | `rm_optimsmall_nelder_mead`, `rm_optimsmall_nelder_mead_f32` | Minimum; best x |
| `powell`, `powell_f32` | `rm_optimsmall_powell`, `rm_optimsmall_powell_f32` | Minimum; best x |
| `nelder_mead_bounded`, `nelder_mead_bounded_f32` | `rm_optimsmall_nelder_mead_bounded`, `rm_optimsmall_nelder_mead_bounded_f32` | Minimum; best x within lower and upper bounds |
| `powell_bounded`, `powell_bounded_f32` | `rm_optimsmall_powell_bounded`, `rm_optimsmall_powell_bounded_f32` | Minimum; best x within lower and upper bounds |
| `bfgs`, `bfgs_f32` | `rm_optimsmall_bfgs`, `rm_optimsmall_bfgs_f32` | Minimum; best x |
| `bfgs_fd`, `bfgs_fd_f32` | `rm_optimsmall_bfgs_fd`, `rm_optimsmall_bfgs_fd_f32` | Minimum; best x |
| `lbfgs`, `lbfgs_f32` | `rm_optimsmall_lbfgs`, `rm_optimsmall_lbfgs_f32` | Minimum; best x |
| `levenberg_marquardt`, `levenberg_marquardt_f32` | `rm_optimsmall_levenberg_marquardt`, `rm_optimsmall_levenberg_marquardt_f32` | Minimum; best x; caller Jacobian |
| `levenberg_marquardt_fd`, `levenberg_marquardt_fd_f32` | `rm_optimsmall_levenberg_marquardt_fd`, `rm_optimsmall_levenberg_marquardt_fd_f32` | Minimum; best x; forward-difference Jacobian |
| `levenberg_marquardt_weighted`, `levenberg_marquardt_weighted_f32` | `rm_optimsmall_levenberg_marquardt_weighted`, `rm_optimsmall_levenberg_marquardt_weighted_f32` | Minimum; best x; weighted residuals |
| `levenberg_marquardt_robust`, `levenberg_marquardt_robust_f32` | `rm_optimsmall_levenberg_marquardt_robust`, `rm_optimsmall_levenberg_marquardt_robust_f32` | Minimum; best x; selected robust loss |
| `gradient_fd`, `gradient_fd_f32` | `rm_optimsmall_gradient_fd`, `rm_optimsmall_gradient_fd_f32` | int evaluation count; writes g |
| `gradient_richardson`, `gradient_richardson_f32` | `rm_optimsmall_gradient_richardson`, `rm_optimsmall_gradient_richardson_f32` | int evaluation count; writes g |
| `jacobian_fd`, `jacobian_fd_f32` | `rm_optimsmall_jacobian_fd`, `rm_optimsmall_jacobian_fd_f32` | int evaluation count; writes jac |
| `hessian_fd`, `hessian_fd_f32` | `rm_optimsmall_hessian_fd`, `rm_optimsmall_hessian_fd_f32` | int evaluation count; writes hess |
| `derivative_richardson`, `derivative_richardson_f32` | `rm_optimsmall_derivative_richardson`, `rm_optimsmall_derivative_richardson_f32` | Derivative |
| `cholesky_factor`, `cholesky_factor_f32` | `rm_optimsmall_cholesky_factor`, `rm_optimsmall_cholesky_factor_f32` | None; overwrites lower triangle of a |
| `cholesky_solve`, `cholesky_solve_f32` | `rm_optimsmall_cholesky_solve`, `rm_optimsmall_cholesky_solve_f32` | None; replaces b with solution |
| `cholesky_inverse`, `cholesky_inverse_f32` | `rm_optimsmall_cholesky_inverse`, `rm_optimsmall_cholesky_inverse_f32` | None; writes out |
| `cholesky_logdet`, `cholesky_logdet_f32` | `rm_optimsmall_cholesky_logdet`, `rm_optimsmall_cholesky_logdet_f32` | float log determinant |
| `cholesky_rank1_update`, `cholesky_rank1_update_f32` | `rm_optimsmall_cholesky_rank1_update`, `rm_optimsmall_cholesky_rank1_update_f32` | None; updates l; v is scratch |
| `covariance`, `covariance_f32` | `rm_optimsmall_covariance`, `rm_optimsmall_covariance_f32` | None; writes cov scaled by 2 cost / (m - n) |
| `covariance_unscaled`, `covariance_unscaled_f32` | `rm_optimsmall_covariance_unscaled`, `rm_optimsmall_covariance_unscaled_f32` | None; writes unscaled cov |
| `standard_errors`, `standard_errors_f32` | `rm_optimsmall_standard_errors`, `rm_optimsmall_standard_errors_f32` | None; writes se from covariance diagonal |
| `correlation`, `correlation_f32` | `rm_optimsmall_correlation`, `rm_optimsmall_correlation_f32` | None; writes corr |
| `lm_work_len`, `lm_work_len_f32` | `rm_optimsmall_lm_work_len` | int workspace element count |
| `lm_robust_work_len`, `lm_robust_work_len_f32` | `rm_optimsmall_lm_robust_work_len` | int workspace element count |
| `nelder_mead_work_len`, `nelder_mead_work_len_f32` | `rm_optimsmall_nelder_mead_work_len` | int workspace element count |
| `powell_work_len`, `powell_work_len_f32` | `rm_optimsmall_powell_work_len` | int workspace element count |
| `odr_fit`, `odr_fit_f32` | `rm_optimsmall_odr_fit`, `rm_optimsmall_odr_fit_f32` | Fit result with beta, delta and covariance |
| `odr_fit_implicit`, `odr_fit_implicit_f32` | `rm_optimsmall_odr_fit_implicit`, `rm_optimsmall_odr_fit_implicit_f32` | Fit result for an implicit model |
| `odr_fit_fd`, `odr_fit_fd_f32` | `rm_optimsmall_odr_fit_fd`, `rm_optimsmall_odr_fit_fd_f32` | Fit result; slopes by differences |
| `odr_fit_cov`, `odr_fit_cov_f32` | `rm_optimsmall_odr_fit_cov`, `rm_optimsmall_odr_fit_cov_f32` | Fit result; full error matrices |
| `odr_fixed`, `odr_fixed_f32` | `rm_optimsmall_odr_fixed`, `rm_optimsmall_odr_fixed_f32` | Fit result with fixed parameters and bounds |
| `odr_work_len` | `rm_optimsmall_odr_work_len` | int workspace element count |
| `bfgs_work_len`, `bfgs_work_len_f32` | `rm_optimsmall_bfgs_work_len` | int workspace element count |
| `bfgs_fd_work_len`, `bfgs_fd_work_len_f32` | `rm_optimsmall_bfgs_fd_work_len` | int workspace element count |
| `lbfgs_work_len`, `lbfgs_work_len_f32` | `rm_optimsmall_lbfgs_work_len` | int workspace element count |
| `nnls`, `nnls_f32` | `rm_optimsmall_nnls`, `rm_optimsmall_nnls_f32` | x and residual norm; a is a list of rows or a NumPy 2-D array; as scipy.optimize.nnls |
| `nnls_weighted`, `nnls_weighted_f32` | `rm_optimsmall_nnls_weighted`, `rm_optimsmall_nnls_weighted_f32` | x and residual norm; rows divided by sigma |
| `bounded_least_squares`, `bounded_least_squares_f32` | `rm_optimsmall_bounded_least_squares`, `rm_optimsmall_bounded_least_squares_f32` | x and residual norm; lower and upper bounds |
| `nnls_covariance`, `nnls_covariance_f32` | `rm_optimsmall_nnls_covariance`, `rm_optimsmall_nnls_covariance_f32` | n by n covariance of the free unknowns |
| `nnls_with_sum_constraint`, `nnls_with_sum_constraint_f32` | `rm_optimsmall_nnls_with_sum_constraint`, `rm_optimsmall_nnls_with_sum_constraint_f32` | x and residual norm; sum held at total |
| `nnls_work_len` | `rm_optimsmall_nnls_work_len` | int workspace element count |
| `Curve` | curve codes of `rm_optimsmall_curve_*` | IntEnum: `LOGISTIC4` 0, `LOGISTIC5` 1, `MICHAELIS_MENTEN` 2 |
| `curve_value` | `rm_optimsmall_curve_value` | float response at concentration x |
| `curve_value_batch` | `rm_optimsmall_curve_value_batch` | buffer of doubles: the responses for a table of concentrations, each with the bits of `curve_value` |
| `curve_inverse_batch` | `rm_optimsmall_curve_inverse_batch` | buffer of doubles: the concentrations for a table of responses, each with the bits of `curve_inverse` |
| `curve_gradient` | `rm_optimsmall_curve_gradient` | float response; writes the slopes for the parameters into `grad` |
| `curve_start` | `rm_optimsmall_curve_start` | None; writes a start guess into `p` |
| `curve_fit` | `rm_optimsmall_curve_fit` | Minimum; the fit is written into `p` |
| `curve_covariance` | `rm_optimsmall_curve_covariance` | list of floats, the covariance of the fit row by row |
| `curve_value_u` | `rm_optimsmall_curve_value_u` | tuple: response and its standard uncertainty |
| `curve_inverse` | `rm_optimsmall_curve_inverse` | float concentration for a response |
| `curve_inverse_u` | `rm_optimsmall_curve_inverse_u` | tuple: concentration and its standard uncertainty |
| `curve_half_response` | `rm_optimsmall_curve_half_response` | float concentration at half response |
| `curve_half_response_u` | `rm_optimsmall_curve_half_response_u` | tuple: half response and its standard uncertainty |
| `curve_work_len` | `rm_optimsmall_curve_work_len` | int workspace element count for `curve_fit` and `curve_covariance` |
| `Options` | rm_optimsmall_options / _f32 | Immutable tolerances and limits |
| `Scalar` | rm_optimsmall_scalar / _f32 | Immutable scalar minimum |
| `Bracket` | rm_optimsmall_bracket / _f32 | Immutable downhill bracket |
| `Minimum` | rm_optimsmall_minimum / _f32 | Immutable vector minimum summary |
| `Derivative` | derivative_richardson outputs | Immutable value and evaluation count |
| `Stop` | RM_OPTIMSMALL_STOP_* | IntEnum stop reason |
| `__version__` | rm_optimsmall_version | str crate version |
| `LibraryNotFoundError` | No C call | OSError for a missing shared library |
| `OptimSmallError` | C status and error detail | Base exception for native errors |
| `InvalidInputError` | Kind 1 | Also ValueError |
| `NonFiniteValueError` | Kind 2 | Also ArithmeticError |
| `IterationLimitError` | Kind 3 | Also ArithmeticError |
| `NotPositiveDefiniteError` | Kind 4 | Also ArithmeticError |
| `NullPointerError` | Kind 5 | Also ValueError |
| `PanicError` | Kind 6 | Also RuntimeError |
| `UnknownError` | Other kinds | OptimSmallError |

### Calibration curves

The curve functions fit and read back assay curves: the four and five parameter logistic curves and
the Michaelis-Menten curve. Pass `Curve.LOGISTIC4`, `Curve.LOGISTIC5` or `Curve.MICHAELIS_MENTEN` as the
first argument and the parameters `p` as a list of floats. The plain call comes first:
`curve_value(curve, p, x)` returns the response at the concentration `x`, and
`curve_inverse(curve, p, y)` returns the concentration for a response `y`. Write `single=True` to use f32.
`curve_fit(curve, (x, y, weights), p, options)` writes the fit into `p`. `curve_covariance(curve, (x, weights), p, cost)` and `curve_inverse_u(curve, p, cov, (y, sigma_y))` take tuples too.
A wrong curve code, a wrong list length or a response outside the curve raises `InvalidInputError`
(or the error class of the status). A callback is not part of these functions, so no exception can cross
the C call. The `curve_*` functions use the ctypes layer only; the pyo3 module does not have them yet.
See [functions](pages/functions.md#curve_value) for what each function does and its inputs.

Run [python/examples/curves.py](../python/examples/curves.py); the gate compares its output with this block.

<!-- expected output of python/examples/curves.py -->
```text
curve_value: 1.135466
curve_inverse: 1.500000
curve_half_response: 2.459603
curve_value with curve 9: InvalidInputError
```

### Arguments, results and errors

Function signatures follow the C argument order while omitting pointers,
length arguments, context and error-detail arguments. Supply Python callables
and sequences for input arrays, and lists for mutable arrays and workspace.
Arrays are copied into native storage and mutable lists are copied back, also
on errors. Matrix storage is row-major. Work lengths count elements, not bytes.
Scalar minimizers accept omitted `options` or `None` for defaults. Vector
minimizers require the options argument; it may be `None`. Use
`options_default()` or `options_default_f32()` rather than `Options()`:
`Options` has seven required fields: `xtol_abs`, `xtol_rel`, `ftol_abs`,
`ftol_rel`, `gtol`, `max_iter`, `max_evals`. Tolerances must be finite and
nonnegative; limits must be positive.

Scalar callbacks take a float and return a float. Vector objective callbacks
take an immutable tuple and return a float. Residual and Jacobian callbacks
take an immutable parameter tuple and an output list; fill every output entry.
A Jacobian has `m * n` entries in residual-major order. Python callback
exceptions are caught at the boundary and re-raised after C returns.

Result record fields:

- `Scalar`: `x`, `value`, `lo`, `hi`, `iterations`, `evaluations`, `stop`.
- `Bracket`: `a`, `b`, `c`, `fa`, `fb`, `fc`, `evaluations`.
- `Minimum`: `value`, `iterations`, `evaluations`, `jacobians`, `stop`.
  The point is in the caller list `x`; cost is half the sum of squared residuals.
- `Derivative`: `value`, `evaluations`.
- `Stop`: `TOLERANCE` (0), `GRADIENT` (1), `SMALL_STEP` (2),
  `NO_PROGRESS` (3), `UNKNOWN` (4).

Native failures raise an `OptimSmallError` subclass. Every such exception has
`status` (full encoded C status), `kind` (low byte), `kind_name`, `name`
(the core field or C argument), `reason`, `position` (zero-based C argument
position or `None`), and optional numeric fields `expected`, `found`, `index`,
`expected_value`, `found_value`. Absent numeric fields are `None`, not zero.
`NonFiniteValueError.found` is the evaluation count;
`IterationLimitError.found` is the iteration count;
`NotPositiveDefiniteError.index` is the failed column.

On iteration limits the best vector point remains in `x`. Scalar best-result
records and counts are not attached to the Python exception. The example
retains sampled scalar points in its callback to print the same diagnostic as
C. Partial work, derivative and covariance arrays are not successful results.

For robust LM, loss codes are 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan;
`f_scale` must be positive and finite. Covariance needs `m > n` and work of
`n*n + n` elements. See [the C function table](c-api.md#functions-and-work-lengths)
for dimensions and work requirements.

## Threads

Independent calls can run on separate threads. The C library has no shared
mutable state. Each Python call creates its own error-detail struct, callback
state and native arrays. ctypes releases the interpreter lock during C calls
and reacquires it for Python callbacks. Keep mutable lists and callback state
separate between calls; sharing a list is not synchronized by this binding.
Callbacks run synchronously on the calling thread. Python callback execution
still uses the interpreter lock; parallel calls do not promise a speedup.

`python/tests/test_threads.py` replays every native reference row serially, then
four times through `ThreadPoolExecutor(max_workers=8)`. Every output bit must
match the same reference, and error class, status and name must match serial
execution. The measured replay must finish within 20 seconds.

## Equal bits

The bindings contain no numerical method of their own. Native f32 values are
promoted exactly to Python floats. `python/tests/test_replay.py` reads the Rust
fixture-results reference and compares encoded floating-point words, result
counts, statuses and argument names. The thread test reuses those helpers.
This checks binding parity with the Rust core, rather than a tolerance against
another Python implementation. Callbacks must use the same arithmetic order
and precision for equal bits. Python arithmetic uses f64 by default; for
nontrivial f32 callbacks, round intermediate operations to f32 as the replay
helpers do. Arbitrary Python math functions need not match the core libm bits.

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
above. It prints the same formats and lines as the C example. The pytest test
`python/tests/test_example.py` runs it in a subprocess and compares stdout with
this nonempty block and with the C guide. The gate runs that test.

<!-- expected output of python/examples/example.py -->
```text
brent_min: 2 1 5 6 0
nelder_mead: 1.00000000000832 1.00000000001815 2.99557203642417e-22 306
levenberg_marquardt_fd: 0.900000025528889 1.89999998903121 0.35
covariance: 0.244999992951577 -0.104999994802894 -0.104999994802894 0.0699999970080039
brent_min_f32: 2 1 5 6 0
golden: 3 3 iteration_limit 1.90983005625053 3 1
```
