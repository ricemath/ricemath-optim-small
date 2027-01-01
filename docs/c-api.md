# ricemath_optimsmall, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it. They use it when they must tune a design or fit a model to measurements.
Example: you measure how fast a cup of tea cools, at ten times. You want the cooling rate that matches your ten readings best. You give the library a rule that shows how far a guess is from the readings. The library returns the best rate and tells you how sure it is.
The library is small. It does not use extra memory by itself, so it also runs on small devices.

This page is for the C library of `ricemath-optim-small`. It is a thin C layer over the Rust crate. It has no formula of its own. It gives a static library and a shared library, and one header file, `ricemath_optimsmall.h`. The header also works in C++, because it has `extern "C"` guards.

## Install

The C library is in this repository only. It is in no package registry. Build it from a checkout. You need a Rust toolchain (`cargo`) and a C99 compiler.

```sh
cargo build --release -p ricemath-optim-small-capi
```

This command makes `target/release/libricemath_optim_small_capi.a` (static) and the shared library in the same folder.

The shared library names itself as `libricemath_optim_small_capi.so` (Linux) or `@rpath/libricemath_optim_small_capi.dylib` (macOS), so a program finds it through an rpath or a standard folder, not through the build folder. Use `-Wl,-rpath,<folder>` or copy the file into a folder that the loader searches.

- Supported: C99 compilers on Linux. The same build also makes a `no_std` static library for small devices (see Technical notes).
- The header is `capi/include/ricemath_optimsmall.h`. Use the include line `#include "ricemath_optimsmall.h"`.

Link a program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link it with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_optim_small_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

This program finds the lowest point of the curve (x - 1)^2 + 2 between -4 and 5.

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double curve(double x, void *ctx) {
    (void)ctx;
    return (x - 1) * (x - 1) + 2;
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_scalar r;
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_brent_min(curve, NULL, -4, 5, &options, &r, NULL);
    printf("status %d x %.6f value %.6f\n", (int)status, r.x, r.value);
    return status;
}
```

```text
status 0 x 1.000000 value 2.000000
```

This program shows an error. The matrix is not positive definite, so the factorization fails. The `detail` struct tells which column failed.

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    double a[4] = {1, 2, 2, 1};
    rm_optimsmall_error_detail detail;
    int32_t status = rm_optimsmall_cholesky_factor(a, 4, 2, &detail);
    printf("status %d kind %s column %llu\n", (int)status, rm_optimsmall_error_kind_name(status),
           (unsigned long long)detail.index);
    return 0;
}
```

```text
status 4 kind not_positive_definite column 1
```

## Number types

The plain functions take `double`. Each function that takes real numbers and a callback has two more forms.
`rm_optimsmall_NAME_f32` takes and gives `float`. `rm_optimsmall_NAME_ratio` takes the struct
`rm_ratio { int64_t num; int64_t den; }` for each real input. `rm_optimsmall_NAME_i64` takes an `int64_t`
for each real input. The `_i64` form is necessary because C changes an `int64_t` to `double` with no
message, also above 2^53, and the number is then wrong. An `int32_t` goes into `_i64` with no loss.

These forms give the result of the plain function, rounded. A ratio with a denominator of 0, or an integer
(or a numerator or denominator) above 2^53, is an error with status `1 + 256 * (position + 1)`; the
position is the place of the argument, and the detail names it. The forms come from `docs/number-forms.tsv`
and are written by `tools/gen_capi_forms.py`.

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double square(double x, void *ctx) { (void)ctx; return x * x; }

