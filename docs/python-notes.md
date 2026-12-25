# pyrmathoptimsmall: notes for Python users

## Number types

You can give `float` or `int` values.
A function without a suffix calculates in f64.
A function with the `_f32` suffix, for example `brent_min_f32`, calculates in f32.
Both forms return Python `float` values.

```python
import pyrmathoptimsmall as optim

print(optim.cholesky_logdet([2, 0, 0, 3], 2))
print(optim.cholesky_logdet_f32([2, 0, 0, 3], 2))
```

## Results go into your lists

The vector minimizers and Levenberg-Marquardt write the best point into `x`.
The `Minimum` record has no `x` field.
Give a `list` for each argument that receives a result.
A tuple stays unchanged, and you get no error.

```python
import pyrmathoptimsmall as optim

x = [0.0, 0.0]
work = [0.0] * optim.nelder_mead_work_len(2)
result = optim.nelder_mead(lambda p: (p[0] - 2) ** 2 + (p[1] + 1) ** 2, x, None, work)
print(x, result.value, result.stop.name)
```

## Buffers such as array and memoryview

Inputs can be sequences such as a list, a tuple or an `array.array`.
The Cholesky and covariance functions of the pyo3 module also write into a writable buffer.
The item type of that buffer must match: `d` for f64 and `f` for f32.
The minimizers and derivative functions write results only into a list.
They leave an `array.array` unchanged, without an error.
Matrices are flat and row-major.

```python
import pyrmathoptimsmall as optim

matrix = [4.0, 2.0, 2.0, 3.0]
optim.cholesky_factor(matrix, 2)
print(matrix)
```

## Callbacks

A scalar function receives a `float`.
A vector function receives a `tuple` of floats.
A residual or Jacobian function receives the tuple and a list `out`, which it must fill.
An exception from a callback comes out of the call as the same object.
Always return a value from an objective function, because `None` counts as `0.0`.

## NaN and infinity

A NaN or infinite input raises `InvalidInputError` where the function needs a finite value.
During a search, a NaN or infinite function value counts as positive infinity.
A non-finite value at the start raises `NonFiniteValueError`.

```python
import math

import pyrmathoptimsmall as optim

try:
    optim.brent_min(lambda x: x * x, math.nan, 1.0)
except optim.InvalidInputError as error:
    print(error.name, error.reason)
```

## Exceptions

A native failure raises a subclass of `OptimSmallError`.
The low byte of `error.status` is the C status kind, which is also `error.kind`.

| Kind | Rust error | Python class | Also a subclass of |
|---|---|---|---|
| 1 | `InvalidInput` | `InvalidInputError` | `ValueError` |
| 2 | `NonFiniteValue` | `NonFiniteValueError` | `ArithmeticError` |
| 3 | `IterationLimit` | `IterationLimitError` | `ArithmeticError` |
| 4 | `NotPositiveDefinite` | `NotPositiveDefiniteError` | `ArithmeticError` |
| 5 | none (C null pointer) | `NullPointerError` | `ValueError` |
| 6 | none (panic) | `PanicError` | `RuntimeError` |
| 7 | other | `UnknownError` | `RuntimeError` |

When a minimizer reaches a limit, your list `x` still receives the best point.

```python
import dataclasses

import pyrmathoptimsmall as optim

options = dataclasses.replace(optim.options_default(), max_iter=3)
x = [0.0, 0.0]
work = [0.0] * optim.nelder_mead_work_len(2)
try:
    optim.nelder_mead(lambda p: (p[0] - 2) ** 2 + (p[1] + 1) ** 2, x, options, work)
except optim.IterationLimitError:
    print("best point so far:", x)
```

## Keyword arguments and defaults

You can give each argument by position or by name.
Only `golden`, `brent_min` and `bracket_min` have a default: `options=None`.
The minimizers for vectors and least squares need the `options` argument.
Give `None` there to use the default options.
`Options` is immutable, so use `dataclasses.replace` to change a field.

## Threads and the GIL

The pyo3 functions release the GIL while the Rust code runs.
The `ctypes` layer releases the GIL during a C call and takes it again for each Python callback.
The C library keeps no state between calls.

## pyo3 module and ctypes layer

The package uses a function from the pyo3 module when the module has it.
The pyo3 module has the Cholesky, covariance and work length functions.
All other functions use the `ctypes` layer, which calls the C library.
Without the pyo3 module, the `ctypes` layer gives all functions.
The package always needs the C library at import time.
This code shows which layer a function uses:

```python
import inspect

import pyrmathoptimsmall as optim

print(inspect.isbuiltin(optim.cholesky_factor))  # True: pyo3 module
print(inspect.isbuiltin(optim.brent_min))  # False: ctypes layer
```

## Differences from the Rust API

- The f32 forms have the `_f32` suffix. The Rust functions are generic over the float type.
- `Scalar` has the fields `lo` and `hi`. The Rust record has one `bracket` tuple.
- `Stop` is an `IntEnum` with one more member, `UNKNOWN`.
- Errors are exceptions, not `Result` values.
- The robust loss is an integer: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan.
- `__version__` gives the version of the Rust crate.

## Same bits as Rust

The tests compare the bits of the Python results with the Rust core results.

## Source package and free-threaded Python

The source package is made with `maturin sdist` and holds the Rust sources of the library, `capi/` and `python/pyo3/`, so a platform with Rust can build it; the pyo3 module file then holds the C functions (the list is `python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads that file when it finds no other C library. The free-threaded wheel is built with `--no-default-features --features free-threaded`, which turns off abi3 and declares the module with `gil_used = false`, so Python 3.14t keeps the GIL off. The workflow `wheels.yml` builds both in the jobs `sdist` and `freethreaded`; their artifacts start with `extra-`, so the publish job does not take them.
