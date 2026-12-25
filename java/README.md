# optimsmall, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

The package `com.ricemath.optimsmall` finds minima of functions and fits nonlinear least-squares models.
It calls the C library of this project through the Foreign Function and Memory API. It needs no JNI and no other package.

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.

## Install

You need Java 22 or newer. The package is not on Maven Central yet. Until then, build it from the source:

```sh
cargo build --release -p ricemath-optim-small-capi
mkdir -p out/classes
javac --release 22 -d out/classes $(find java/src/main/java -name '*.java')
jar --create --file out/ricemath-optim-small.jar -C out/classes .
```

Put `out/ricemath-optim-small.jar` on your class path. Start Java with `-Dricemath.optim-small.lib=<path of the C library>`; the library is in `target/release/`.

When the package is on Maven Central, this command installs it. Add this dependency; its jar includes the C library.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-optim-small</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-optim-small:0.1.2'
```

Bundled platforms: Linux x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. Resources use `native/<os>-<arch>/<library-file>`.
The loader extracts into a private process temporary folder, unloads the library
at shutdown and deletes the file and folder. Other platforms need a compatible
C library supplied with the property below; errors name the platform and property.
To build that library from a checkout, run `cargo build --release -p ricemath-optim-small-capi`.

The package finds the C library in this order:

1. The file named by the system property `ricemath.optim-small.lib`.
2. The file named by the environment variable `RICEMATH_OPTIM_SMALL_LIB`.
3. A library packed in the jar.
4. The system library path.

When none works, the error message names the property and the file name that it expects.
Start Java with `--enable-native-access=ALL-UNNAMED`. Without it, Java prints a warning.

## Example

```java
import com.ricemath.optimsmall.OptimSmall;

public final class Example {
    public static void main(String[] args) {
        OptimSmall.Options options = OptimSmall.optionsDefault();
        OptimSmall.Scalar r = OptimSmall.golden(x -> (x - 2) * (x - 2), 0.0, 5.0, options);
        System.out.printf("x = %.6f, value = %.6f%n", r.x(), r.value());
    }
}
```

Output:

```text
x = 2.000000, value = 0.000000
```

## How to read an error

A call that the library rejects throws `OptimSmallException`. It is an unchecked exception.
`kind()` is an `ErrorKind`: `INVALID_INPUT`, `NON_FINITE_VALUE`, `ITERATION_LIMIT`, `NOT_POSITIVE_DEFINITE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` and `reason()` say which input is wrong and why. `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` hold a number, or null when the library gives none. `position()` is the place of the argument, counted from 0.

```java
try {
    OptimSmall.choleskyFactor(new double[] {1, 2, 2, 1}, 2);
} catch (OptimSmallException e) {
    System.out.println(e.kind());
}
```

Output:

```text
NOT_POSITIVE_DEFINITE
```

If your own function throws, the solve stops and the same exception comes out of the method.

## Types

- `double` is the f64 form. A method with `float` arguments is the f32 form of the same function.
- A function that you give is a `Fn1`, `FnN` or `FnVec`; for f32 it is `Fn1F32`, `FnNF32` or `FnVecF32`.
- `Options` holds the tolerances and the limits. `optionsDefault()` gives the defaults.
- A method that has an array as input and output changes the array in place.
- Methods are safe to call from more than one thread. Each call keeps its memory only until it returns.

## Functions

`version()` gives the version text of the C library. `optionsDefault()` and `optionsDefaultF32()` give the default options.

### bracketMin

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

```java
Bracket bracketMin(Fn1 f, double a, double b, Options o)
```

Inputs:

- `f`: the function
- `a`: the first start point
- `b`: the second start point
- `o`: the options

Result: the bracket.

### brentMin

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

```java
Scalar brentMin(Fn1 f, double a, double b, Options o)
```

Inputs:

- `f`: the function
- `a`: one end of the interval
- `b`: the other end of the interval
- `o`: the options

Result: the result.

### covariance

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

```java
double[] covariance(double[] jac, int m, int n, double cost)
```

Inputs:

- `jac`: the Jacobian, m by n, row by row
- `m`: the number of residuals
- `n`: the number of parameters
- `cost`: the cost at the solution

Result: the covariance, n by n, row by row.

### gradientFd

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

```java
Evaluated gradientFd(FnN f, double[] x)
```

Inputs:

- `f`: the function
- `x`: the point; the library may change it and restores it

Result: the gradient and the number of evaluations.

### jacobianFd

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

```java
Evaluated jacobianFd(FnVec f, double[] x, double[] r0)
```

Inputs:

- `f`: the function; it fills m residuals
- `x`: the point; the library may change it and restores it
- `r0`: the residuals at x, m entries

Result: the Jacobian, m by n, row by row, and the number of evaluations.

### golden

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

```java
Scalar golden(Fn1 f, double a, double b, Options o)
```

Inputs:

- `f`: the function
- `a`: one end of the interval
- `b`: the other end of the interval
- `o`: the options

Result: the result.

### choleskyFactor

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

```java
void choleskyFactor(double[] a, int n)
```

Inputs:

- `a`: the matrix, row by row, n by n; it is changed in place
- `n`: the size of the matrix

Result: nothing; the array that you pass is changed in place.

### choleskySolve

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

```java
void choleskySolve(double[] l, int n, double[] b)
```

Inputs:

- `l`: the Cholesky factor, n by n
- `n`: the size of the matrix
- `b`: the right side; it is changed in place

Result: nothing; the array that you pass is changed in place.

### levenbergMarquardt

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

```java
Minimum levenbergMarquardt(FnVec residual, FnVec jacobian, double[] x, int m, Options o)
```

Inputs:

- `residual`: the function that fills the m residuals
- `jacobian`: the function that fills the m by n Jacobian, row by row
- `x`: the start point; it holds the best point after the call
- `m`: the number of residuals
- `o`: the options

Result: the result.

### levenbergMarquardtFd

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

```java
Minimum levenbergMarquardtFd(FnVec residual, double[] x, int m, Options o)
```

Inputs:

- `residual`: the function that fills the m residuals
- `x`: the start point; it holds the best point after the call
- `m`: the number of residuals
- `o`: the options

Result: the result.

### nelderMead

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

```java
Minimum nelderMead(FnN f, double[] x, Options o)
```

Inputs:

- `f`: the function
- `x`: the start point; it holds the best point after the call
- `o`: the options

Result: the result.

### powell

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

```java
Minimum powell(FnN f, double[] x, Options o)
```

Inputs:

- `f`: the function
- `x`: the start point; it holds the best point after the call
- `o`: the options

Result: the result.

## bfgs, bfgsFd, lbfgs

`bfgs(FnGrad f, double[] x, Options o)` finds a minimum of a smooth function. `f.apply(x, g)` fills the gradient `g` and returns the value. `bfgsFd(FnN f, x, o)` needs no gradient. `lbfgs(f, x, history, o)` keeps `history` pairs. Set `gtol` in the options: the default is 0. `x` holds the best point after the call. The result is a `Minimum`. The `float` forms take `FnGradF32` and `FnNF32`. An invalid input throws `OptimSmallException`. An exception in `f` is thrown again after the C call.

```java
double[] x = {3, -2};
OptimSmall.Minimum m = OptimSmall.bfgs((v, g) -> { g[0] = 2 * v[0]; g[1] = 2 * v[1]; return v[0] * v[0] + v[1] * v[1]; },
    x, new OptimSmall.Options(0, 0, 0, 0, 1e-10, 0, 0));