int main(void) {
    double d = 0.0;
    uint32_t n = 0;
    rm_ratio three = {3, 1};
    int64_t big = 9007199254740993; /* 2^53 + 1 */
    int32_t s = rm_optimsmall_derivative_richardson_i64(square, NULL, 2, &d, &n, NULL);
    printf("i64: status %d, slope %.3f\n", (int)s, d);
    s = rm_optimsmall_derivative_richardson_ratio(square, NULL, three, &d, &n, NULL);
    printf("ratio: status %d, slope %.3f\n", (int)s, d);
    s = rm_optimsmall_derivative_richardson_i64(square, NULL, big, &d, &n, NULL);
    printf("2^53 + 1: status %d\n", (int)s);
    return 0;
}
```

```text
i64: status 0, slope 4.000
ratio: status 0, slope 6.000
2^53 + 1: status 769
```

The forms `_ratio` and `_i64` exist for `bracket_min`, `golden`, `brent_min` and
`derivative_richardson`. The function `rm_optimsmall_jacobian_fd` has no number form here: its real inputs are arrays,
and a converted copy would need an allocation by the library. The functions with no callback and the
functions with a list, a structure or an array as input keep the plain form and `_f32` only.

## Functions

Each function name has the prefix `rm_optimsmall_`. A function with the suffix `_f32` uses `float` instead of `double`. The three work-length functions have one form for both precisions.

- Arguments follow the order of the Rust function. The context pointer `ctx` follows the callbacks. Each slice is a pointer and then its length `<name>_len`. Then come `out` (or `out_evaluations`) and `detail`.
- Every function that can fail returns an `int32_t` status. 0 is success. `detail` is the last argument. It may be NULL.
- Lengths are `size_t` counts of elements, not bytes. Counts in results are `uint32_t`.
- Memory: the caller owns all memory. The library allocates nothing. It keeps no pointer after the call. Strings from `rm_optimsmall_error_kind_name` and `rm_optimsmall_version` are static: do not free them.
- NULL: `ctx` and `detail` may be NULL. Every other pointer must not be NULL, also a slice of length 0. A NULL gives status kind 5.
- The caller must give valid, aligned, writable memory for the stated lengths. Output slices and structs must not overlap each other or `detail`. The library does not check this.

Callbacks:

| Type | Contract |
|---|---|
| `rm_optimsmall_fn1` | `double f(double x, void *ctx)`: returns the objective at `x`. |
| `rm_optimsmall_fn_n` | `double f(const double *x, size_t n, void *ctx)`: returns the objective at the `n` values of `x`. |
| `rm_optimsmall_fn_vec` | `void f(const double *x, size_t n, double *out, size_t out_len, void *ctx)`: fills every element of `out[0..out_len]` with residuals, or with a Jacobian in row-major order (`m * n` entries). |

Each type has an `_f32` form. A callback runs on the calling thread. It must not unwind, throw across the boundary, or keep the pointers. `ctx` is passed unchanged.

Options. Make the `rm_optimsmall_options` struct with `rm_optimsmall_options_default(&options, detail)`, and then change a field.

| Field | Type | Default | Meaning and limits |
|---|---|---|---|
| `xtol_abs` | `double` | square root of epsilon | Stop when the step is smaller than this, in the units of the input. At least 0, finite. |
| `xtol_rel` | `double` | square root of epsilon | Same, relative to the input. No unit. |
| `ftol_abs` | `double` | epsilon | Stop when the objective changes less than this, in the units of the objective. |
| `ftol_rel` | `double` | epsilon | Same, relative. No unit. |
| `gtol` | `double` | 0 | Stop when the gradient is smaller than this. |
| `max_iter` | `uint32_t` | 10000 | Number of rounds. At least 1. |
| `max_evals` | `uint32_t` | 100000 | Number of calls of your rule. At least 1. |

The cost of a least-squares fit is half the sum of the squared residuals. Matrices are row-major.

The index below links to the sections. Each section has the declaration in `Call`.

- [`bracket_min`](#bracket_min)
- [`golden`](#golden)
- [`brent_min`](#brent_min)
- [`nelder_mead`](#nelder_mead)
- [`nelder_mead_work_len`](#nelder_mead_work_len)
- [`powell`](#powell)
- [`powell_work_len`](#powell_work_len)
- [`bfgs`](#bfgs)
- [`bfgs_work_len`](#bfgs_work_len)
- [`bfgs_fd`](#bfgs_fd)
- [`bfgs_fd_work_len`](#bfgs_fd_work_len)
- [`lbfgs`](#lbfgs)
- [`lbfgs_work_len`](#lbfgs_work_len)
- [`levenberg_marquardt`](#levenberg_marquardt)
- [`levenberg_marquardt_fd`](#levenberg_marquardt_fd)
- [`lm_work_len`](#lm_work_len)
- [`covariance`](#covariance)
- [`gradient_fd`](#gradient_fd)
- [`jacobian_fd`](#jacobian_fd)
- [`cholesky_factor`](#cholesky_factor)
- [`cholesky_solve`](#cholesky_solve)

These functions work in the same way as the ones above. Their declarations are in the header. `n = x_len` for the functions with a slice `x`.

| Function | Arguments before `detail` | Purpose |
|---|---|---|
| `nelder_mead_bounded`, `powell_bounded` | `f, ctx, x, lower, upper, options, work, out` | Minimize without slopes, inside bounds. |
| `levenberg_marquardt_weighted` | `residual, jacobian, ctx, weights, x, m, options, work, out` | Fit weighted least squares. |
| `levenberg_marquardt_robust` | `residual, jacobian, ctx, loss, f_scale, x, m, options, work, out` | Fit with a robust loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan. |
| `lm_robust_work_len` | `m, n` | Work length of the robust fit. |
| `covariance_unscaled` | `jac, m, n, cov, work` | Covariance with unit cost. Work `n*n + n`. |
| `standard_errors`, `correlation` | `cov, n, se` or `corr` | Standard errors or the correlation matrix. |
| `gradient_richardson`, `derivative_richardson`, `hessian_fd` | `f, ctx, x, out, out_evaluations` | Better slopes by Richardson extrapolation, and the Hessian. |
| `cholesky_logdet`, `cholesky_inverse`, `cholesky_rank1_update` | `l, n, out` or `v` | Log determinant, inverse and update from the factor. |
| `error_kind`, `error_kind_name`, `version` | `status` or none | Read a status, and the library version. |

### `bracket_min`

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

- **Call:** `int32_t rm_optimsmall_bracket_min(rm_optimsmall_fn1 f, void * ctx, double a, double b, const rm_optimsmall_options * options, rm_optimsmall_bracket * out, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_optimsmall_fn1` | your units | Your rule. | Not NULL. Must return a finite number at the start points. |
| `ctx` | `void *` | none | Passed to `f` unchanged. | May be NULL. |
| `a` | `double` | your units | First start point. | Finite. Not equal to `b`. |
| `b` | `double` | your units | Second start point. | Finite. Not equal to `a`. |
| `options` | `const rm_optimsmall_options *` | see Options | The search settings. | Not NULL. |
| `out` | `rm_optimsmall_bracket *` | none | The result. | Not NULL. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes `out`: three points `a`, `b`, `c` (your units), their values `fa`, `fb`, `fc` and `evaluations`. The value `fb` is not above `fa` and `fc`.
- **Errors:**
  - Kind 1 `invalid_input`: `a` or `b` is not finite, `a` equals `b`, or an option is not valid. `detail.field` names it. Correct that argument.
  - Kind 2 `non_finite_value`: `f(a)` is not finite. Make the rule return a finite number.
  - Kind 3 `iteration_limit`: the search used all `max_evals` calls. `out->b`, `out->fb` and `out->evaluations` hold the best point; the other fields are NaN. Raise the limit.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double curve(double x, void *ctx) {
    (void)ctx;
    return (x - 1) * (x - 1) + 2;
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_bracket r;
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_bracket_min(curve, NULL, 5, 4, &options, &r, NULL);
    printf("%d %.6f %.6f %.6f %u\n", (int)status, r.a, r.b, r.c, (unsigned)r.evaluations);
    return 0;
}
```

```text
0 2.381966 -0.236068 -4.472136 5
```

- **Method:** It walks downhill with steps that grow by the golden ratio, until the curve goes up again.
- **Single precision:** `rm_optimsmall_bracket_min_f32` takes `float` and `rm_optimsmall_bracket_f32`.

### `golden`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

- **Call:** `int32_t rm_optimsmall_golden(rm_optimsmall_fn1 f, void * ctx, double a, double b, const rm_optimsmall_options * options, rm_optimsmall_scalar * out, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_optimsmall_fn1` | your units | Your rule. | Not NULL. |
| `ctx` | `void *` | none | Passed to `f` unchanged. | May be NULL. |
| `a` | `double` | your units | First limit of the interval. | Finite. Not equal to `b`. |
| `b` | `double` | your units | Second limit of the interval. | Finite. Not equal to `a`. |
| `options` | `const rm_optimsmall_options *` | see Options | The search settings. | Not NULL. |
| `out` | `rm_optimsmall_scalar *` | none | The result. | Not NULL. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes `out`: `x` (the best input), `value` (the function value at `x`), `lo` and `hi` (the last interval), `iterations`, `evaluations` (counts) and `stop` (reason code, see Errors).
- **Errors:**
  - Kind 1 `invalid_input`: `a` or `b` is not finite, `a` equals `b`, or an option is not valid. `detail.field` names it. Correct that argument.
  - Kind 2 `non_finite_value`: both first values are not finite. Make the rule return a finite number.
  - Kind 3 `iteration_limit`: the search reached `max_iter` or `max_evals`. `out` holds the best `x`, `value` and counts; `lo` and `hi` are NaN and `stop` is 4. Raise the limit or loosen a tolerance.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double curve(double x, void *ctx) {
    (void)ctx;
    return (x - 1) * (x - 1) + 2;
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_scalar r;
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_golden(curve, NULL, -4, 5, &options, &r, NULL);
    printf("%d %.6f %.6f %d\n", (int)status, r.x, r.value, (int)r.stop);
    return 0;
}
```

```text
0 1.000000 2.000000 0
```

- **Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.
- **Single precision:** `rm_optimsmall_golden_f32` takes `float` and `rm_optimsmall_scalar_f32`.

### `brent_min`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

- **Call:** `int32_t rm_optimsmall_brent_min(rm_optimsmall_fn1 f, void * ctx, double a, double b, const rm_optimsmall_options * options, rm_optimsmall_scalar * out, rm_optimsmall_error_detail * detail);`
- **Inputs:** The same as `golden`: `f`, `ctx`, `a` and `b` (your units, finite, `a` not equal to `b`), `options` (not NULL), `out` (not NULL) and `detail` (may be NULL).
- **Result:** The same `rm_optimsmall_scalar` as `golden`.
- **Errors:**
  - Kind 1 `invalid_input`: `a` or `b` is not finite, `a` equals `b`, or an option is not valid. Correct that argument.
  - Kind 2 `non_finite_value`: the rule gave a value that is not finite. Make the rule return a finite number.
  - Kind 3 `iteration_limit`: the search reached `max_iter` or `max_evals`. `out` holds the best result. Raise the limit or loosen a tolerance.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double curve(double x, void *ctx) {
    (void)ctx;
    return (x - 1) * (x - 1) + 2;
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_scalar r;
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_brent_min(curve, NULL, -4, 5, &options, &r, NULL);
    printf("%d %.6f %.6f %u\n", (int)status, r.x, r.value, (unsigned)r.evaluations);
    return 0;
}
```

```text
0 1.000000 2.000000 6
```

- **Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.
- **Single precision:** `rm_optimsmall_brent_min_f32` takes `float` and `rm_optimsmall_scalar_f32`.

### `nelder_mead`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

- **Call:** `int32_t rm_optimsmall_nelder_mead(rm_optimsmall_fn_n f, void * ctx, double * x, size_t x_len, const rm_optimsmall_options * options, double * work, size_t work_len, rm_optimsmall_minimum * out, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_optimsmall_fn_n` | your units | Your rule of `n` inputs. | Not NULL. |
| `ctx` | `void *` | none | Passed to `f` unchanged. | May be NULL. |
| `x` | `double *` | your units | The start point. The best point is written back to it. | Not NULL. `x_len` = `n` at least 1. Finite values. |
| `x_len` | `size_t` | elements | Number of inputs. | At least 1. |
| `options` | `const rm_optimsmall_options *` | see Options | The search settings. | Not NULL. |
| `work` | `double *` | none | Spare numbers. | Not NULL. `work_len` at least `nelder_mead_work_len(n)`. |
| `work_len` | `size_t` | elements | Length of `work`. | See above. |
| `out` | `rm_optimsmall_minimum *` | none | The result. | Not NULL. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes `out`: `value` (the lowest value), `iterations`, `evaluations`, `jacobians` (0 here) and `stop`. The best point is in `x`.
- **Errors:**
  - Kind 1 `invalid_input`: `x` is empty or not finite, `work` is too short, or an option is not valid. `detail.field` names it. Correct that argument.
  - Kind 2 `non_finite_value`: your rule gave a value that is not finite at the start point. Make it return a finite number.
  - Kind 3 `iteration_limit`: the search used all its rounds or calls. `x` and `out` hold the best result (`jacobians` is `UINT32_MAX`, `stop` is 4). Raise the limit.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double rosenbrock(const double *x, size_t n, void *ctx) {
    (void)n;
    (void)ctx;
    double a = x[1] - x[0] * x[0];
    double b = 1 - x[0];
    return 100 * a * a + b * b;
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double x[2] = {-1.2, 1};
    double work[15];
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_nelder_mead(rosenbrock, NULL, x, 2, &options, work, 15, &r, NULL);
    printf("%d %.4f %.4f %.3e %u\n", (int)status, x[0], x[1], r.value, (unsigned)r.evaluations);
    return 0;
}
```

```text
0 1.0000 1.0000 6.117e-18 276
```

- **Method:** It moves a small shape of n+1 points (a simplex) downhill by reflection, expansion, contraction and shrink.
- **Single precision:** `rm_optimsmall_nelder_mead_f32` takes `float` and `rm_optimsmall_minimum_f32`.

### `nelder_mead_work_len`

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

- **Call:** `size_t rm_optimsmall_nelder_mead_work_len(size_t n);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | elements | Number of inputs. | Small enough that the arithmetic fits `size_t`. No check. |

- **Result:** `size_t`, in elements of the precision you use: `(n + 1)n + (n + 1) + 3n`. It is the same for `double` and `float`.
- **Errors:** None. The function has no status and no `detail`.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    printf("%zu\n", rm_optimsmall_nelder_mead_work_len(2));
    return 0;
}
```

```text
15
```

- **Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.

### `powell`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

- **Call:** `int32_t rm_optimsmall_powell(rm_optimsmall_fn_n f, void * ctx, double * x, size_t x_len, const rm_optimsmall_options * options, double * work, size_t work_len, rm_optimsmall_minimum * out, rm_optimsmall_error_detail * detail);`
- **Inputs:** The same as `nelder_mead`. `work_len` must be at least `powell_work_len(n)`.
- **Result:** The same `rm_optimsmall_minimum`. The best point is in `x`.
- **Errors:**
  - Kind 1 `invalid_input`: `x` is empty or not finite, `work` is too short, or an option is not valid. Correct that argument.
  - Kind 2 `non_finite_value`: your rule gave a value that is not finite at the start point. Make it return a finite number.
  - Kind 3 `iteration_limit`: the search used all its rounds or calls. `x` and `out` hold the best result. Raise the limit.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double rosenbrock(const double *x, size_t n, void *ctx) {
    (void)n;
    (void)ctx;
    double a = x[1] - x[0] * x[0];
    double b = 1 - x[0];
    return 100 * a * a + b * b;
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double x[2] = {-1.2, 1};
    double work[10];
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_powell(rosenbrock, NULL, x, 2, &options, work, 10, &r, NULL);
    printf("%d %.4f %.4f %.3e %u\n", (int)status, x[0], x[1], r.value, (unsigned)r.evaluations);
    return 0;
}
```

