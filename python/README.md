# pyrmathoptimsmall

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it. They use it when they must tune a design or fit a model to measurements.
Example: you measure how fast a cup of tea cools, at ten times. You want the cooling rate that matches your ten readings best. You give the library a rule that shows how far a guess is from the readings. The library returns the best rate and tells you how sure it is.
The library is small. It does not use extra memory by itself, so it also runs on small devices.

This package is for people who write Python. You need no knowledge of Rust. The calculations run in the Rust library [`ricemath-optim-small`](https://crates.io/crates/ricemath-optim-small), so Python gets the same results as Rust.

## Install

```sh
pip install pyrmathoptimsmall
```

- Python 3.11 or newer. One wheel (a ready package file) works on all these Python versions.
- Linux x86_64 and aarch64, macOS x86_64 and arm64 (macOS 11.0 or newer), and Windows AMD64.
- The package needs no other package.

Which packages exist for which platform:

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (the platforms above) | wheel | on PyPI |
| Any other platform with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | build it from the source |
| Free-threaded Python 3.14t on Linux, macOS and Windows | wheel for free-threaded Python | built on a release tag |

Import it in your program:

```python
import pyrmathoptimsmall as optim
```

More help: the [install guide](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python-notes.md).

## Quick start

Find the lowest point of `(x - 2)² + 1` between 0 and 5 with Brent's method:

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

A wrong call raises an error. Here both limits are the same number:

```python
import pyrmathoptimsmall as optim

try:
    optim.brent_min(lambda x: x * x, 1.0, 1.0)
except optim.InvalidInputError as error:
    print("error:", error.name, "-", error.reason)
```

Output:

```text
error: b - must differ from a
```

## Functions

Each function has an `f64` form (64-bit numbers) and an `_f32` form (32-bit numbers), for example `brent_min` and `brent_min_f32`. The section of a function names its `_f32` form.

Click a name to read its section.

Fit with errors in x and in y: see the section "Fit with errors in x and in y" below.

- **Settings:** [`options_default`](#options_default)
- **One input: find the lowest point of a curve:** [`bracket_min`](#bracket_min), [`golden`](#golden), [`brent_min`](#brent_min)
- **Several inputs, without slopes:** [`nelder_mead`](#nelder_mead), [`nelder_mead_bounded`](#nelder_mead_bounded), [`nelder_mead_work_len`](#nelder_mead_work_len), [`powell`](#powell), [`powell_bounded`](#powell_bounded), [`powell_work_len`](#powell_work_len), [`bfgs`](#bfgs), [`bfgs_work_len`](#bfgs_work_len), [`bfgs_fd`](#bfgs_fd), [`bfgs_fd_work_len`](#bfgs_fd_work_len), [`lbfgs`](#lbfgs), [`lbfgs_work_len`](#lbfgs_work_len)
- **Fit a model to measurements:** [`levenberg_marquardt`](#levenberg_marquardt), [`levenberg_marquardt_fd`](#levenberg_marquardt_fd), [`levenberg_marquardt_weighted`](#levenberg_marquardt_weighted), [`levenberg_marquardt_robust`](#levenberg_marquardt_robust), [`lm_work_len`](#lm_work_len), [`lm_robust_work_len`](#lm_robust_work_len)
- **Uncertainty of a fit:** [`covariance`](#covariance), [`covariance_unscaled`](#covariance_unscaled), [`standard_errors`](#standard_errors), [`correlation`](#correlation)
- **Slopes:** [`gradient_fd`](#gradient_fd), [`gradient_richardson`](#gradient_richardson), [`derivative_richardson`](#derivative_richardson), [`hessian_fd`](#hessian_fd), [`jacobian_fd`](#jacobian_fd)
- **Matrices with Cholesky factors:** [`cholesky_factor`](#cholesky_factor), [`cholesky_solve`](#cholesky_solve), [`cholesky_inverse`](#cholesky_inverse), [`cholesky_logdet`](#cholesky_logdet), [`cholesky_rank1_update`](#cholesky_rank1_update)
- **Calibration curves:** [`curve_work_len`](#curve_work_len), [`curve_value`](#curve_value), [`curve_value_batch`](#curve_value_batch), [`curve_gradient`](#curve_gradient), [`curve_start`](#curve_start), [`curve_fit`](#curve_fit), [`curve_covariance`](#curve_covariance), [`curve_value_u`](#curve_value_u), [`curve_inverse`](#curve_inverse), [`curve_inverse_batch`](#curve_inverse_batch), [`curve_inverse_u`](#curve_inverse_u), [`curve_half_response`](#curve_half_response), [`curve_half_response_u`](#curve_half_response_u)
- **Least squares with limits:** [`nnls`](#nnls), [`nnls_weighted`](#nnls_weighted), [`bounded_least_squares`](#bounded_least_squares), [`nnls_covariance`](#nnls_covariance), [`nnls_with_sum_constraint`](#nnls_with_sum_constraint), [`nnls_work_len`](#nnls_work_len)

## Settings

### `options_default`

- **In plain words:** Gives the usual search settings for 64-bit numbers. Use it when you have no reason to change the settings.
- **Call:** `def options_default() -> Options`
  The `_f32` form is `options_default_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  None.

- **Result:** `Options`. A frozen record with `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol` (floats: tolerances) and `max_iter`, `max_evals` (ints: limits). A tolerance says how small a change must be before the search stops.
- **Errors:**

  - None. This function does not fail.

- **Example:**

```python
import pyrmathoptimsmall as optim

o = optim.options_default()
print(o.max_iter, o.max_evals)
print(f"{o.xtol_abs:.3e}")
```

Output:

```text
10000 100000
1.490e-08
```

- **Method:** It returns fixed values: the square root of the machine precision for `xtol_abs` and `xtol_rel`, the machine precision for `ftol_abs` and `ftol_rel`, 0 for `gtol`, 10000 iterations and 100000 evaluations.

## One input: find the lowest point of a curve

### `bracket_min`

- **In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.
- **Call:** `def bracket_min(f: Callable[[float], float], a: float, b: float, options: Options | None=None) -> Bracket`
  The `_f32` form is `bracket_min_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of one float | input to output | Your function. It takes one float and returns one float. | It must return finite numbers. |
  | `a` | float | input units | One limit of the interval. | Finite. `a` and `b` must differ. |
  | `b` | float | input units | The other limit of the interval. | Finite. `a` and `b` must differ. |
  | `options` | Options or None | none | The search settings. `None` uses `options_default()`. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |

- **Result:** `Bracket`. Three points `a`, `b`, `c` (floats, in the units of your input) with their values `fa`, `fb`, `fc` (floats, in the units of your function) and `evaluations` (int, the number of calls of `f`). The middle value `fb` is not above `fa` or `fc`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. To correct it: give two finite, different start points and valid options.
  - `NonFiniteValueError` (also `ArithmeticError`): `f(a)` is not a finite number. To correct it: check your function at the start points.
  - `IterationLimitError` (also `ArithmeticError`): The search used all `max_evals` calls, for example when the curve only goes down. To correct it: raise `max_evals`, or start from other points.

- **Example:**

```python
import pyrmathoptimsmall as optim

r = optim.bracket_min(lambda x: (x - 2.0) ** 2, 0.0, 1.0)
print(f"a = {r.a:.3f}, b = {r.b:.3f}, c = {r.c:.3f}")
print(r.fb <= r.fa and r.fb <= r.fc)
```

Output:

```text
a = 1.000, b = 2.618, c = 5.236
True
```

- **Method:** It walks downhill with steps that grow by the golden ratio, until the curve goes up again.

### `golden`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.
- **Call:** `def golden(f: Callable[[float], float], a: float, b: float, options: Options | None=None) -> Scalar`
  The `_f32` form is `golden_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of one float | input to output | Your function. It takes one float and returns one float. | It must return finite numbers. |
  | `a` | float | input units | One limit of the interval. | Finite. `a` and `b` must differ. |
  | `b` | float | input units | The other limit of the interval. | Finite. `a` and `b` must differ. |
  | `options` | Options or None | none | The search settings. `None` uses `options_default()`. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |

- **Result:** `Scalar`. `x` (float, input units): the best input. `value` (float, function units): the function value at `x`. `lo`, `hi` (floats, input units): the last interval. `iterations` and `evaluations` (ints): the work done. `stop` (`Stop`): why the search stopped. `Stop` is an `IntEnum` with `TOLERANCE` (0), `GRADIENT` (1), `SMALL_STEP` (2), `NO_PROGRESS` (3) and `UNKNOWN` (4).
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. To correct it: give two finite, different limits and valid options.
  - `NonFiniteValueError` (also `ArithmeticError`): Both first values are not finite numbers. To correct it: check your function inside the interval.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. To correct it: raise the limits.

- **Example:**

```python
import pyrmathoptimsmall as optim

r = optim.golden(lambda x: (x - 2.0) ** 2 + 1.0, 0.0, 5.0)
print(f"x = {r.x:.4f}, value = {r.value:.4f}")
print(r.stop.name)
```

Output:

```text
x = 2.0000, value = 1.0000
TOLERANCE
```

- **Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.

### `brent_min`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.
- **Call:** `def brent_min(f: Callable[[float], float], a: float, b: float, options: Options | None=None) -> Scalar`
  The `_f32` form is `brent_min_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of one float | input to output | Your function. It takes one float and returns one float. | It must return finite numbers. |
  | `a` | float | input units | One limit of the interval. | Finite. `a` and `b` must differ. |
  | `b` | float | input units | The other limit of the interval. | Finite. `a` and `b` must differ. |
  | `options` | Options or None | none | The search settings. `None` uses `options_default()`. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |

- **Result:** `Scalar`. `x` (float, input units): the best input. `value` (float, function units): the function value at `x`. `lo`, `hi` (floats, input units): the last interval. `iterations` and `evaluations` (ints): the work done. `stop` (`Stop`): why the search stopped. `Stop` is an `IntEnum` with `TOLERANCE` (0), `GRADIENT` (1), `SMALL_STEP` (2), `NO_PROGRESS` (3) and `UNKNOWN` (4).
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. To correct it: give two finite, different limits and valid options.
  - `NonFiniteValueError` (also `ArithmeticError`): The first value is not a finite number. To correct it: check your function inside the interval.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. To correct it: raise the limits.

- **Example:**

```python
import pyrmathoptimsmall as optim

r = optim.brent_min(lambda x: (x - 2.0) ** 2 + 1.0, 0.0, 5.0)
print(f"x = {r.x:.4f}, value = {r.value:.4f}")
print(r.stop.name)
```

Output:

```text
x = 2.0000, value = 1.0000
TOLERANCE
```

- **Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.

## Several inputs, without slopes

### `nelder_mead`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.
- **Call:** `def nelder_mead(f: Callable[[tuple[float, ...]], float], x: list[float], options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `nelder_mead_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of a tuple of floats | inputs to output | Your function. It takes the point as a tuple of floats and returns one float. | It must return finite numbers. |
  | `x` | list of float | input units | The start point. The best point replaces it. | Not empty. Each number is finite. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `nelder_mead_work_len(n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. To correct it: give a good start point, valid options, or a longer `work` list.
  - `NonFiniteValueError` (also `ArithmeticError`): The value at the start is not finite. To correct it: check your function at the start point.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. The best point is still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(p):
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2


x = [0.0, 0.0]
work = [0.0] * optim.nelder_mead_work_len(2)
r = optim.nelder_mead(f, x, optim.options_default(), work)
print(f"x = {x[0]:.3f}, {x[1]:.3f}")
print(f"value = {r.value:.6f}")
```

Output:

```text
x = 1.000, -2.000
value = 0.000000
```

- **Method:** It moves a small shape of n+1 points (a simplex) downhill by reflection, expansion, contraction and shrink.

### `nelder_mead_bounded`

- **In plain words:** Finds the inputs that give the lowest value, like `nelder_mead`, but keeps each input between a lower and an upper bound. Use it when an input has a limit that you cannot cross.
- **Call:** `def nelder_mead_bounded(f: Callable[[tuple[float, ...]], float], x: list[float], lower: Sequence[float], upper: Sequence[float], options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `nelder_mead_bounded_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of a tuple of floats | inputs to output | Your function. It takes the point as a tuple of floats and returns one float. | It must return finite numbers. |
  | `x` | list of float | input units | The start point. The best point replaces it. | Not empty. Each number is finite. |
  | `lower` | sequence of float | input units | The lowest allowed value of each input. | Finite. One for each input. `lower <= x`. |
  | `upper` | sequence of float | input units | The highest allowed value of each input. | Finite. One for each input. `x <= upper`. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `nelder_mead_work_len(n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x`, `lower` or `upper` is not valid (empty, not finite, a different length, or `x` outside the bounds), an option is not valid, or `work` is too short. To correct it: give bounds that hold the start point.
  - `NonFiniteValueError` (also `ArithmeticError`): The value at the start is not finite. To correct it: check your function at the start point.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. The best point is still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(p):
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2


x = [0.0, 0.0]
work = [0.0] * optim.nelder_mead_work_len(2)
r = optim.nelder_mead_bounded(f, x, [0.0, -1.0], [3.0, 3.0], optim.options_default(), work)
print(f"x = {x[0]:.3f}, {x[1]:.3f}")
print(f"value = {r.value:.6f}")
```

Output:

```text
x = 1.000, -1.000
value = 1.000000
```

- **Method:** It is `nelder_mead` with a simplex that is clipped to the bounds.

### `nelder_mead_work_len`

- **In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.
- **Call:** `def nelder_mead_work_len(n: int) -> int`
  The `_f32` form is `nelder_mead_work_len_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | int | count | The number of inputs of your function. | A whole number. |

- **Result:** `int`. The length of the `work` list: (n + 1) times n, plus n + 1, plus 3 times n.
- **Errors:**

  - None. It does not fail. For a very large `n` the sum can overflow.

- **Example:**

```python
import pyrmathoptimsmall as optim

print(optim.nelder_mead_work_len(2))
```

Output:

```text
15
```

- **Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.

### `powell`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.
- **Call:** `def powell(f: Callable[[tuple[float, ...]], float], x: list[float], options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `powell_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of a tuple of floats | inputs to output | Your function. It takes the point as a tuple of floats and returns one float. | It must return finite numbers. |
  | `x` | list of float | input units | The start point. The best point replaces it. | Not empty. Each number is finite. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `powell_work_len(n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. To correct it: give a good start point, valid options, or a longer `work` list.
  - `NonFiniteValueError` (also `ArithmeticError`): The value at the start is not finite. To correct it: check your function at the start point.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`, or a line search failed. The best point is still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(p):
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2


x = [0.0, 0.0]
work = [0.0] * optim.powell_work_len(2)
r = optim.powell(f, x, optim.options_default(), work)
print(f"x = {x[0]:.3f}, {x[1]:.3f}")
print(f"value = {r.value:.6f}")
```

Output:

```text
x = 1.000, -2.000
value = 0.000000
```

- **Method:** It searches for the lowest point along one direction at a time, and then replaces a direction by the net move.

### `powell_bounded`

- **In plain words:** Finds the inputs that give the lowest value, like `powell`, but keeps each input between a lower and an upper bound. Use it when an input has a limit that you cannot cross.
- **Call:** `def powell_bounded(f: Callable[[tuple[float, ...]], float], x: list[float], lower: Sequence[float], upper: Sequence[float], options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `powell_bounded_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of a tuple of floats | inputs to output | Your function. It takes the point as a tuple of floats and returns one float. | It must return finite numbers. |
  | `x` | list of float | input units | The start point. The best point replaces it. | Not empty. Each number is finite. |
  | `lower` | sequence of float | input units | The lowest allowed value of each input. | Finite. One for each input. `lower <= x`. |
  | `upper` | sequence of float | input units | The highest allowed value of each input. | Finite. One for each input. `x <= upper`. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `powell_work_len(n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x`, `lower` or `upper` is not valid (empty, not finite, a different length, or `x` outside the bounds), an option is not valid, or `work` is too short. To correct it: give bounds that hold the start point.
  - `NonFiniteValueError` (also `ArithmeticError`): The value at the start is not finite. To correct it: check your function at the start point.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. The best point is still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(p):
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2


x = [0.0, 0.0]
work = [0.0] * optim.powell_work_len(2)
r = optim.powell_bounded(f, x, [0.0, -1.0], [3.0, 3.0], optim.options_default(), work)
print(f"x = {x[0]:.3f}, {x[1]:.3f}")
print(f"value = {r.value:.6f}")
```

Output:

```text
x = 1.000, -1.000
value = 1.000000
```

- **Method:** It is `powell` with the line searches kept inside the bounds.

### `powell_work_len`

- **In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.
- **Call:** `def powell_work_len(n: int) -> int`
  The `_f32` form is `powell_work_len_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | int | count | The number of inputs of your function. | A whole number. |

- **Result:** `int`. The length of the `work` list: n times n, plus 3 times n.
- **Errors:**

  - None. It does not fail. For a very large `n` the sum can overflow.

- **Example:**

```python
import pyrmathoptimsmall as optim

print(optim.powell_work_len(2))
```

Output:

```text
10
```

- **Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.

### `bfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.
- **Call:** `def bfgs(f: Callable[[tuple[float, ...], list[float]], float], x: list[float], options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `bfgs_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:** `f` (your function; for `bfgs` and `lbfgs` it is `f(x, g)`: write the slopes into the list `g` and return the value), `x` (the start point; the best point replaces it), `options` (set `gtol`: the default is 0) and `work` (at least `bfgs_work_len(...)` numbers).
- **Result:** `Minimum`: `value`, `iterations`, `evaluations`, `jacobians` and `stop`. The best point is in `x`.
- **Errors:** `InvalidInputError` for an empty or not finite `x`, a wrong option or a short `work`; `NonFiniteValueError` for a start value that is not finite; `IterationLimitError` when the limits or the line search fail. An exception in `f` is raised again after the C call.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(p, g):
    g[0] = 2.0 * (p[0] - 1.0)
    g[1] = 2.0 * (p[1] + 2.0)
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2


options = optim.options_default()
options = optim.Options(0.0, 0.0, 0.0, 0.0, 1e-9, options.max_iter, options.max_evals)
x = [0.0, 0.0]
work = [0.0] * optim.bfgs_work_len(2)
r = optim.bfgs(f, x, options, work)
print(f"x = {x[0]:.3f}, {x[1]:.3f}")
print(f"value = {r.value:.6f}")
```

Output:

```text
x = 1.000, -2.000
value = 0.000000
```

- **Method:** It keeps an estimate of the inverse of the second-slope table and updates it after each step. A line search that meets the strong Wolfe conditions sets the step length.

### `bfgs_work_len`

- **In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.
- **Call:** `def bfgs_work_len(n: int) -> int`
  The `_f32` form is `bfgs_work_len_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | int | count | The number of inputs of your function. | A whole number. |

- **Result:** `int`. The length of the `work` list: n times n, plus 7 times n.
- **Errors:**

  - None. It does not fail. For a very large `n` the sum can overflow.


- **Example:**

```python
import pyrmathoptimsmall as optim


print(optim.bfgs_work_len(2))
```

Output:

```text
18
```

- **Method:** n times n, plus 7 times n: the table, the slopes, the direction and trial points.

### `bfgs_fd`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.
- **Call:** `def bfgs_fd(f: Callable[[tuple[float, ...]], float], x: list[float], options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `bfgs_fd_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:** `f` (your function; for `bfgs` and `lbfgs` it is `f(x, g)`: write the slopes into the list `g` and return the value), `x` (the start point; the best point replaces it), `options` (set `gtol`: the default is 0) and `work` (at least `bfgs_fd_work_len(...)` numbers).
- **Result:** `Minimum`: `value`, `iterations`, `evaluations`, `jacobians` and `stop`. The best point is in `x`.
- **Errors:** `InvalidInputError` for an empty or not finite `x`, a wrong option or a short `work`; `NonFiniteValueError` for a start value that is not finite; `IterationLimitError` when the limits or the line search fail. An exception in `f` is raised again after the C call.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(p):
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2


options = optim.options_default()
options = optim.Options(0.0, 0.0, 0.0, 0.0, 1e-9, options.max_iter, options.max_evals)
x = [0.0, 0.0]
work = [0.0] * optim.bfgs_fd_work_len(2)
r = optim.bfgs_fd(f, x, options, work)
print(f"x = {x[0]:.3f}, {x[1]:.3f}")
print(f"value = {r.value:.6f}")
```

Output:

```text
x = 1.000, -2.000
value = 0.000000
```

- **Method:** It is `bfgs` with slopes from central differences. Each slope costs 2 times n calls of `f`.

### `bfgs_fd_work_len`

- **In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.
- **Call:** `def bfgs_fd_work_len(n: int) -> int`
  The `_f32` form is `bfgs_fd_work_len_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | int | count | The number of inputs of your function. | A whole number. |

- **Result:** `int`. The length of the `work` list: n times n, plus 8 times n.
- **Errors:**

  - None. It does not fail. For a very large `n` the sum can overflow.


- **Example:**

```python
import pyrmathoptimsmall as optim


print(optim.bfgs_fd_work_len(2))
```

Output:

```text
20
```

- **Method:** n times n, plus 8 times n: the same as `bfgs`, with one more list for the difference step.

### `lbfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.
- **Call:** `def lbfgs(f: Callable[[tuple[float, ...], list[float]], float], x: list[float], history: int, options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `lbfgs_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:** `f` (your function; for `bfgs` and `lbfgs` it is `f(x, g)`: write the slopes into the list `g` and return the value), `x` (the start point; the best point replaces it), `history` (past steps to keep, at least 1), `options` (set `gtol`: the default is 0) and `work` (at least `lbfgs_work_len(...)` numbers).
- **Result:** `Minimum`: `value`, `iterations`, `evaluations`, `jacobians` and `stop`. The best point is in `x`.
- **Errors:** `InvalidInputError` for an empty or not finite `x`, a wrong option or a short `work`; `NonFiniteValueError` for a start value that is not finite; `IterationLimitError` when the limits or the line search fail. An exception in `f` is raised again after the C call.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(p, g):
    g[0] = 2.0 * (p[0] - 1.0)
    g[1] = 2.0 * (p[1] + 2.0)
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2


options = optim.options_default()
options = optim.Options(0.0, 0.0, 0.0, 0.0, 1e-9, options.max_iter, options.max_evals)
x = [0.0, 0.0]
work = [0.0] * optim.lbfgs_work_len(2, 5)
r = optim.lbfgs(f, x, 5, options, work)
print(f"x = {x[0]:.3f}, {x[1]:.3f}")
print(f"value = {r.value:.6f}")
```

Output:

```text
x = 1.000, -2.000
value = 0.000000
```

- **Method:** It is `bfgs` that keeps only the last `history` steps and rebuilds the direction from them. It needs memory in the order of `history` times n.

### `lbfgs_work_len`

- **In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.
- **Call:** `def lbfgs_work_len(n: int, history: int) -> int`
  The `_f32` form is `lbfgs_work_len_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | int | count | The number of inputs of your function. | A whole number. |
  | `history` | int | count | The past steps that `lbfgs` keeps. | A whole number, at least 1. |

- **Result:** `int`. The length of the `work` list: 2 times history times n, plus 2 times history, plus 6 times n.
- **Errors:**

  - None. It does not fail. For a very large `n` the sum can overflow.


- **Example:**

```python
import pyrmathoptimsmall as optim


print(optim.lbfgs_work_len(2, 5))
```

Output:

```text
42
```

- **Method:** 2 times history times n, plus 2 times history, plus 6 times n.

## Fit a model to measurements

### `levenberg_marquardt`

- **In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.
- **Call:** `def levenberg_marquardt(residual: Callable[[tuple[float, ...], list[float]], None], jacobian: Callable[[tuple[float, ...], list[float]], None], x: list[float], m: int, options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `levenberg_marquardt_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `residual` | function of (tuple, list) | model values to residuals | Your function. It gets the model values as a tuple and writes the `m` residuals into the list. | It must write finite numbers. |
  | `jacobian` | function of (tuple, list) | model values to slopes | Your function. It writes the `m` by `n` table of slopes into the list, row by row. | It must write finite numbers. |
  | `x` | list of float | model units | The start values of the model. The best values replace it. | Not empty. Each number is finite. |
  | `m` | int | count | The number of residuals. | At least the length of `x`. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `lm_work_len(m, n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. To correct it: give a good start point, a larger `m`, valid options, or a longer `work` list (use `lm_work_len`).
  - `NonFiniteValueError` (also `ArithmeticError`): The first residuals are not finite. To correct it: check your residual function at the start point.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. The best values are still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim

t = [1.0, 2.0, 3.0]
y = [2.1, 3.9, 6.2]


def residual(x, out):
    for i in range(3):
        out[i] = x[0] * t[i] - y[i]


def jacobian(x, out):
    for i in range(3):
        out[i] = t[i]


x = [1.0]
work = [0.0] * optim.lm_work_len(3, 1)
r = optim.levenberg_marquardt(residual, jacobian, x, 3, optim.options_default(), work)
print(f"slope = {x[0]:.4f}, cost = {r.value:.4f}")
```

Output:

```text
slope = 2.0357, cost = 0.0211
```

- **Method:** It takes steps that blend the Gauss-Newton step and the steepest descent step, and it solves each step with a Cholesky factorization.

### `levenberg_marquardt_fd`

- **In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.
- **Call:** `def levenberg_marquardt_fd(residual: Callable[[tuple[float, ...], list[float]], None], x: list[float], m: int, options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `levenberg_marquardt_fd_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `residual` | function of (tuple, list) | model values to residuals | Your function. It gets the model values as a tuple and writes the `m` residuals into the list. The library may call it near the edge of the allowed values. | It must write finite numbers. |
  | `x` | list of float | model units | The start values of the model. The best values replace it. | Not empty. Each number is finite. |
  | `m` | int | count | The number of residuals. | At least the length of `x`. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `lm_work_len(m, n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. To correct it: give a good start point, a larger `m`, valid options, or a longer `work` list (use `lm_work_len`).
  - `NonFiniteValueError` (also `ArithmeticError`): A residual is not finite. To correct it: check your residual function.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. The best values are still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim

t = [1.0, 2.0, 3.0]
y = [2.1, 3.9, 6.2]


def residual(x, out):
    for i in range(3):
        out[i] = x[0] * t[i] - y[i]


def jacobian(x, out):
    for i in range(3):
        out[i] = t[i]


x = [1.0]
work = [0.0] * optim.lm_work_len(3, 1)
r = optim.levenberg_marquardt_fd(residual, x, 3, optim.options_default(), work)
print(f"slope = {x[0]:.4f}, cost = {r.value:.4f}")
```

Output:

```text
slope = 2.0357, cost = 0.0211
```

- **Method:** It is the same method as `levenberg_marquardt`, with slopes from forward finite differences.

### `levenberg_marquardt_weighted`

- **In plain words:** Fits a model to your measurements, when some measurements count more than others. Use it when you know how much to trust each measurement.
- **Call:** `def levenberg_marquardt_weighted(residual: Callable[[tuple[float, ...], list[float]], None], jacobian: Callable[[tuple[float, ...], list[float]], None], weights: Sequence[float], x: list[float], m: int, options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `levenberg_marquardt_weighted_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `residual` | function of (tuple, list) | model values to residuals | Your function. It gets the model values as a tuple and writes the `m` residuals into the list. | It must write finite numbers. |
  | `jacobian` | function of (tuple, list) | model values to slopes | Your function. It writes the `m` by `n` table of slopes into the list, row by row. | It must write finite numbers. |
  | `weights` | sequence of float | none | One weight for each residual. A weight multiplies the squared residual. | Finite and at least 0. One for each of the `m` residuals. |
  | `x` | list of float | model units | The start values of the model. The best values replace it. | Not empty. Each number is finite. |
  | `m` | int | count | The number of residuals. | At least the length of `x`. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `lm_work_len(m, n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or not finite, `m` is less than the length of `x`, a weight is not valid, an option is not valid, or `work` is too short. The error name is `weights` for a bad weight. To correct it: give valid weights and a long enough `work` list.
  - `NonFiniteValueError` (also `ArithmeticError`): The first residuals are not finite. To correct it: check your residual function at the start point.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. The best values are still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim

t = [1.0, 2.0, 3.0]
y = [2.1, 3.9, 6.2]


def residual(x, out):
    for i in range(3):
        out[i] = x[0] * t[i] - y[i]


def jacobian(x, out):
    for i in range(3):
        out[i] = t[i]


x = [1.0]
work = [0.0] * optim.lm_work_len(3, 1)
r = optim.levenberg_marquardt_weighted(
    residual, jacobian, [1.0, 1.0, 4.0], x, 3, optim.options_default(), work
)
print(f"slope = {x[0]:.4f}, cost = {r.value:.4f}")
```

Output:

```text
slope = 2.0561, cost = 0.0255
```

- **Method:** It is `levenberg_marquardt` on residuals and slopes that are scaled by the square roots of the weights.

### `levenberg_marquardt_robust`

- **In plain words:** Fits a model to your measurements, when a few measurements may be wrong. A robust loss gives less power to large residuals. Use it when your data has outliers.
- **Call:** `def levenberg_marquardt_robust(residual: Callable[[tuple[float, ...], list[float]], None], jacobian: Callable[[tuple[float, ...], list[float]], None], loss: int, f_scale: float, x: list[float], m: int, options: Options, work: list[float]) -> Minimum`
  The `_f32` form is `levenberg_marquardt_robust_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `residual` | function of (tuple, list) | model values to residuals | Your function. It gets the model values as a tuple and writes the `m` residuals into the list. | It must write finite numbers. |
  | `jacobian` | function of (tuple, list) | model values to slopes | Your function. It writes the `m` by `n` table of slopes into the list, row by row. | It must write finite numbers. |
  | `loss` | int | none | The loss code: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan. | 0 to 4. |
  | `f_scale` | float | residual units | The size of a residual that you still call normal. A larger residual counts less. | Finite and above 0. |
  | `x` | list of float | model units | The start values of the model. The best values replace it. | Not empty. Each number is finite. |
  | `m` | int | count | The number of residuals. | At least the length of `x`. |
  | `options` | Options | none | The search settings. Pass `options_default()` for the usual values. | Each tolerance is finite and at least 0. `max_iter` and `max_evals` are at least 1. |
  | `work` | list of float | same as the data | Spare numbers for the method. The function changes them. | At least `lm_robust_work_len(m, n)` numbers. |

- **Result:** `Minimum`. `value` (float): the final value of the function, or for a fit the cost (half the sum of the squared residuals). `iterations`, `evaluations` and `jacobians` (ints): the work done. `stop` (`Stop`): why the search stopped. The best point is written into `x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or not finite, `m` is less than the length of `x`, `loss` or `f_scale` is not valid, an option is not valid, or `work` is too short. The error name is `f_scale` for a bad scale. To correct it: give a loss from 0 to 4, a positive `f_scale`, and a long enough `work` list.
  - `NonFiniteValueError` (also `ArithmeticError`): The first residuals are not finite. To correct it: check your residual function at the start point.
  - `IterationLimitError` (also `ArithmeticError`): The search reached `max_iter` or `max_evals`. The best values are still in `x`. To correct it: raise the limits, or start nearer the answer.

- **Example:**

```python
import pyrmathoptimsmall as optim

t = [1.0, 2.0, 3.0]
y = [2.1, 3.9, 16.2]


def residual(x, out):
    for i in range(3):
        out[i] = x[0] * t[i] - y[i]


def jacobian(x, out):
    for i in range(3):
        out[i] = t[i]


x = [1.0]
work = [0.0] * optim.lm_robust_work_len(3, 1)
r = optim.levenberg_marquardt_robust(
    residual, jacobian, 2, 1.0, x, 3, optim.options_default(), work
)
print(f"slope = {x[0]:.4f}, cost = {r.value:.4f}")
```

Output:

```text
slope = 3.1000, cost = 8.7000
```

- **Method:** It is `levenberg_marquardt` with a robust loss on the residuals.

### `lm_work_len`

- **In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.
- **Call:** `def lm_work_len(m: int, n: int) -> int`
  The `_f32` form is `lm_work_len_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | int | count | The number of residuals. | A whole number. |
  | `n` | int | count | The number of model values. | A whole number. |

- **Result:** `int`. The length of the `work` list: m times n, plus 2 times m, plus 2 times n times n, plus 3 times n.
- **Errors:**

  - None. It does not fail. For very large numbers the result stops at the largest whole number.

- **Example:**

```python
import pyrmathoptimsmall as optim

print(optim.lm_work_len(3, 1))
```

Output:

```text
14
```

- **Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.

### `lm_robust_work_len`

- **In plain words:** Tells you how many spare numbers `levenberg_marquardt_robust` needs. Call it before you make the `work` list.
- **Call:** `def lm_robust_work_len(m: int, n: int) -> int`
  The `_f32` form is `lm_robust_work_len_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | int | count | The number of residuals. | A whole number. |
  | `n` | int | count | The number of model values. | A whole number. |

- **Result:** `int`. The length of the `work` list.
- **Errors:**

  - None. It does not fail.

- **Example:**

```python
import pyrmathoptimsmall as optim

print(optim.lm_robust_work_len(3, 1))
```

Output:

```text
21
```

- **Method:** It adds the sizes of the tables that the robust method keeps.

## Fit with errors in x and in y

### `odr_fit`

- **In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.
- **Call:** `def odr_fit(model: Callable[..., Any], deriv: Callable[..., Any], x: Dyn, y: Dyn, sigma_x: Dyn, sigma_y: Dyn, beta0: Sequence[float], options: object = None, *, m: int = 1, q: int = 1) -> OdrResult`. The `_f32` form is `odr_fit_f32`.
- **Inputs:** `model(x_row, beta)` gives the `q` model values. `deriv(x_row, beta)` gives `(G, X)`: the slopes by `beta` (`q` by `p`) and by x (`q` by `m`), row by row. `x`, `y`, `sigma_x` and `sigma_y` hold one row for each point, in the units of x and of y. `beta0` is the start value. `options` is `Options` or `None`.
- **Result:** `OdrResult`: `beta`, `delta` (the corrections of x), `cov` (first order, `p` by `p`), `s` (the sum of squares), `dof`, `scale`, `iterations`, `evaluations` and `stop`.
- **Errors:** `InvalidInputError` for a bad input (an example is more than 32 parameters). `IterationLimitError` at the limits. An error that your function raises is raised again after the call; it never crosses the C call.
- **Example:**

```python
import pyrmathoptimsmall as optim

x = [0.0, 0.9, 1.8, 2.6, 3.3, 4.4, 5.2, 6.1, 6.5, 7.4]
y = [5.9, 5.4, 4.4, 4.6, 3.5, 3.7, 2.8, 2.8, 2.4, 1.5]
sx = [0.0316, 0.0316, 0.0447, 0.0354, 0.0707, 0.1118, 0.1291, 0.2236, 0.7454, 1.0]
sy = [1.0, 0.7454, 0.5, 0.3536, 0.2236, 0.2236, 0.1195, 0.1195, 0.1, 0.0447]


def model(x, beta):
    return [beta[0] + beta[1] * x[0]]


def deriv(x, beta):
    return [1.0, x[0]], [beta[1]]


r = optim.odr_fit(model, deriv, x, y, sx, sy, [5.0, -0.5])
print(f"b0 = {r.beta[0]:.3f}, b1 = {r.beta[1]:.3f}, S = {r.s:.2f}")
```

Output:

```text
b0 = 5.480, b1 = -0.481, S = 11.87
```
- **Method:** It fits by orthogonal distance regression: it moves both the parameters and the x values to make the weighted sum of squares small.


### `odr_fit_cov`

- **In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.
- **Call:** `def odr_fit_cov(model: Callable[..., Any], deriv: Callable[..., Any], x: Dyn, y: Dyn, err_cov: Dyn, beta0: Sequence[float], options: object = None, *, m: int = 1, q: int = 1) -> OdrResult`. Each matrix has side `m + q`, in squared units. The result and errors are as for `odr_fit`. The `_f32` form is `odr_fit_cov_f32`.
- **Inputs:** As for `odr_fit`; the call line lists the arguments.
- **Result:** `OdrResult`, as for `odr_fit`.
- **Errors:** As for `odr_fit`.
- **Example:** The call is as for `odr_fit` with the arguments of the call line.

- **Method:** As `odr_fit`, with the full error matrix of each point in place of two separate errors.


### `odr_fit_fd`

- **In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.
- **Call:** `def odr_fit_fd(model: Callable[..., Any], x: Dyn, y: Dyn, sigma_x: Dyn, sigma_y: Dyn, beta0: Sequence[float], options: object = None, *, m: int = 1, q: int = 1) -> OdrResult`. The result and errors are as for `odr_fit`. The `_f32` form is `odr_fit_fd_f32`.
- **Inputs:** As for `odr_fit`; the call line lists the arguments.
- **Result:** `OdrResult`, as for `odr_fit`.
- **Errors:** As for `odr_fit`.
- **Example:** The call is as for `odr_fit` with the arguments of the call line.

- **Method:** As `odr_fit`; the slopes are found by small steps of the model.


### `odr_fit_implicit`

- **In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.
- **Call:** `def odr_fit_implicit(model: Callable[..., Any], deriv: Callable[..., Any], x: Dyn, sigma_x: Dyn, beta0: Sequence[float], options: object = None, *, m: int = 2) -> OdrResult`. The model gives one value that is 0 on the curve. The result and errors are as for `odr_fit`. The `_f32` form is `odr_fit_implicit_f32`.
- **Inputs:** As for `odr_fit`; the call line lists the arguments.
- **Result:** `OdrResult`, as for `odr_fit`.
- **Errors:** As for `odr_fit`.
- **Example:** The call is as for `odr_fit` with the arguments of the call line.

- **Method:** As `odr_fit`, for a model that is 0 on the curve.


### `odr_fixed`

- **In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.
- **Call:** `def odr_fixed(model: Callable[..., Any], deriv: Callable[..., Any], x: Dyn, y: Dyn, sigma_x: Dyn, sigma_y: Dyn, beta0: Sequence[float], fixed_mask: Sequence[bool] = (), lower: Sequence[float] = (), upper: Sequence[float] = (), options: object = None, *, m: int = 1, q: int = 1) -> OdrResult`. An empty part is not used. The result and errors are as for `odr_fit`. The `_f32` form is `odr_fixed_f32`.
- **Inputs:** As for `odr_fit`; the call line lists the arguments.
- **Result:** `OdrResult`, as for `odr_fit`.
- **Errors:** As for `odr_fit`.
- **Example:** The call is as for `odr_fit` with the arguments of the call line.

- **Method:** As `odr_fit`; fixed parameters stay at the start value, and the others stay between the bounds.


### `odr_work_len`

- **In plain words:** Tells you how many spare numbers the fits with errors in x and y need.
- **Call:** `def odr_work_len(n: int, p: int, m: int, q: int) -> int`. The Python functions make the work array themselves.
- **Inputs:** `n` (points), `p` (parameters), `m` (x columns) and `q` (y columns), all whole numbers.
- **Result:** An int: the length of the work array.
- **Errors:** None; it raises no error.
- **Example:** `optim.odr_work_len(10, 2, 1, 1)` gives the length for 10 points and 2 parameters.
- **Method:** It calls the C function that gives the length.

## Uncertainty of a fit

### `covariance`

- **In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.
- **Call:** `def covariance(jac: Sequence[float], m: int, n: int, cost: float, cov: list[float], work: list[float]) -> None`
  The `_f32` form is `covariance_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jac` | sequence of float | slope units | The table of slopes at the fitted values, `m` rows and `n` columns, row by row. | At least `m` times `n` numbers. |
  | `m` | int | count | The number of residuals. | More than `n`. |
  | `n` | int | count | The number of model values. | At least 1. |
  | `cost` | float | residual units squared | Half the sum of the squared residuals. | Finite and at least 0. |
  | `cov` | list of float | model units squared | The output table, `n` by `n`, row by row. | At least `n` times `n` numbers. |
  | `work` | list of float | same as the data | Spare numbers. The function changes them. | At least `n` times `n`, plus `n` numbers. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, `m` is not more than `n`, a list is too short, or `cost` is not finite or is below 0. To correct it: give a full table, `m` more than `n`, and a good cost.
  - `NotPositiveDefiniteError` (also `ArithmeticError`): The table of slopes has no full rank (for example a column of zeros). To correct it: remove the model value that has no effect, or change the data.

- **Example:**

```python
import pyrmathoptimsmall as optim

jac = [1.0, 2.0, 3.0]
cov = [0.0]
work = [0.0, 0.0]
optim.covariance(jac, 3, 1, 0.05, cov, work)
print(f"{cov[0]:.6f}")
```

Output:

```text
0.003571
```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and scales it by the residual variance.

### `covariance_unscaled`

- **In plain words:** Tells you how uncertain your fitted values are, when you already know the error of each measurement. Use it for a weighted fit with known standard deviations.
- **Call:** `def covariance_unscaled(jac: Sequence[float], m: int, n: int, cov: list[float], work: list[float]) -> None`
  The `_f32` form is `covariance_unscaled_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jac` | sequence of float | slope units | The table of slopes at the fitted values, `m` rows and `n` columns, row by row. | At least `m` times `n` numbers. |
  | `m` | int | count | The number of residuals. | More than `n`. |
  | `n` | int | count | The number of model values. | At least 1. |
  | `cov` | list of float | model units squared | The output table, `n` by `n`, row by row. | At least `n` times `n` numbers. |
  | `work` | list of float | same as the data | Spare numbers. The function changes them. | At least `n` times `n`, plus `n` numbers. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, `m` is less than `n`, or a list is too short. To correct it: give a full table and long enough lists.
  - `NotPositiveDefiniteError` (also `ArithmeticError`): The table of slopes has no full rank (for example a column of zeros). To correct it: remove the model value that has no effect, or change the data.

- **Example:**

```python
import pyrmathoptimsmall as optim

jac = [1.0, 2.0, 3.0]
cov = [0.0]
work = [0.0, 0.0]
optim.covariance_unscaled(jac, 3, 1, cov, work)
print(f"{cov[0]:.6f}")
```

Output:

```text
0.071429
```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization. It does not scale the result.

### `standard_errors`

- **In plain words:** Gives the error bar of each fitted value from a covariance table. Use it after `covariance`.
- **Call:** `def standard_errors(cov: Sequence[float], n: int, se: list[float]) -> None`
  The `_f32` form is `standard_errors_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cov` | sequence of float | model units squared | The covariance table, `n` by `n`, row by row. | At least `n` times `n` numbers. |
  | `n` | int | count | The number of model values. | At least 1. |
  | `se` | list of float | model units | The output list of error bars. | At least `n` places. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, or a list is too short. To correct it: give `n` at least 1 and long enough lists.
  - `NonFiniteValueError` (also `ArithmeticError`): A diagonal value is not finite or is below 0. To correct it: check the covariance table.

- **Example:**

```python
import pyrmathoptimsmall as optim

se = [0.0, 0.0]
optim.standard_errors([4.0, 1.0, 1.0, 9.0], 2, se)
print(se)
```

Output:

```text
[2.0, 3.0]
```

- **Method:** It takes the square root of each diagonal value.

### `correlation`

- **In plain words:** Shows how strongly each pair of fitted values moves together. Use it after `covariance`. A value near 1 or -1 means the two values depend on each other.
- **Call:** `def correlation(cov: Sequence[float], n: int, corr: list[float]) -> None`
  The `_f32` form is `correlation_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cov` | sequence of float | model units squared | The covariance table, `n` by `n`, row by row. | At least `n` times `n` numbers. |
  | `n` | int | count | The number of model values. | At least 1. |
  | `corr` | list of float | none | The output table, `n` by `n`, row by row. | At least `n` times `n` numbers. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, or a list is too short. To correct it: give `n` at least 1 and long enough lists.
  - `NonFiniteValueError` (also `ArithmeticError`): A diagonal value is not finite or is not above 0. To correct it: check the covariance table.

- **Example:**

```python
import pyrmathoptimsmall as optim

corr = [0.0] * 4
optim.correlation([4.0, 1.0, 1.0, 9.0], 2, corr)
print([round(v, 4) for v in corr])
```

Output:

```text
[1.0, 0.1667, 0.1667, 1.0]
```

- **Method:** It divides each covariance by the product of the two error bars.

## Slopes

### `gradient_fd`

- **In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.
- **Call:** `def gradient_fd(f: Callable[[tuple[float, ...]], float], x: Sequence[float], g: list[float]) -> int`
  The `_f32` form is `gradient_fd_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of a tuple of floats | inputs to output | Your function. It takes the point as a tuple of floats and returns one float. | It must return finite numbers. |
  | `x` | sequence of float | input units | The point. The function restores it at the end. | Not empty. Each number is finite. |
  | `g` | list of float | function units per input unit | The output list of slopes. | At least as many places as `x`. |

- **Result:** `int`. The number of calls of `f` (2 for each input). The slopes are in `g`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, or `g` is too short. To correct it: give a good point and a long enough list.
  - `NonFiniteValueError` (also `ArithmeticError`): A value of `f` is not finite. To correct it: check your function near the point.

- **Example:**

```python
import pyrmathoptimsmall as optim

g = [0.0, 0.0]
n = optim.gradient_fd(lambda p: p[0] ** 2 + 3.0 * p[1], [1.0, 2.0], g)
print(n)
print([round(v, 4) for v in g])
```

Output:

```text
4
[2.0, 3.0]
```

- **Method:** It uses central finite differences with a step of about the cube root of the machine precision times the input.

### `gradient_richardson`

- **In plain words:** Finds the slopes of a rule with several inputs, at one point, with a more exact method than `gradient_fd`. It calls your rule more often. Use it when you need slopes with small error.
- **Call:** `def gradient_richardson(f: Callable[[tuple[float, ...]], float], x: Sequence[float], g: list[float]) -> int`
  The `_f32` form is `gradient_richardson_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of a tuple of floats | inputs to output | Your function. It takes the point as a tuple of floats and returns one float. | It must return finite numbers. |
  | `x` | sequence of float | input units | The point. The function restores it at the end. | Not empty. Each number is finite. |
  | `g` | list of float | function units per input unit | The output list of slopes. | At least as many places as `x`. |

- **Result:** `int`. The number of calls of `f`. The slopes are in `g`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, or `g` is too short. To correct it: give a good point and a long enough list.
  - `NonFiniteValueError` (also `ArithmeticError`): A value of `f` is not finite. To correct it: check your function near the point.

- **Example:**

```python
import pyrmathoptimsmall as optim

g = [0.0, 0.0]
n = optim.gradient_richardson(lambda p: p[0] ** 2 + 3.0 * p[1], [1.0, 2.0], g)
print(n)
print([round(v, 6) for v in g])
```

Output:

```text
8
[2.0, 3.0]
```

- **Method:** It uses central differences with Richardson extrapolation.

### `derivative_richardson`

- **In plain words:** Finds the slope of a rule with one input, at one point, and gives the number of calls. Use it to check the slope of a function.
- **Call:** `def derivative_richardson(f: Callable[[float], float], x: float) -> Derivative`
  The `_f32` form is `derivative_richardson_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of one float | input to output | Your function. It takes one float and returns one float. | It must return finite numbers. |
  | `x` | float | input units | The point. | Finite. |

- **Result:** `Derivative`. `value` (float, function units per input unit): the slope. `evaluations` (int): the number of calls of `f`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is not finite. To correct it: give a finite point.
  - `NonFiniteValueError` (also `ArithmeticError`): A value of `f` is not finite. To correct it: check your function near the point.

- **Example:**

```python
import pyrmathoptimsmall as optim

d = optim.derivative_richardson(lambda x: x**3, 2.0)
print(f"{d.value:.6f}")
print(d.evaluations)
```

Output:

```text
12.000000
4
```

- **Method:** It uses central differences with Richardson extrapolation.

### `hessian_fd`

- **In plain words:** Finds the table of second slopes of a rule with several inputs, at one point. It shows how the slopes change. Use it to see how curved a function is.
- **Call:** `def hessian_fd(f: Callable[[tuple[float, ...]], float], x: Sequence[float], hess: list[float]) -> int`
  The `_f32` form is `hessian_fd_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of a tuple of floats | inputs to output | Your function. It takes the point as a tuple of floats and returns one float. | It must return finite numbers. |
  | `x` | sequence of float | input units | The point. The function restores it at the end. | Not empty. Each number is finite. |
  | `hess` | list of float | function units per input unit squared | The output table, `n` by `n`, row by row. | At least `n` times `n` places. |

- **Result:** `int`. The number of calls of `f`. The table is in `hess`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, or `hess` is too short. To correct it: give a good point and a long enough list.
  - `NonFiniteValueError` (also `ArithmeticError`): A value of `f` is not finite. To correct it: check your function near the point.

- **Example:**

```python
import pyrmathoptimsmall as optim

h = [0.0] * 4
optim.hessian_fd(lambda p: p[0] ** 2 + p[0] * p[1], [1.0, 2.0], h)
print([round(v, 3) + 0.0 for v in h])
```

Output:

```text
[2.0, 1.0, 1.0, 0.0]
```

- **Method:** It uses central finite differences of the function values.

### `jacobian_fd`

- **In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.
- **Call:** `def jacobian_fd(f: Callable[[tuple[float, ...], list[float]], None], x: Sequence[float], r0: Sequence[float], jac: list[float], work: list[float]) -> int`
  The `_f32` form is `jacobian_fd_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function of (tuple, list) | inputs to results | Your function. It gets the point as a tuple and writes a list of results. | It must write finite numbers. |
  | `x` | sequence of float | input units | The point. The function restores it at the end. | Not empty. Each number is finite. |
  | `r0` | sequence of float | result units | The results of `f` at `x`. | Not empty. Up to date. |
  | `jac` | list of float | result units per input unit | The output table, row by row. | At least `m` times `n` places (`m` is the length of `r0`, `n` the length of `x`). |
  | `work` | list of float | result units | Spare numbers. | At least `m` places. |

- **Result:** `int`. The number of calls of `f` (one for each input). The table is in `jac`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `x` is empty or holds a number that is not finite, `r0` is empty, or `jac` or `work` is too short. To correct it: give a good point and long enough lists.
  - `NonFiniteValueError` (also `ArithmeticError`): A result of `f` is not finite. To correct it: check your function near the point.

- **Example:**

```python
import pyrmathoptimsmall as optim


def f(x, out):
    out[0] = x[0] * x[1]
    out[1] = x[0] + x[1]


x = [2.0, 3.0]
r0 = [0.0, 0.0]
f(x, r0)
jac = [0.0] * 4
work = [0.0] * 2
optim.jacobian_fd(f, x, r0, jac, work)
print([round(v, 3) for v in jac])
```

Output:

```text
[3.0, 2.0, 1.0, 1.0]
```

- **Method:** It uses forward finite differences with a step of about the square root of the machine precision times the input.

## Matrices with Cholesky factors

### `cholesky_factor`

- **In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.
- **Call:** `def cholesky_factor(a: list[float], n: int) -> None`
  The `_f32` form is `cholesky_factor_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | list of float | matrix units | The matrix, row by row. Only the lower triangle counts. The result replaces the lower triangle. | At least `n` times `n` numbers. Symmetric and positive definite. |
  | `n` | int | count | The size of the matrix. | At least 1. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, or `a` is too short. To correct it: give `n` at least 1 and lists of the full length.
  - `NotPositiveDefiniteError` (also `ArithmeticError`): The matrix is not positive definite: a pivot is not above zero. To correct it: check that the matrix is symmetric and positive definite.

- **Example:**

```python
import pyrmathoptimsmall as optim

a = [4.0, 2.0, 2.0, 3.0]
optim.cholesky_factor(a, 2)
print(f"{a[0]:.4f} {a[2]:.4f} {a[3]:.4f}")
```

Output:

```text
2.0000 1.0000 1.4142
```

- **Method:** It writes the matrix A as L times the mirror of L, column by column.

### `cholesky_solve`

- **In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.
- **Call:** `def cholesky_solve(l: Sequence[float], n: int, b: list[float]) -> None`
  The `_f32` form is `cholesky_solve_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | sequence of float | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | int | count | The size of the matrix. | At least 1. |
  | `b` | list of float | right-hand side units | The right-hand side. The answer replaces the first `n` numbers. | At least `n` numbers. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, or `l` or `b` is too short. To correct it: give `n` at least 1 and lists of the full length.

- **Example:**

```python
import pyrmathoptimsmall as optim

a = [4.0, 2.0, 2.0, 3.0]
optim.cholesky_factor(a, 2)
b = [2.0, 5.0]
optim.cholesky_solve(a, 2, b)
print([round(v, 4) for v in b])
```

Output:

```text
[-0.5, 2.0]
```

- **Method:** It solves with the triangle forward, and then with its mirror backward.

### `cholesky_inverse`

- **In plain words:** Gives the inverse of a symmetric matrix, after you have split it. Use it when you need the whole inverse and not only one solution.
- **Call:** `def cholesky_inverse(l: Sequence[float], n: int, out: list[float]) -> None`
  The `_f32` form is `cholesky_inverse_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | sequence of float | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | int | count | The size of the matrix. | At least 1. |
  | `out` | list of float | inverse of matrix units | The output table, row by row. | At least `n` times `n` places. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, or `l` or `out` is too short. To correct it: give `n` at least 1 and lists of the full length.

- **Example:**

```python
import pyrmathoptimsmall as optim

a = [4.0, 2.0, 2.0, 3.0]
optim.cholesky_factor(a, 2)
inv = [0.0] * 4
optim.cholesky_inverse(a, 2, inv)
print([round(v, 4) for v in inv])
```

Output:

```text
[0.375, -0.25, -0.25, 0.5]
```

- **Method:** It solves for each column of the identity matrix with the factor.

### `cholesky_logdet`

- **In plain words:** Gives the natural logarithm of the determinant of a symmetric matrix, after you have split it. Use it in statistics, for example for a likelihood.
- **Call:** `def cholesky_logdet(l: Sequence[float], n: int) -> float`
  The `_f32` form is `cholesky_logdet_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | sequence of float | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | int | count | The size of the matrix. | At least 1. |

- **Result:** `float`. The natural logarithm of the determinant. It has no unit.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, or `l` is too short. To correct it: give `n` at least 1 and lists of the full length.

- **Example:**

```python
import pyrmathoptimsmall as optim

a = [4.0, 2.0, 2.0, 3.0]
optim.cholesky_factor(a, 2)
print(f"{optim.cholesky_logdet(a, 2):.4f}")
```

Output:

```text
2.0794
```

- **Method:** It adds the logarithms of the diagonal of the factor, and doubles the sum.

### `cholesky_rank1_update`

- **In plain words:** Changes a factor so that it matches the matrix plus a column times itself. Use it when the matrix gets one new data point, and you do not want to split it again.
- **Call:** `def cholesky_rank1_update(l: list[float], n: int, v: list[float]) -> None`
  The `_f32` form is `cholesky_rank1_update_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | list of float | matrix units | The factor from `cholesky_factor`, row by row. The new factor replaces it. | At least `n` times `n` numbers. |
  | `n` | int | count | The size of the matrix. | At least 1. |
  | `v` | list of float | matrix units | The column to add. The function uses it as work space and may change it. | At least `n` numbers. |

- **Result:** `None`. Nothing. The answer is written into the list that you pass.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0, or `l` or `v` is too short. To correct it: give `n` at least 1 and lists of the full length.
  - `NonFiniteValueError` (also `ArithmeticError`): The new factor is not finite. To correct it: check the numbers in `v`.

- **Example:**

```python
import pyrmathoptimsmall as optim

a = [4.0, 2.0, 2.0, 3.0]
optim.cholesky_factor(a, 2)
optim.cholesky_rank1_update(a, 2, [1.0, 0.0])
print(f"{a[0]:.4f} {a[2]:.4f} {a[3]:.4f}")
```

Output:

```text
2.2361 0.8944 1.4832
```

- **Method:** It uses a sequence of plane rotations on the factor.

### `curve_work_len`

- **In plain words:** Gives the length of the work list that `curve_fit` and `curve_covariance` need. Use it before a fit, to make the work list.
- **Call:** `def curve_work_len(curve: int, m: int) -> int`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve: 0, 1 or 2. | A code of `Curve`. |
  | `m` | int | count | The number of readings. | At least 1. |

- **Result:** `int`. The number of numbers in the work list.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `curve` is not a code of `Curve`. To correct it: use `Curve.LOGISTIC4`, `Curve.LOGISTIC5` or `Curve.MICHAELIS_MENTEN`.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
print(optim.curve_work_len(C, 12))
```

Output:

```text
116
```

- **Method:** It adds the room for the fit and for the covariance, and takes the larger.

### `curve_value_batch`

- **In plain words:** Gives a calibration response for each concentration in a table.
- **Call:** `def curve_value_batch(curve: int, p: object, x: object, out: object) -> None`
- **Inputs:** `curve` is a code of `Curve`. `p` holds the shared curve parameters.
  `x` holds concentrations. Both accept one-dimensional buffers of native doubles.
  `out` is a writable contiguous buffer of doubles with the same length as `x`.
- **Result:** Returns `None` and writes each response into `out`, with the bits of `curve_value`.
- **Errors:** `TypeError` for an unsupported buffer. `InvalidInputError` for an unknown
  curve, invalid parameters, invalid concentration, or output length mismatch.
  Failed rows become NaN and later rows are evaluated; the error's `index` names the
  first failed row. A length error leaves `out` unchanged and has no row index.
  Empty input succeeds without checking the shared parameters.
- **Example:**

```python
from array import array
import pyrmathoptimsmall as optim

p = array("d", [2.0, 0.0])
x = array("d", [1.0, 2.0])
out = array("d", [0.0, 0.0])
optim.curve_value_batch(optim.Curve.MICHAELIS_MENTEN, p, x, out)
print([f"{v:.6f}" for v in out])
```

Output:

```text
['1.000000', '1.333333']
```

- **Method:** Calls `curve_value` separately for each concentration in double precision.

### `curve_value`

- **In plain words:** Gives the response of a calibration curve at a concentration. Use it to draw a curve, or to predict a reading.
- **Call:** `def curve_value(curve: int, p: Sequence[float], x: float, *, single: bool = False) -> float`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `p` | sequence of float | curve units | The parameters of the curve: `[a, b, ln c, d]`, `[a, b, ln c, d, g]` or `[vmax, ln km]`. | The length that the curve needs. |
  | `x` | float | concentration | The concentration. | Greater than 0. |

- **Result:** `float`. The response, in the unit of the readings.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `curve` is unknown, `p` has the wrong length, or `x` is not positive. To correct it: check the arguments.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
print(f"{optim.curve_value(C, P, 1.5):.6f}")
```

Output:

```text
2.124621
```

- **Method:** It computes the formula of the curve with logarithms and exponentials.

### `curve_gradient`

- **In plain words:** Gives the response and its slopes for each parameter. Use it to fit a curve with your own routine.
- **Call:** `def curve_gradient(curve: int, p: Sequence[float], x: float, grad: list[float], *, single: bool = False) -> float`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `p` | sequence of float | curve units | The parameters. | The length that the curve needs. |
  | `x` | float | concentration | The concentration. | Greater than 0. |
  | `grad` | list of float | curve units | Receives the slopes. | As long as `p`. |

- **Result:** `float`. The response. The slopes are written into `grad`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `curve` is unknown, or a list has the wrong length. To correct it: use lists of the right length.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
g = [0.0] * 4
print(f"{optim.curve_gradient(C, P, 1.5, g):.6f}")
print(f"{g[3]:.6f}")
```

Output:

```text
2.124621
0.658610
```

- **Method:** It writes the exact derivatives of the formula.

### `curve_start`

- **In plain words:** Makes a start guess of the parameters from your data. Use it before `curve_fit`.
- **Call:** `def curve_start(curve: int, x: Sequence[float], y: Sequence[float], p: list[float], *, single: bool = False) -> None`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `x` | sequence of float | concentration | The concentrations. | Greater than 0. |
  | `y` | sequence of float | response | The readings. | As long as `x`; the end plateaus differ. |
  | `p` | list of float | curve units | Receives the guess. | The length that the curve needs. |

- **Result:** `None`. The guess is written into `p`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): the data has no curve, for example equal end plateaus. To correct it: check `y`.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4

xs = [0.05 * 2.0**k for k in range(12)]
ys = [optim.curve_value(C, P, x) for x in xs]
ws = [1.0] * 12
p = [0.0] * 4
optim.curve_start(C, xs, ys, p)
print(len(p))
```

Output:

```text
4
```

- **Method:** It takes the plateaus and the middle of the data.

### `curve_fit`

- **In plain words:** Fits a curve to readings with weights. Use it to find the parameters of a calibration.
- **Call:** `def curve_fit(curve: int, data: tuple[Sequence[float], Sequence[float], Sequence[float]], p: list[float], options: Options | None = None, *, single: bool = False) -> Minimum`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `data` | tuple of three sequences | see below | The tuple `(x, y, weights)`. Use weights of `1 / s^2`. | Same length; more readings than parameters. |
  | `p` | list of float | curve units | The start guess; receives the fit. | The length that the curve needs. |
  | `options` | `Options` or None | none | Settings from `options_default`. | Optional. |

- **Result:** `Minimum`. The cost (`value`), the stop reason and the counts. The fit is written into `p`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): a list has the wrong length. `IterationLimitError`: the fit did not end. To correct it: give a better start guess.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4

xs = [0.05 * 2.0**k for k in range(12)]
ys = [optim.curve_value(C, P, x) for x in xs]
ws = [1.0] * 12
p = [0.0] * 4
optim.curve_start(C, xs, ys, p)
m = optim.curve_fit(C, (xs, ys, ws), p)
print(f"{p[1]:.4f}")
print(m.value < 1e-12)
```

Output:

```text
1.3000
True
```

- **Method:** It runs a weighted Levenberg-Marquardt fit.

### `curve_covariance`

- **In plain words:** Gives the covariance matrix of the fitted parameters. Use it after `curve_fit`, to get the uncertainty.
- **Call:** `def curve_covariance(curve: int, data: tuple[Sequence[float], Sequence[float]], p: Sequence[float], cost: float, *, single: bool = False) -> list[float]`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `data` | tuple of two sequences | see below | The tuple `(x, weights)`. | More readings than parameters. |
  | `p` | sequence of float | curve units | The fitted parameters. | The length that the curve needs. |
  | `cost` | float | weighted squared residuals | The cost of the fit. | At least 0. |

- **Result:** `list[float]`. The matrix, row by row.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): there are not more readings than parameters, or a list has the wrong length. To correct it: add readings.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4

xs = [0.05 * 2.0**k for k in range(12)]
ys = [optim.curve_value(C, P, x) for x in xs]
ws = [1.0] * 12
xs2 = xs + xs
ys2 = ys + [y + 0.01 for y in ys]
ws2 = ws + ws
p = list(P)
cov = optim.curve_covariance(C, (xs2, ws2), p, 0.0012)
print(len(cov))
```

Output:

```text
16
```

- **Method:** It inverts the normal equations and scales them with the cost.

### `curve_value_u`

- **In plain words:** Gives the response at a concentration, and its standard uncertainty. Use it to show a curve with a band.
- **Call:** `def curve_value_u(curve: int, p: Sequence[float], cov: Sequence[float], x: float, *, single: bool = False) -> tuple[float, float]`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `p` | sequence of float | curve units | The fitted parameters. | The length that the curve needs. |
  | `cov` | sequence of float | curve units squared | The covariance, row by row. | As long as `p` squared. |
  | `x` | float | concentration | The concentration. | Greater than 0. |

- **Result:** `tuple[float, float]`. The response and its standard uncertainty.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): an argument is wrong. To correct it: check the lengths.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
cov = [0.0] * 16
cov[0] = 1e-4
r, u = optim.curve_value_u(C, P, cov, 1.5)
print(f"{r:.6f} {u:.6f}")
```

Output:

```text
2.124621 0.003414
```

- **Method:** It uses the first-order rule with the slopes of `curve_gradient`.

### `curve_inverse_batch`

- **In plain words:** Gives a concentration for each calibration response in a table.
- **Call:** `def curve_inverse_batch(curve: int, p: object, y: object, out: object) -> None`
- **Inputs:** `curve` is a code of `Curve`. `p` holds the shared curve parameters.
  `y` holds responses. Both accept one-dimensional buffers of native doubles.
  `out` is a writable contiguous buffer of doubles with the same length as `y`.
- **Result:** Returns `None` and writes each concentration into `out`, with the bits of `curve_inverse`.
- **Errors:** `TypeError` for an unsupported buffer. `InvalidInputError` for an unknown
  curve, invalid parameters, a response outside the inverse domain, or output length mismatch.
  Failed rows become NaN and later rows are evaluated; the error's `index` names the
  first failed row. A length error leaves `out` unchanged and has no row index.
  Empty input succeeds without checking the shared parameters.
- **Example:**

```python
from array import array
import pyrmathoptimsmall as optim

p = array("d", [2.0, 0.0])
y = array("d", [0.5, 1.0])
out = array("d", [0.0, 0.0])
optim.curve_inverse_batch(optim.Curve.MICHAELIS_MENTEN, p, y, out)
print([f"{v:.6f}" for v in out])
```

Output:

```text
['0.333333', '1.000000']
```

- **Method:** Calls `curve_inverse` separately for each response in double precision.

### `curve_inverse`

- **In plain words:** Gives the concentration for a reading. Use it to read a sample from the curve.
- **Call:** `def curve_inverse(curve: int, p: Sequence[float], y: float, *, single: bool = False) -> float`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `p` | sequence of float | curve units | The parameters. | The length that the curve needs. |
  | `y` | float | response | The reading. | Between the plateaus. |

- **Result:** `float`. The concentration.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `y` is on or outside a plateau. To correct it: use a reading between the plateaus.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
y = optim.curve_value(C, P, 1.5)
print(f"{optim.curve_inverse(C, P, y):.6f}")
```

Output:

```text
1.500000
```

- **Method:** It solves the formula for `x`.

### `curve_inverse_u`

- **In plain words:** Gives the concentration for a reading, and its standard uncertainty. Use it to report a sample with its error.
- **Call:** `def curve_inverse_u(curve: int, p: Sequence[float], cov: Sequence[float], reading: tuple[float, float], *, single: bool = False) -> tuple[float, float]`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `p` | sequence of float | curve units | The fitted parameters. | The length that the curve needs. |
  | `cov` | sequence of float | curve units squared | The covariance, row by row. | As long as `p` squared. |
  | `reading` | tuple of two floats | response | The tuple `(y, sigma_y)`. | `y` between the plateaus; `sigma_y` at least 0. |

- **Result:** `tuple[float, float]`. The concentration and its standard uncertainty.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `y` is on or outside a plateau. To correct it: use a reading between the plateaus.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
cov = [0.0] * 16
y = optim.curve_value(C, P, 1.5)
x, u = optim.curve_inverse_u(C, P, cov, (y, 0.01))
print(f"{x:.6f}")
print(u > 0.0)
```

Output:

```text
1.500000
True
```

- **Method:** It combines the error of the reading with the error of the parameters.

### `curve_half_response`

- **In plain words:** Gives the concentration at half the response. Use it to report an EC50 or an IC50.
- **Call:** `def curve_half_response(curve: int, p: Sequence[float], *, single: bool = False) -> float`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `p` | sequence of float | curve units | The parameters. | The length that the curve needs. |

- **Result:** `float`. The concentration at half response.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `curve` is unknown or `p` has the wrong length. To correct it: check the arguments.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
print(f"{optim.curve_half_response(C, P):.6f}")
```

Output:

```text
0.904837
```

- **Method:** For `Logistic4` it is `c`. For `Logistic5` it is moved by the shape `g`.

### `curve_half_response_u`

- **In plain words:** Gives the concentration at half the response, and its standard uncertainty. Use it to report an EC50 with its error.
- **Call:** `def curve_half_response_u(curve: int, p: Sequence[float], cov: Sequence[float], *, single: bool = False) -> tuple[float, float]`
  The keyword `single=True` uses 32-bit numbers. The default is 64-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | int (`Curve`) | code | The curve. | A code of `Curve`. |
  | `p` | sequence of float | curve units | The fitted parameters. | The length that the curve needs. |
  | `cov` | sequence of float | curve units squared | The covariance, row by row. | As long as `p` squared. |

- **Result:** `tuple[float, float]`. The concentration and its standard uncertainty.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): an argument is wrong. To correct it: check the lengths.

- **Example:**

```python
import pyrmathoptimsmall as optim

P = [0.05, 1.3, -0.1, 3.2]
C = optim.Curve.LOGISTIC4
cov = [0.0] * 16
cov[8] = 1e-4
h, u = optim.curve_half_response_u(C, P, cov)
print(f"{h:.6f}")
print(u > 0.0)
```

Output:

```text
0.904837
False
```

- **Method:** It uses the first-order rule.

## Least squares with limits

These functions take a matrix as a list of rows or as a NumPy 2-D array. They return the unknowns and the residual norm.

### `nnls`

- **In plain words:** Finds the unknowns `x`, none below 0, that fit `a x = b` best in the least-squares sense. The call is like `scipy.optimize.nnls`: change one import line.
- **Call:** `def nnls(a: object, b: object) -> tuple[object, float]`
  The `_f32` form is `nnls_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | ``a`` | 2-D array or list of rows | units of `b` per unknown | The matrix, `m` rows and `n` columns. NumPy arrays work. The C library gets it row by row. | `n` from 1 to 64; `m` at least 1; finite. |
  | ``b`` | sequence of float | data units | The `m` measured values. | Finite. |

- **Result:** `(x, residual_norm)`. `x` has `n` numbers (a NumPy array when `b` is one). `residual_norm` is the length of `b - a x`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n` is 0 or more than 64, `a` has rows of different lengths, or a number is not finite. To correct it: fix the named input.

- **Example:**

```python
import pyrmathoptimsmall as optim

x, rnorm = optim.nnls([[1.0, 0.0], [0.0, 1.0]], [1.0, -1.0])
print(x, rnorm)
```

Output:

```text
[1.0, 0.0] 1.0
```

- **Method:** It finds the best fit with every unknown at least 0, by an active-set method. It does not use a library.

### `nnls_weighted`

- **In plain words:** The same as `nnls`, when each measurement has its own error `sigma`. Each row is divided by its `sigma` first.
- **Call:** `def nnls_weighted(a: object, b: object, sigma: object) -> tuple[object, float]`
  The `_f32` form is `nnls_weighted_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | ``a`` | 2-D array or list of rows | units of `b` per unknown | The matrix, `m` rows and `n` columns. NumPy arrays work. The C library gets it row by row. | `n` from 1 to 64; `m` at least 1; finite. |
  | ``b`` | sequence of float | data units | The `m` measured values. | Finite. |
  | ``sigma`` | sequence of float | data units | The error of each of the `m` measurements. | Above 0 and finite. |

- **Result:** `(x, residual_norm)` for the scaled problem.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `sigma` is 0 or less, or any size is wrong. To correct it: fix the named input.

- **Example:**

```python
import pyrmathoptimsmall as optim

x, rnorm = optim.nnls_weighted([[1.0], [1.0]], [1.0, 3.0], [1.0, 1.0])
print(x, round(rnorm, 6))
```

Output:

```text
[2.0] 1.414214
```

- **Method:** It finds the best fit with every unknown at least 0, by an active-set method. It does not use a library.

### `bounded_least_squares`

- **In plain words:** Finds the unknowns that fit `a x = b` best, each between its own lower and upper bound.
- **Call:** `def bounded_least_squares(a: object, b: object, lower: object, upper: object) -> tuple[object, float]`
  The `_f32` form is `bounded_least_squares_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | ``a`` | 2-D array or list of rows | units of `b` per unknown | The matrix, `m` rows and `n` columns. NumPy arrays work. The C library gets it row by row. | `n` from 1 to 64; `m` at least 1; finite. |
  | ``b`` | sequence of float | data units | The `m` measured values. | Finite. |
  | ``lower`` | sequence of float | unknown units | The lower bound of each unknown. | Not above `upper`. |
  | ``upper`` | sequence of float | unknown units | The upper bound of each unknown. | A bound may be infinite. |

- **Result:** `(x, residual_norm)`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): a bound is not valid (lower above upper) or any size is wrong. To correct it: fix the named input.

- **Example:**

```python
import pyrmathoptimsmall as optim

x, rnorm = optim.bounded_least_squares([[1.0], [1.0]], [4.0, 4.0], [0.0], [3.0])
print(x, round(rnorm, 6))
```

Output:

```text
[3.0] 1.414214
```

- **Method:** It moves the unknowns to their bounds and releases them in turn, as in `nnls`.

### `nnls_covariance`

- **In plain words:** Gives the covariance of the free unknowns of an `nnls` fit. An unknown at 0 gets a row and column of zeros.
- **Call:** `def nnls_covariance(a: object, x: object, residual_norm: float) -> object`
  The `_f32` form is `nnls_covariance_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | ``a`` | 2-D array or list of rows | units of `b` per unknown | The matrix, `m` rows and `n` columns. NumPy arrays work. The C library gets it row by row. | `n` from 1 to 64; `m` at least 1; finite. |
  | ``x`` | sequence of float | unknown units | The result of `nnls`. | Each at least 0. |
  | ``residual_norm`` | float | data units | The residual norm from the fit. | Finite and at least 0. |

- **Result:** The `n` by `n` covariance, a list of rows (a NumPy array when `a` is one).
- **Errors:**

  - `InvalidInputError` (also `ValueError`): the sizes do not agree or the free columns are dependent. To correct it: fix the named input.

- **Example:**

```python
import pyrmathoptimsmall as optim

cov = optim.nnls_covariance([[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]], [1.0, 0.0], 2.0)
print([[round(v, 6) for v in row] for row in cov])
```

Output:

```text
[[1.0, 0.0], [0.0, 0.0]]
```

- **Method:** It inverts the normal matrix of the free columns and scales it by the residual variance. Near a bound the true spread is cut off; use a Monte Carlo run for that case.

### `nnls_with_sum_constraint`

- **In plain words:** The same as `nnls`, with the sum of the unknowns held at `total`.
- **Call:** `def nnls_with_sum_constraint(a: object, b: object, total: float) -> tuple[object, float]`
  The `_f32` form is `nnls_with_sum_constraint_f32`. It has the same arguments and calculates in 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | ``a`` | 2-D array or list of rows | units of `b` per unknown | The matrix, `m` rows and `n` columns. NumPy arrays work. The C library gets it row by row. | `n` from 1 to 64; `m` at least 1; finite. |
  | ``b`` | sequence of float | data units | The `m` measured values. | Finite. |
  | ``total`` | float | unknown units | The wanted sum of the unknowns. | Finite. |

- **Result:** `(x, residual_norm)`. The sum holds to 1e-6 relative.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `total` is not finite or any size is wrong. To correct it: fix the named input.

- **Example:**

```python
import pyrmathoptimsmall as optim

x, rnorm = optim.nnls_with_sum_constraint(
    [[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]], [0.9, 0.5, 1.2], 1.0
)
print(round(sum(x), 4))
```

Output:

```text
1.0
```

- **Method:** It adds a heavily weighted row of ones for the sum.

### `nnls_work_len`

- **In plain words:** Gives the work length that the C call needs.
- **Call:** `def nnls_work_len(m: int, n: int) -> int`
  The `_f32` form is not needed: the length counts numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | int | count | The number of rows. | At least 1. |
  | `n` | int | count | The number of unknowns. | 1 to 64. |

- **Result:** `m n + 2 m + 4 n`.
- **Errors:**

  - None.

- **Example:**

```python
import pyrmathoptimsmall as optim

print(optim.nnls_work_len(3, 2))
```

Output:

```text
20
```

- **Method:** It is a sum of products.

## Errors

A failure raises a subclass of `OptimSmallError`. Each class below also has a built-in base class:

- `InvalidInputError` (also `ValueError`): an input is not valid.
- `NonFiniteValueError` (also `ArithmeticError`): a value is infinity or not a number.
- `IterationLimitError` (also `ArithmeticError`): the search reached a limit.
- `NotPositiveDefiniteError` (also `ArithmeticError`): a matrix is not positive definite.
- `NullPointerError` (also `ValueError`) and `PanicError` (also `RuntimeError`): internal failures that you should not see.
- `UnknownError` (also `RuntimeError`): any other failure.
- `LibraryNotFoundError` (also `OSError`): the package cannot find its compiled library when you import it.

Each error has these attributes: `status`, `kind`, `kind_name`, `name`, `reason` and `position`. It can also have `expected`, `found`, `index`, `expected_value` and `found_value`. An attribute that does not apply is `None`, not zero.

```python
import pyrmathoptimsmall as optim

try:
    optim.brent_min(lambda x: x * x, 1.0, 1.0)
except optim.InvalidInputError as error:
    print(error.kind_name)
    print(error.name)
    print(error.position)
    print(isinstance(error, ValueError))
```

Output:

```text
invalid_input
b
3
True
```

## Number types

- A function without a suffix calculates in 64-bit floats (`f64`). A function with the `_f32` suffix calculates in 32-bit floats (`f32`).
- Both forms return Python floats. A 32-bit value becomes a Python float exactly.
- Give input arrays as sequences of floats. Give output arrays and work space as lists. The function changes these lists.
- Matrices are stored row by row in one list.
- A function that you pass gets its point as a tuple of floats. A function that writes results gets a list to fill.

A function that takes a real number looks at the type of the number you give it.

- **Plain form:** all real arguments are `float`. The result has the same bits as before.
- **Ratio form:** an `int` or a `fractions.Fraction` is in the call and no `float`. The library gets the exact ratio and rounds once.
- **Integer with a float:** the call uses the plain form. An `int` that a `float` cannot hold (more than 2**53) is an error.
- **`f32` form:** `numpy.float32` in all real arguments. Python does not import numpy for this; it looks only when you have imported it. The `_f32` names work too, for example `brent_min_f32`.
- A `bool` is refused with `TypeError`. A ratio with a denominator of 0 is an error. A value above the range of `f32` is an error in the `f32` form.

```python
from fractions import Fraction
import pyrmathoptimsmall as optim


def curve(x):
    return (x - 2.0) * (x - 2.0)


print(round(optim.brent_min(curve, 0.0, 5.0).x, 6))  # plain form
print(round(optim.brent_min(curve, Fraction(1, 3), 5).x, 6))  # ratio form
print(round(optim.brent_min(curve, 0, 5).x, 6))  # integer form
print(round(optim.brent_min_f32(curve, 0.0, 5.0).x, 3))  # f32 form
```

Output:

```text
2.0
2.0
2.0
2.0
```

These functions have the ratio and integer forms: `bracket_min`, `brent_min`, `golden` and `derivative_richardson`. The other functions take lists, structures or arrays, or have no exact formula, and so have only the plain and `_f32` forms. `jacobian_fd` has a rounded ratio form in the list of number forms, but it is not in the C library (its input is a list), so it has none here.

## Accuracy

The test suite has 1,014 cases: 545 for 64-bit numbers and 469 for 32-bit numbers. 120 of them are cases that must give an error.
Each case compares the Rust result with a reference value. The reference values come from mpmath, a Python library that calculates with 70 digits.
The Python tests give the same results, bit for bit, as the Rust library.
The largest error is 1.979 times the rounding step of the number type, scaled by the size of the result. That is the worst of all cases, for `brent_min` in 64-bit numbers.
See the [validation report](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only changes that a Python user can see.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-13)

- First release of `pyrmathoptimsmall` on PyPI.
- It works with 64-bit and 32-bit numbers.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-optim-small/issues). For the inner workings (how the package finds its library, and the Rust core), read the [Python guide](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/python.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