// x is (0, 0) within 1e-9
```

Not in this language: lm_work_len nelder_mead_work_len powell_work_len nnls_work_len

These C functions have no Java method, for these reasons:

- `rm_optimsmall_error_kind`: Java gives the error kind as `ErrorKind`, so a status code never comes back as a number.
- `rm_optimsmall_error_kind_name`: the name of the `ErrorKind` is the name text.
- `rm_optimsmall_nelder_mead_work_len`: Java makes the work space by itself.
- `rm_optimsmall_powell_work_len`: Java makes the work space by itself.
- `rm_optimsmall_bfgs_work_len`: Java makes the work space by itself.
- `rm_optimsmall_bfgs_fd_work_len`: Java makes the work space by itself.
- `rm_optimsmall_lbfgs_work_len`: Java makes the work space by itself.
- `rm_optimsmall_lm_work_len`: Java makes the work space by itself.
- `rm_optimsmall_lm_robust_work_len`: Java makes the work space by itself.
- `rm_optimsmall_nnls_work_len`: Java makes the work space by itself.

## Least squares with limits

These methods take the matrix `a` as a flat row-major array with `m` rows and `n` columns (`n` from 1 to 64). Each has a `float[]` form. The result is `NnlsResult` (`NnlsResultF32`): `x`, `residualNorm`, `iterations` and `freeCount`.

- `nnls(a, m, n, b)` (`rm_optimsmall_nnls`): the best fit with every unknown at least 0.
- `nnlsWeighted(a, m, n, b, sigma)` (`rm_optimsmall_nnls_weighted`): the same, with the error `sigma` of each row.
- `boundedLeastSquares(a, m, n, b, lower, upper)` (`rm_optimsmall_bounded_least_squares`): each unknown between its bounds.
- `nnlsWithSumConstraint(a, m, n, b, total)` (`rm_optimsmall_nnls_with_sum_constraint`): the sum of the unknowns is held at `total`.
- `nnlsCovariance(a, m, n, x, residualNorm)` (`rm_optimsmall_nnls_covariance`): the `n` by `n` covariance of the free unknowns, row by row. An unknown at 0 gives zeros.

Errors: `OptimSmallException` with kind `INVALID_INPUT` and the name of the input. There are no callbacks.

```java
OptimSmall.NnlsResult r = OptimSmall.nnls(new double[] {1, 0, 0, 1}, 2, 2, new double[] {1, -1});
System.out.println(r.x()[0] + " " + r.x()[1] + " " + r.residualNorm());
```

Output: `1.0 0.0 1.0`.

## Release notes

Version 0.1: the first Java package. It has every function of the library in the f64 and the f32 form.

More: [the Java directory on GitHub](https://github.com/ricemath/ricemath-optim-small/tree/main/java)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