```text
0 1.0000 1.0000 6.342e-24 533
```

- **Method:** It searches for the lowest point along one direction at a time, and then replaces a direction by the net move.
- **Single precision:** `rm_optimsmall_powell_f32` takes `float` and `rm_optimsmall_minimum_f32`.

### `powell_work_len`

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

- **Call:** `size_t rm_optimsmall_powell_work_len(size_t n);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | elements | Number of inputs. | Small enough that the arithmetic fits `size_t`. No check. |

- **Result:** `size_t`, in elements: `n*n + 3n`.
- **Errors:** None. The function has no status and no `detail`.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    printf("%zu\n", rm_optimsmall_powell_work_len(2));
    return 0;
}
```

```text
10
```

- **Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.

### `bfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

- **Call:** `int32_t rm_optimsmall_bfgs(rm_optimsmall_fn_grad f, void * ctx, double * x, size_t x_len, const rm_optimsmall_options * options, double * work, size_t work_len, rm_optimsmall_minimum * out, rm_optimsmall_error_detail * detail);`
- **Inputs:** `f` is your rule: it writes the slopes into `g` and returns the value. `x` is the start point; the best point replaces it. `options.gtol` is the largest slope that you accept: the default 0 is not useful, so set it. `work_len` must be at least `bfgs_work_len(n)`.
- **Result:** `rm_optimsmall_minimum`: the best value, `iterations`, `evaluations`, `jacobians` and the stop reason. The best point is in `x`.
- **Errors:**
  - Kind 1 `invalid_input`: `x` is empty or not finite, `work` is too short, an option is not valid, or `history` is 0. Correct that argument.
  - Kind 2 `non_finite_value`: the value or a slope at the start point is not finite.
  - Kind 3 `iteration_limit`: the search used all its rounds or calls, or the line search failed. `x` holds the best point.
  - Kind 5 `null_pointer`: a required pointer is NULL.
  - A callback must not unwind or longjmp across the call: the library stops a panic at the border and gives an error status.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double bowl(const double *x, size_t n, double *g, void *ctx) {
    (void)n;
    (void)ctx;
    g[0] = 2 * (x[0] - 1);
    g[1] = 2 * (x[1] - 3);
    return (x[0] - 1) * (x[0] - 1) + (x[1] - 3) * (x[1] - 3);
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double x[2] = {0, 0};
    double work[18];
    rm_optimsmall_options_default(&options, NULL);
    options.gtol = 1e-10;
    int32_t status = rm_optimsmall_bfgs(bowl, NULL, x, 2, &options, work, 18, &r, NULL);
    printf("%d %.6f %.6f\n", (int)status, x[0], x[1]);
    return 0;
}
```

```text
0 1.000000 3.000000
```
- **Method:** It steps along `-H g` with a line search that keeps the strong Wolfe conditions, and updates `H` after each step.
- **Single precision:** `rm_optimsmall_bfgs_f32` takes `float`.

### `bfgs_work_len`

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

- **Call:** `size_t rm_optimsmall_bfgs_work_len(size_t n);`
- **Inputs:** `n`, the number of inputs.
- **Result:** `size_t`, in elements: see the table of the function.
- **Errors:** None. The function has no status and no `detail`.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    printf("%zu\n", rm_optimsmall_bfgs_work_len(2));
    return 0;
}
```

