# pyrmathoptimsmall

`pyrmathoptimsmall` finds the minimum of small functions in Python.
It gives scalar minimization (bracket, golden section, Brent), Nelder-Mead, Powell and Levenberg-Marquardt.
It also gives finite-difference derivatives, Cholesky factors and covariance of a least-squares fit.
It is for scientists and engineers who fit models with a few parameters.
Each function calls the Rust core, so Python gets the same bits as the Rust result.

## Install

```sh
pip install pyrmathoptimsmall
```

The package needs Python 3.11 or newer.
Each wheel uses the abi3 interface, so one wheel works on all Python versions from 3.11.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64 (macOS 11.0 or newer)
- Windows AMD64

The wheel has no runtime dependency.

See the [install guide](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python-notes.md).

## Example

Find the minimum of `(x - 2)² + 1` between 0 and 5 with Brent's method:

```python
import pyrmathoptimsmall as optim

result = optim.brent_min(lambda x: (x - 2.0) ** 2 + 1.0, 0.0, 5.0)
print(f"x = {result.x:.6f}, f(x) = {result.value:.6f}")
print(result.stop.name)
```

Output:

```text
x = 2.000000, f(x) = 1.000000
TOLERANCE
```

## What you can calculate

Each function has an f64 form and an `_f32` form, for example `brent_min` and `brent_min_f32`.

- Scalar minimum: `bracket_min` finds a downhill bracket. `golden` and `brent_min` find the minimum in an interval.
- Vector minimum: `nelder_mead` and `powell` minimize without a gradient.
  `nelder_mead_bounded` and `powell_bounded` keep x between lower and upper bounds.
- Least squares: `levenberg_marquardt` uses your Jacobian. `levenberg_marquardt_fd` uses a forward-difference Jacobian.
  `levenberg_marquardt_weighted` uses weighted residuals. `levenberg_marquardt_robust` uses a robust loss.
- Derivatives: `gradient_fd`, `gradient_richardson`, `jacobian_fd`, `hessian_fd` and `derivative_richardson`.
- Cholesky: `cholesky_factor`, `cholesky_solve`, `cholesky_inverse`, `cholesky_logdet` and `cholesky_rank1_update`.
- Fit statistics: `covariance`, `covariance_unscaled`, `standard_errors` and `correlation`.
- Work lengths: `lm_work_len`, `lm_robust_work_len`, `nelder_mead_work_len` and `powell_work_len`.
- Options: `options_default` and `options_default_f32` give the tolerances and limits for each precision.

The results are the immutable records `Scalar`, `Bracket`, `Minimum` and `Derivative`.
`Stop` is an IntEnum that gives the stop reason: `TOLERANCE` (0), `GRADIENT` (1), `SMALL_STEP` (2), `NO_PROGRESS` (3) and `UNKNOWN` (4).
`__version__` gives the version of the Rust crate.

## Errors and number types

A native failure raises a subclass of `OptimSmallError`:

- `InvalidInputError` (also `ValueError`)
- `NonFiniteValueError` (also `ArithmeticError`)
- `IterationLimitError` (also `ArithmeticError`)
- `NotPositiveDefiniteError` (also `ArithmeticError`)
- `NullPointerError` (also `ValueError`)
- `PanicError` (also `RuntimeError`)
- `UnknownError` (for other kinds)

Each error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It can also have `expected`, `found`, `index`, `expected_value` and `found_value`.
An absent numeric field is `None`, not zero.
`LibraryNotFoundError` is an `OSError`.
The package raises it at import time when it cannot find the native library.

A function without a suffix calculates in f64.
A function with the `_f32` suffix calculates in f32.
Both forms return Python floats; an f32 value becomes a Python float exactly.
Give input arrays as sequences of floats, and mutable arrays and work as lists.
Matrices are row-major.

## Accuracy

The validation report records 1,014 fixture rows: 545 for f64 and 469 for f32, with 120 expected-error rows.
The fixtures compare the Rust core with mpmath at 70 digits.
The Python tests replay the fixture rows and compare the bits with the Rust core results.
See the [validation report](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/validation-report.json)
and the [Python guide](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate [`ricemath-optim-small`](https://crates.io/crates/ricemath-optim-small).
The source is at <https://github.com/ricemath/ricemath-optim-small>.

## Licence

`MIT OR Apache-2.0`