```text
18
```
- **Method:** It is n times n, plus 7 n.

### `bfgs_fd`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

- **Call:** `int32_t rm_optimsmall_bfgs_fd(rm_optimsmall_fn_n f, void * ctx, double * x, size_t x_len, const rm_optimsmall_options * options, double * work, size_t work_len, rm_optimsmall_minimum * out, rm_optimsmall_error_detail * detail);`
- **Inputs:** as `bfgs`, but `f` takes only the point (as in `powell`). `work_len` must be at least `bfgs_fd_work_len(n)`. Set `gtol` to about 1e-6, not lower.
- **Result:** `rm_optimsmall_minimum`: the best value, `iterations`, `evaluations`, `jacobians` and the stop reason. The best point is in `x`.
- **Errors:**
  - Kind 1 `invalid_input`: `x` is empty or not finite, `work` is too short, an option is not valid, or `history` is 0. Correct that argument.
  - Kind 2 `non_finite_value`: the value or a slope at the start point is not finite.
  - Kind 3 `iteration_limit`: the search used all its rounds or calls, or the line search failed. `x` holds the best point.
  - Kind 5 `null_pointer`: a required pointer is NULL.
  - A callback must not unwind or longjmp across the call: the library stops a panic at the border and gives an error status.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double bowl(const double *x, size_t n, void *ctx) {
    (void)n;
    (void)ctx;
    return (x[0] - 1) * (x[0] - 1) + (x[1] - 3) * (x[1] - 3);
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double x[2] = {0, 0};
    double work[20];
    rm_optimsmall_options_default(&options, NULL);
    options.gtol = 1e-6;
    int32_t status = rm_optimsmall_bfgs_fd(bowl, NULL, x, 2, &options, work, 20, &r, NULL);
    printf("%d %.4f %.4f\n", (int)status, x[0], x[1]);
    return 0;
}
```

```text
0 1.0000 3.0000
```
- **Method:** As `bfgs`, with differences for the slopes.
- **Single precision:** `rm_optimsmall_bfgs_fd_f32` takes `float`.

### `bfgs_fd_work_len`

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

- **Call:** `size_t rm_optimsmall_bfgs_fd_work_len(size_t n);`
- **Inputs:** `n`, the number of inputs.
- **Result:** `size_t`, in elements: see the table of the function.
- **Errors:** None. The function has no status and no `detail`.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    printf("%zu\n", rm_optimsmall_bfgs_fd_work_len(2));
    return 0;
}
```

```text
20
```
- **Method:** It is n times n, plus 8 n.

### `lbfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

- **Call:** `int32_t rm_optimsmall_lbfgs(rm_optimsmall_fn_grad f, void * ctx, double * x, size_t x_len, size_t history, const rm_optimsmall_options * options, double * work, size_t work_len, rm_optimsmall_minimum * out, rm_optimsmall_error_detail * detail);`
- **Inputs:** `f` is your rule: it writes the slopes into `g` and returns the value. `x` is the start point; the best point replaces it. `options.gtol` is the largest slope that you accept: the default 0 is not useful, so set it. `work_len` must be at least `lbfgs_work_len(n, history)`.
- `history` is the number of past steps to keep, at least 1.
- **Result:** `rm_optimsmall_minimum`: the best value, `iterations`, `evaluations`, `jacobians` and the stop reason. The best point is in `x`.
- **Errors:**
  - Kind 1 `invalid_input`: `x` is empty or not finite, `work` is too short, an option is not valid, or `history` is 0. Correct that argument.
  - Kind 2 `non_finite_value`: the value or a slope at the start point is not finite.
  - Kind 3 `iteration_limit`: the search used all its rounds or calls, or the line search failed. `x` holds the best point.
  - Kind 5 `null_pointer`: a required pointer is NULL.
  - A callback must not unwind or longjmp across the call: the library stops a panic at the border and gives an error status.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double bowl(const double *x, size_t n, double *g, void *ctx) {
    (void)n;
    (void)ctx;
    g[0] = 2 * (x[0] - 1);
    g[1] = 2 * (x[1] - 3);
    return (x[0] - 1) * (x[0] - 1) + (x[1] - 3) * (x[1] - 3);
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double x[2] = {0, 0};
    double work[42];
    rm_optimsmall_options_default(&options, NULL);
    options.gtol = 1e-10;
    int32_t status = rm_optimsmall_lbfgs(bowl, NULL, x, 2, 5, &options, work, 42, &r, NULL);
    printf("%d %.6f %.6f\n", (int)status, x[0], x[1]);
    return 0;
}
```

```text
0 1.000000 3.000000
```
- **Method:** It builds the direction from the last `history` pairs by the two-loop recursion, with the same line search as `bfgs`.
- **Single precision:** `rm_optimsmall_lbfgs_f32` takes `float`.

### `lbfgs_work_len`

**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

- **Call:** `size_t rm_optimsmall_lbfgs_work_len(size_t n, size_t history);`
- **Inputs:** `n`, the number of inputs, and `history`, the number of past steps.
- **Result:** `size_t`, in elements: see the table of the function.
- **Errors:** None. The function has no status and no `detail`.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    printf("%zu\n", rm_optimsmall_lbfgs_work_len(2, 5));
    return 0;
}
```

```text
42
```
- **Method:** It is 2 times history times n, plus 2 times history, plus 6 n.

### `levenberg_marquardt`

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

- **Call:** `int32_t rm_optimsmall_levenberg_marquardt(rm_optimsmall_fn_vec residual, rm_optimsmall_fn_vec jacobian, void * ctx, double * x, size_t x_len, size_t m, const rm_optimsmall_options * options, double * work, size_t work_len, rm_optimsmall_minimum * out, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `residual` | `rm_optimsmall_fn_vec` | your units | Fills `m` residuals (model minus measurement) at `x`. | Not NULL. |
| `jacobian` | `rm_optimsmall_fn_vec` | your units | Fills the `m * n` slopes at `x`, row by row (one row for each residual). | Not NULL. |
| `ctx` | `void *` | none | Passed to both callbacks unchanged. | May be NULL. |
| `x` | `double *` | your units | The start values of the `n` parameters. The best values are written back. | Not NULL. Finite. |
| `x_len` | `size_t` | elements | Number of parameters `n`. | At least 1. |
| `m` | `size_t` | elements | Number of residuals. | At least `n`. |
| `options` | `const rm_optimsmall_options *` | see Options | The search settings. | Not NULL. |
| `work`, `work_len` | `double *`, `size_t` | none, elements | Spare numbers. | Not NULL. At least `lm_work_len(m, n)`. |
| `out` | `rm_optimsmall_minimum *` | none | The result. | Not NULL. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes `out`: `value` (the lowest cost: half the sum of the squared residuals), `iterations`, `evaluations`, `jacobians` (number of Jacobian calls) and `stop`. The best parameters are in `x`.
- **Errors:**
  - Kind 1 `invalid_input`: `x` is empty or not finite, `m` is smaller than `n`, `work` is too short, or an option is not valid. Correct that argument.
  - Kind 2 `non_finite_value`: a residual or slope is not finite at the start. Correct the model or the start values.
  - Kind 3 `iteration_limit`: the fit used all its rounds or calls. `x` and `out` hold the best result. Raise the limit or loosen a tolerance.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static const double y[4] = {1, 3, 4, 7};

static void residual(const double *p, size_t n, double *out, size_t len, void *ctx) {
    (void)n;
    (void)ctx;
    for (size_t i = 0; i < len; ++i) {
        out[i] = p[0] + p[1] * (double)i - y[i];
    }
}

static void jacobian(const double *p, size_t n, double *out, size_t len, void *ctx) {
    (void)p;
    (void)n;
    (void)ctx;
    for (size_t i = 0; i < len / 2; ++i) {
        out[2 * i] = 1;
        out[2 * i + 1] = (double)i;
    }
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double p[2] = {0, 0};
    double work[30];
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_levenberg_marquardt(residual, jacobian, NULL, p, 2, 4, &options, work, 30, &r, NULL);
    printf("%d %.4f %.4f %.4f\n", (int)status, p[0], p[1], r.value);
    return 0;
}
```

```text
0 0.9000 1.9000 0.3500
```

- **Method:** It takes steps that blend the Gauss-Newton step and the steepest descent step, and it solves each step with a Cholesky factorization.
- **Single precision:** `rm_optimsmall_levenberg_marquardt_f32` takes `float` and `rm_optimsmall_minimum_f32`.

### `levenberg_marquardt_fd`

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

- **Call:** `int32_t rm_optimsmall_levenberg_marquardt_fd(rm_optimsmall_fn_vec residual, void * ctx, double * x, size_t x_len, size_t m, const rm_optimsmall_options * options, double * work, size_t work_len, rm_optimsmall_minimum * out, rm_optimsmall_error_detail * detail);`
- **Inputs:** The same as `levenberg_marquardt`, without the `jacobian` callback.
- **Result:** The same `rm_optimsmall_minimum`. The best parameters are in `x`.
- **Errors:** The same as `levenberg_marquardt`: kind 1 (correct the argument that `detail.field` names), kind 2 (the residual is not finite: correct the model), kind 3 (raise the limit) and kind 5 (a required pointer is NULL).
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static const double y[4] = {1, 3, 4, 7};

static void residual(const double *p, size_t n, double *out, size_t len, void *ctx) {
    (void)n;
    (void)ctx;
    for (size_t i = 0; i < len; ++i) {
        out[i] = p[0] + p[1] * (double)i - y[i];
    }
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double p[2] = {0, 0};
    double work[30];
    rm_optimsmall_options_default(&options, NULL);
    int32_t status = rm_optimsmall_levenberg_marquardt_fd(residual, NULL, p, 2, 4, &options, work, 30, &r, NULL);
    printf("%d %.4f %.4f %.4f\n", (int)status, p[0], p[1], r.value);
    return 0;
}
```

```text
0 0.9000 1.9000 0.3500
```

- **Method:** It is the same method as `levenberg_marquardt`, with slopes from forward finite differences.
- **Single precision:** `rm_optimsmall_levenberg_marquardt_fd_f32` takes `float` and `rm_optimsmall_minimum_f32`.

### `lm_work_len`

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

- **Call:** `size_t rm_optimsmall_lm_work_len(size_t m, size_t n);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | elements | Number of residuals. | Small enough that the arithmetic fits `size_t`. No check. |
| `n` | `size_t` | elements | Number of parameters. | Same. |

- **Result:** `size_t`, in elements: `m*n + 2m + 2n*n + 3n`. It serves both fitting functions.
- **Errors:** None. The function has no status and no `detail`.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    printf("%zu\n", rm_optimsmall_lm_work_len(4, 2));
    return 0;
}
```

```text
30
```

- **Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.

### `covariance`

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

- **Call:** `int32_t rm_optimsmall_covariance(const double * jac, size_t jac_len, size_t m, size_t n, double cost, double * cov, size_t cov_len, double * work, size_t work_len, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jac`, `jac_len` | `const double *`, `size_t` | your units | The `m * n` slopes at the fit, row-major. | Not NULL. `jac_len` = `m*n`. |
| `m` | `size_t` | elements | Number of residuals. | Greater than `n`. |
| `n` | `size_t` | elements | Number of parameters. | At least 1. |
| `cost` | `double` | your units squared | The cost of the fit (`out->value`). | Finite, at least 0. |
| `cov`, `cov_len` | `double *`, `size_t` | none | The result table. | Not NULL. `cov_len` = `n*n`. |
| `work`, `work_len` | `double *`, `size_t` | none | Spare numbers. | Not NULL. At least `n*n + n`. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes `cov`: the `n * n` covariance table, row-major.
- **Errors:**
  - Kind 1 `invalid_input`: a length is wrong, `m` is not above `n`, or `cost` is not valid. Correct that argument.
  - Kind 4 `not_positive_definite`: the slopes are dependent, so the table cannot be inverted. `detail.index` is the failed column. Change the model so each parameter has its own effect.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static const double y[4] = {1, 3, 4, 7};

static void residual(const double *p, size_t n, double *out, size_t len, void *ctx) {
    (void)n;
    (void)ctx;
    for (size_t i = 0; i < len; ++i) {
        out[i] = p[0] + p[1] * (double)i - y[i];
    }
}

int main(void) {
    rm_optimsmall_options options;
    rm_optimsmall_minimum r;
    double p[2] = {0, 0};
    double work[30];
    double jac[8] = {1, 0, 1, 1, 1, 2, 1, 3};
    double cov[4];
    double cwork[6];
    rm_optimsmall_options_default(&options, NULL);
    rm_optimsmall_levenberg_marquardt_fd(residual, NULL, p, 2, 4, &options, work, 30, &r, NULL);
    int32_t status = rm_optimsmall_covariance(jac, 8, 4, 2, r.value, cov, 4, cwork, 6, NULL);
    printf("%d %.4f %.4f %.4f\n", (int)status, cov[0], cov[1], cov[3]);
    return 0;
}
```

```text
0 0.2450 -0.1050 0.0700
```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and scales it by the residual variance.
- **Single precision:** `rm_optimsmall_covariance_f32` takes `float`.

### `gradient_fd`

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

- **Call:** `int32_t rm_optimsmall_gradient_fd(rm_optimsmall_fn_n f, void * ctx, double * x, size_t x_len, double * g, size_t g_len, uint32_t * out_evaluations, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_optimsmall_fn_n` | your units | Your rule of `n` inputs. | Not NULL. |
| `ctx` | `void *` | none | Passed to `f` unchanged. | May be NULL. |
| `x`, `x_len` | `double *`, `size_t` | your units | The point. The library changes it and restores it. | Not NULL. Finite. |
| `g`, `g_len` | `double *`, `size_t` | objective per input unit | The result slopes. | Not NULL. `g_len` = `x_len`. |
| `out_evaluations` | `uint32_t *` | calls | Number of calls of `f`. | Not NULL. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes `g`: the `n` slopes. It writes the number of calls to `*out_evaluations`.
- **Errors:**
  - Kind 1 `invalid_input`: `x` is empty or not finite, or `g_len` is not `x_len`. Correct that argument.
  - Kind 2 `non_finite_value`: `f` gave a value that is not finite. Make it return a finite number.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double bowl(const double *x, size_t n, void *ctx) {
    (void)n;
    (void)ctx;
    return x[0] * x[0] + 3 * x[1] * x[1];
}

int main(void) {
    double x[2] = {1, 2};
    double g[2];
    uint32_t evaluations;
    int32_t status = rm_optimsmall_gradient_fd(bowl, NULL, x, 2, g, 2, &evaluations, NULL);
    printf("%d %.6f %.6f %u\n", (int)status, g[0], g[1], (unsigned)evaluations);
    return 0;
}
```

```text
0 2.000000 12.000000 4
```

- **Method:** It uses central finite differences with a step of about the cube root of the machine precision times the input.
- **Single precision:** `rm_optimsmall_gradient_fd_f32` takes `float`.

### `jacobian_fd`

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

- **Call:** `int32_t rm_optimsmall_jacobian_fd(rm_optimsmall_fn_vec f, void * ctx, double * x, size_t x_len, const double * r0, size_t r0_len, double * jac, size_t jac_len, double * work, size_t work_len, uint32_t * out_evaluations, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_optimsmall_fn_vec` | your units | Your rule. It fills `m` results. | Not NULL. |
| `ctx` | `void *` | none | Passed to `f` unchanged. | May be NULL. |
| `x`, `x_len` | `double *`, `size_t` | your units | The point. The library changes it and restores it. | Not NULL. Finite. |
| `r0`, `r0_len` | `const double *`, `size_t` | your units | The results of `f` at `x`. | Not NULL. `r0_len` = `m`. |
| `jac`, `jac_len` | `double *`, `size_t` | result per input unit | The result table, row-major. | Not NULL. `jac_len` = `m*n`. |
| `work`, `work_len` | `double *`, `size_t` | none | Spare numbers. | Not NULL. `work_len` = `m`. |
| `out_evaluations` | `uint32_t *` | calls | Number of calls of `f`. | Not NULL. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes `jac`: the `m * n` slopes, one row for each result. It writes the number of calls to `*out_evaluations`.
- **Errors:**
  - Kind 1 `invalid_input`: a length is wrong or `x` is not finite. Correct that argument.
  - Kind 2 `non_finite_value`: `f` gave a value that is not finite. Make it return a finite number.
  - Kind 5 `null_pointer`: a required pointer is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static void pair(const double *x, size_t n, double *out, size_t len, void *ctx) {
    (void)n;
    (void)len;
    (void)ctx;
    out[0] = x[0] * x[1];
    out[1] = x[0] + 2 * x[1];
}

int main(void) {
    double x[2] = {3, 4};
    double r0[2];
    double jac[4];
    double work[2];
    uint32_t evaluations;
    pair(x, 2, r0, 2, NULL);
    int32_t status = rm_optimsmall_jacobian_fd(pair, NULL, x, 2, r0, 2, jac, 4, work, 2, &evaluations, NULL);
    printf("%d %.4f %.4f %.4f %.4f %u\n", (int)status, jac[0], jac[1], jac[2], jac[3], (unsigned)evaluations);
    return 0;
}
```

```text
0 4.0000 3.0000 1.0000 2.0000 2
```

- **Method:** It uses forward finite differences with a step of about the square root of the machine precision times the input.
- **Single precision:** `rm_optimsmall_jacobian_fd_f32` takes `float`.

### `cholesky_factor`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

- **Call:** `int32_t rm_optimsmall_cholesky_factor(double * a, size_t a_len, size_t n, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a`, `a_len` | `double *`, `size_t` | your units | The matrix, row-major. The lower triangle is replaced by the factor. | Not NULL. `a_len` = `n*n`. Symmetric, positive definite. |
| `n` | `size_t` | elements | Size of the matrix. | At least 1. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 writes the lower triangle of the factor `L` into `a`, in place. The upper triangle is not part of the result.
- **Errors:**
  - Kind 1 `invalid_input`: `a_len` is not `n*n`, or `n` is 0. Correct that argument.
  - Kind 4 `not_positive_definite`: a pivot is not positive. `detail.index` is the failed column. The columns before it may be overwritten. Check that the matrix is symmetric and positive definite.
  - Kind 5 `null_pointer`: `a` is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    double a[4] = {4, 2, 2, 3};
    int32_t status = rm_optimsmall_cholesky_factor(a, 4, 2, NULL);
    printf("%d %.6f %.6f %.6f\n", (int)status, a[0], a[2], a[3]);
    return 0;
}
```

```text
0 2.000000 1.000000 1.414214
```

- **Method:** It writes the matrix A as L times the mirror of L, column by column.
- **Single precision:** `rm_optimsmall_cholesky_factor_f32` takes `float`.

### `cholesky_solve`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

- **Call:** `int32_t rm_optimsmall_cholesky_solve(const double * l, size_t l_len, size_t n, double * b, size_t b_len, rm_optimsmall_error_detail * detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l`, `l_len` | `const double *`, `size_t` | your units | The factor from `cholesky_factor`. | Not NULL. `l_len` = `n*n`. |
| `n` | `size_t` | elements | Size of the matrix. | At least 1. |
| `b`, `b_len` | `double *`, `size_t` | your units | The right-hand side. The solution replaces it. | Not NULL. `b_len` = `n`. |
| `detail` | `rm_optimsmall_error_detail *` | none | Error detail. | May be NULL. |

- **Result:** Status 0 replaces `b` with the solution `x` of `A x = b`.
- **Errors:**
  - Kind 1 `invalid_input`: a length is wrong, or `n` is 0. Correct that argument.
  - Kind 4 `not_positive_definite`: a diagonal element of `l` is not positive. `detail.index` names it. Use a factor from `cholesky_factor`.
  - Kind 5 `null_pointer`: `l` or `b` is NULL.
- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    double a[4] = {4, 2, 2, 3};
    double b[2] = {2, 1};
    rm_optimsmall_cholesky_factor(a, 4, 2, NULL);
    int32_t status = rm_optimsmall_cholesky_solve(a, 4, 2, b, 2, NULL);
    printf("%d %.6f %.6f\n", (int)status, b[0], b[1]);
    return 0;
}
```

```text
0 0.500000 0.000000
```

- **Method:** It solves with the triangle forward, and then with its mirror backward.
- **Single precision:** `rm_optimsmall_cholesky_solve_f32` takes `float`.

### `nnls`

**In plain words:** Finds the best non-negative amounts `x` so that `A x` is close to `b`. Use it for shares of components, activities or mixing fractions.

- **Call:** `int32_t rm_optimsmall_nnls(const double * a, size_t a_len, size_t m, size_t n, const double * b, size_t b_len, double * x, size_t x_len, double * work, size_t work_len, double * out_residual_norm, uint32_t * out_iterations, size_t * out_free_count, rm_optimsmall_error_detail * detail);`

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `x`: the output, `n` numbers.
- `work`: spare numbers. It needs `nnls_work_len(m, n)` = `m * n + 2 * m + 4 * n`. After the call its first `n` numbers are the dual vector `w = A'(b - A x)`.

**Result:** `x`, and the outcome with `residual_norm`, `iterations` and `free_count`. The conditions hold: `x >= 0`, `w <= 0` where `x` is 0, `w = 0` where `x > 0`.

**It fails when:** `m` is 0, `n` is 0 or more than 64, a list is too short, a value is not finite, the free columns are dependent (`InvalidInput`), or `3 n` passes do not converge (`IterationLimit`).

- **Example:**

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

int main(void) {
    double a[6] = {1, 0, 1, 1, 1, 2};
    double b[3] = {4, 2, 1};
    double x[2] = {0, 0};
    double work[20];
    double residual_norm = 0;
    uint32_t iterations = 0;
    size_t free_count = 0;
    int32_t status = rm_optimsmall_nnls(a, 6, 3, 2, b, 3, x, 2, work, 20,
                                        &residual_norm, &iterations, &free_count, NULL);
    printf("%d %.6f %.6f %.6f\n", (int)status, x[0], x[1], residual_norm);
    return 0;
}
```

```text
0 2.333333 0.000000 2.160247
```

### `nnls_weighted`

**In plain words:** Like [nnls](#nnls), when each measurement has its own standard deviation.

- **Call:** `int32_t rm_optimsmall_nnls_weighted(const double * a, size_t a_len, size_t m, size_t n, const double * b, size_t b_len, const double * sigma, size_t sigma_len, double * x, size_t x_len, double * work, size_t work_len, double * out_residual_norm, uint32_t * out_iterations, size_t * out_free_count, rm_optimsmall_error_detail * detail);`

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `sigma`: `m` standard deviations, each finite and above 0.
- `x`, `work`: as for [nnls](#nnls).

**Result:** As [nnls](#nnls), for the rows scaled by `1 / sigma`. `residual_norm` is the square root of chi-square.

**It fails when:** As [nnls](#nnls), or `sigma` is short, not finite or not above 0.

### `bounded_least_squares`

**In plain words:** Finds the best amounts `x` with `lower <= x <= upper` for each unknown. A bound may be infinite.

- **Call:** `int32_t rm_optimsmall_bounded_least_squares(const double * a, size_t a_len, size_t m, size_t n, const double * b, size_t b_len, const double * lower, size_t lower_len, const double * upper, size_t upper_len, double * x, size_t x_len, double * work, size_t work_len, double * out_residual_norm, uint32_t * out_iterations, size_t * out_free_count, rm_optimsmall_error_detail * detail);`

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `lower`, `upper`: `n` bounds each; `lower <= upper`, no NaN.
- `x`, `work`: as for [nnls](#nnls). After the call `work[..n]` is `w = A'(b - A x)`.

**Result:** `x` and the outcome. With `g = -w`: `g >= 0` at a lower bound, `g <= 0` at an upper bound, `g = 0` between.

**It fails when:** As [nnls](#nnls), or a bound is NaN or `lower > upper`, or `3 n + 10` passes do not converge.

### `nnls_covariance`

**In plain words:** Gives the uncertainty of the amounts that [nnls](#nnls) left above zero. This is the covariance for a fixed free set: an unknown held at zero has no symmetric uncertainty, and near a bound the true spread is cut off. For that case repeat the fit on noisy copies of the data (Monte Carlo).

- **Call:** `int32_t rm_optimsmall_nnls_covariance(const double * a, size_t a_len, size_t m, size_t n, const double * x, size_t x_len, double residual_norm, double * cov, size_t cov_len, double * work, size_t work_len, rm_optimsmall_error_detail * detail);`

**Inputs:**
- `a`, `m`, `n`: as for [nnls](#nnls).
- `x`: the result of [nnls](#nnls).
- `residual_norm`: from the outcome; finite, not negative.
- `cov`: output, `n` times `n` numbers; rows and columns of unknowns at zero are 0.
- `work`: `2 * n * n` numbers.

**Result:** `cov = s^2 (A_P' A_P)^-1` for the free set `P` (`x > 0`), `s^2 = residual_norm^2 / (m - |P|)`.

**It fails when:** `m` is not more than the number of free unknowns, a list is too short, a value is not finite, or `A_P' A_P` is singular.

### `nnls_with_sum_constraint`

**In plain words:** Finds non-negative shares that add up to `total`.

- **Call:** `int32_t rm_optimsmall_nnls_with_sum_constraint(const double * a, size_t a_len, size_t m, size_t n, const double * b, size_t b_len, double total, double * x, size_t x_len, double * work, size_t work_len, double * out_residual_norm, uint32_t * out_iterations, size_t * out_free_count, rm_optimsmall_error_detail * detail);`

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `total`: the sum, finite, not negative.
- `x`: output. `work`: `nnls_work_len(m + 1, n)` numbers.

**Result:** `x` and the outcome of the problem with one more row. The sum holds to about 1e-6 relative, not exactly.

**It fails when:** As [nnls](#nnls), or `total` is not finite or is negative.

### `nnls_work_len`

**In plain words:** Tells how many spare numbers [nnls](#nnls) needs for `m` rows and `n` columns.

- **Call:** `size_t rm_optimsmall_nnls_work_len(size_t m, size_t n);`

**Inputs:**
- `m`, `n`: the sizes.

**Result:** `m * n + 2 * m + 4 * n`.

**It fails when:** it does not fail.

### Calibration curves

**In plain words:** Fit a calibration curve to readings of an assay, and read back the concentration that a signal came from. The curve code `curve` is 0 for the four-parameter logistic, 1 for the five-parameter logistic and 2 for the Michaelis-Menten curve. The parameters are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`. Each function also has an `_f32` form that takes `float`.

- **Calls:** `rm_optimsmall_curve_value`, `rm_optimsmall_curve_gradient`, `rm_optimsmall_curve_start`, `rm_optimsmall_curve_fit`, `rm_optimsmall_curve_covariance`, `rm_optimsmall_curve_value_u`, `rm_optimsmall_curve_inverse`, `rm_optimsmall_curve_inverse_u`, `rm_optimsmall_curve_half_response`, `rm_optimsmall_curve_half_response_u` and `rm_optimsmall_curve_work_len`. The exact arguments are in `capi/include/ricemath_optimsmall.h`.
- **Plain call first:** call `rm_optimsmall_curve_start` for start values, then `rm_optimsmall_curve_fit` with a work buffer of `rm_optimsmall_curve_work_len(curve, m)` values, then `rm_optimsmall_curve_inverse` for the concentration of a signal. The fit and the inverse need no callback.
- **Result:** The value functions write the number to `out`. The `_u` functions write the number to `out` and its standard uncertainty to `out_sigma`. `rm_optimsmall_curve_fit` writes the cost and counts to `out`.
- **Errors:** An unknown `curve` code gives status `1 + 256` (invalid input, position 0, field `curve`). A signal on or outside a plateau gives invalid input for `y`. A wrong length gives invalid input for the argument. `rm_optimsmall_curve_work_len` returns 0 for an unknown code.

## Errors

Success is 0. The kind is the low byte of the status: `rm_optimsmall_error_kind(status)`. An error that belongs to an argument has the status `kind + 256 * (position + 1)`. The `position` is the zero-based position of the C argument, with `ctx` and length arguments counted. An error with no argument is just the kind. Pass the full status to `rm_optimsmall_error_kind_name`. It returns the name below, or `unknown`.

| Kind | Name | Macro | Cause |
|---|---|---|---|
| 0 | `ok` | `RM_OPTIMSMALL_OK` | No error. |
| 1 | `invalid_input` | `RM_OPTIMSMALL_INVALID_INPUT` | An argument or an option is not valid. |
| 2 | `non_finite_value` | `RM_OPTIMSMALL_NON_FINITE_VALUE` | Your rule gave a value that is not finite. |
| 3 | `iteration_limit` | `RM_OPTIMSMALL_ITERATION_LIMIT` | The search used all its rounds or calls. The best result is written. |
| 4 | `not_positive_definite` | `RM_OPTIMSMALL_NOT_POSITIVE_DEFINITE` | A matrix pivot is not positive. |
| 5 | `null_pointer` | `RM_OPTIMSMALL_NULL_POINTER` | A required pointer is NULL. |
| 6 | `panic` | `RM_OPTIMSMALL_PANIC` | The library had an internal error. |
| 7 | `unknown_error` | `RM_OPTIMSMALL_UNKNOWN_ERROR` | The error kind is not known. |

`rm_optimsmall_version()` returns the library version as a static string.

The stop reason in a result (`stop`, an `int32_t`) is one of these:

| Macro (`RM_OPTIMSMALL_STOP_...`) | Code | Meaning |
|---|---|---|
| `TOLERANCE` | 0 | A tolerance of the method was met. |
| `GRADIENT` | 1 | The gradient tolerance was met. |
| `SMALL_STEP` | 2 | The step was small enough. |
| `NO_PROGRESS` | 3 | No new point can be made. |
| `UNKNOWN` | 4 | The reason is not known or not available. |

Error detail. Pass a pointer to your own `rm_optimsmall_error_detail` as the last argument to learn more. The library writes it on every call, and clears it to zero on success. NULL is allowed. Use one struct for each call in progress. The library keeps no error state.

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | The returned status. |
| `set` | `uint32_t` | Bits that say which numeric fields are present: `RM_OPTIMSMALL_DETAIL_EXPECTED` (1), `FOUND` (2), `INDEX` (4), `EXPECTED_VALUE` (8), `FOUND_VALUE` (16). |
| `expected`, `found`, `index` | `uint64_t` | Counts or a column. `found` holds the evaluations (kind 2) or the iterations (kind 3). `index` holds the failed column (kind 4). |
| `expected_value`, `found_value` | `double` | Values, when the bits are set. |
| `field` | `char[32]` | The name of the failed input, NUL-terminated. |
| `reason` | `char[128]` | The reason text, NUL-terminated. |

Read a number only when its bit is set in `set`. A value of 0 can be a real value.

After status 3, the best result is written to `out`. After any other error, the output struct and `out_evaluations` do not change. A slice may keep changes that the core made: finite-difference functions restore `x`, and a failed Cholesky factorization may have overwritten earlier columns.

## Number types

- `double` is the main type. The `_f32` functions use `float`, with the structs `rm_optimsmall_options_f32`, `rm_optimsmall_scalar_f32`, `rm_optimsmall_bracket_f32` and `rm_optimsmall_minimum_f32`. Callbacks have `_f32` forms.
- Sizes and lengths are `size_t`. Counts and limits are `uint32_t`. Status and `stop` are `int32_t`.
- The default tolerances depend on the precision: the square root of epsilon for `xtol_abs` and `xtol_rel`, and epsilon for `ftol_abs` and `ftol_rel`.
- You define the units of parameters, objective values and residuals. Scale residuals to compatible units.
- Independent calls may run on different threads with separate memory. The library has no shared state.

## Accuracy

The tests compare the Rust results with values that a separate program made in 70-digit arithmetic. The C functions give the same bits as the Rust functions: the C tests compare the results of both. The bound for each function is in the function tests, and the comparison fails if an error is larger than its bound. The `float` type has fewer digits than `double`, so its results differ in the last digits. This page does not state one largest error, because the error depends on the function and the problem.

## Prebuilt archives

Prebuilt C archives are on the releases page: https://github.com/ricemath/ricemath-optim-small/releases

Each normal archive is named `ricemath-optim-small-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`. An archive for a fixed processor level has the level at the end: `ricemath-optim-small-capi-<version>-<target>-<level>.tar.gz`.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-optim-small-capi-<version>-x86_64-unknown-linux-gnu` | `x86_64-unknown-linux-gnu` | baseline | Normal and recommended |
| `ricemath-optim-small-capi-<version>-aarch64-unknown-linux-gnu` | `aarch64-unknown-linux-gnu` | baseline | Normal and recommended |
| `ricemath-optim-small-capi-<version>-x86_64-apple-darwin` | `x86_64-apple-darwin` | baseline | Normal and recommended |
| `ricemath-optim-small-capi-<version>-aarch64-apple-darwin` | `aarch64-apple-darwin` | baseline | Normal and recommended |
| `ricemath-optim-small-capi-<version>-x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | baseline | Normal and recommended |
| `ricemath-optim-small-capi-<version>-aarch64-pc-windows-msvc` | `aarch64-pc-windows-msvc` | baseline | Normal and recommended |
| `ricemath-optim-small-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | x86-64-v3 | Only for a processor with this level |
| `ricemath-optim-small-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | x86-64-v4 | Only for a processor with this level |
| `ricemath-optim-small-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | x86-64-v3 | Only for a processor with this level |
| `ricemath-optim-small-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | x86-64-v4 | Only for a processor with this level |

Use the normal (baseline) archive unless you know that your processor has a higher level. Each level build turns off fused multiply-add, so the results equal the baseline results bit for bit. The release workflow replays the reference results with each level library before it packs the archive. When the build runner has no processor with level `x86-64-v4`, the archive is built and not run. The release text then lists it as `<target> <level>: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end of the output shows lines such as `x86-64-v3 (supported, searched)`.

A program stops on a processor that is below the level of its archive: the processor gives an illegal-instruction error. Do not use a level archive on a processor that you did not check.

Each archive holds `include/ricemath_optimsmall.h`, the shared library, the static library, and the license files.

Each release has a `SHA256SUMS.txt` file. Put it in the same folder as the archives. Then run `sha256sum -c SHA256SUMS.txt`.


Fits with errors in x and in y (orthogonal distance regression): `rm_optimsmall_odr_fit`, `rm_optimsmall_odr_fit_cov`, `rm_optimsmall_odr_fit_fd`, `rm_optimsmall_odr_fit_implicit`, `rm_optimsmall_odr_fixed` and `rm_optimsmall_odr_work_len`, each with an `_f32` form (not the work-size function). Each call takes the model (and its slopes) as a function with `ctx`, the data with lengths, `beta` (start value, then result), `delta` (corrections of x, `n m` values), `cov` (`p p` values), options, a work array of `rm_optimsmall_odr_work_len(n, p, m, q)` values, a result record `rm_optimsmall_odr` (`s`, `scale`, `dof`, `iterations`, `evaluations`, `stop`) and the error detail. The status is 0 on success; a bad input gives kind 1 with the argument position. `rm_optimsmall_odr_fit_model` fits a fixed model chosen by number: 0 line `b0 + b1 x`, 1 polynomial (degree is the number of parameters minus 1, at most 5), 2 `a exp(b x)`, 3 `a x^b`, 4 circle (centre `b0`, `b1`, radius `b2`, two x values and no y). A callback must not unwind.

## Release notes

- Not released. The C library is in this repository only. Its first version has a static and a shared library with a header file. Each function works with `double` and `float` and takes C callbacks. A static library for `no_std` targets is also built.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-optim-small/issues).

## Technical notes

The header is generated from `capi/src/lib.rs`. The gate checks that it is current. To make it again:

```sh
python3 -I tools/gen_capi.py
```

The gate builds the `no_std` static library for an installed microcontroller target:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-optim-small-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

The std build catches internal Rust panics and returns kind 6. Callback unwinding is forbidden and cannot be made safe by this catch. The `no_std` firmware build has no unwind catch and its panic handler spins. The error codes are stable for the .NET, Java, Perl and Ada bindings.

Layout of `rm_optimsmall_error_detail`: size 208 bytes. `code` at offset 0, `set` 4, `expected` 8, `found` 16, `index` 24, `expected_value` 32, `found_value` 40, `field` 48, `reason` 80. For kind 1 the fields `field` and `reason` hold the core name and reason, with `set` = 0. For kind 5 they hold the C argument name and `the pointer is null`. For kind 6 the reason is `the library had an internal error`.

Result details: status 3 writes the best result. For a scalar search, `lo` and `hi` are NaN and `stop` is 4. For a bracket, `b`, `fb` and `evaluations` are filled, and `a`, `c`, `fa` and `fc` are NaN. For a slice minimizer, `x` holds the best point, `out` holds the best value, iterations and evaluations, `jacobians` is `UINT32_MAX` and `stop` is 4. Covariance uses the final Jacobian and the fitted cost, not the residual sum of squares. Length helpers do not validate dimensions.

The complete C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-optim-small/blob/main/capi/examples/example.c) is built by the gate against both libraries. The gate compares each output with this block. The script `capi/tests/check_page.sh` builds and runs every C example of this page and compares each output with the text block after it.

<!-- expected output of capi/examples/example.c -->
```text
brent_min: 2 1 5 6 0
nelder_mead: 1.00000000000832 1.00000000001815 2.99557203642417e-22 306
levenberg_marquardt_fd: 0.900000025528889 1.89999998903121 0.35
covariance: 0.244999992951577 -0.104999994802894 -0.104999994802894 0.0699999970080039
brent_min_f32: 2 1 5 6 0
golden: 3 3 iteration_limit 1.90983005625053 3 1
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
