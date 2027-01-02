# optimsmall, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

The package `com.ricemath.optimsmall` finds minima of functions and fits nonlinear least-squares models.
It calls the C library of this project through the Foreign Function and Memory API. It needs no JNI and no other package.

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.

## Install

You need Java 22 or newer. Install the package with Maven or Gradle:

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

If the registry does not have this version, build it from the source:

```sh
cargo build --release -p ricemath-optim-small-capi
mkdir -p out/classes
javac --release 22 -d out/classes $(find java/src/main/java -name '*.java')
jar --create --file out/ricemath-optim-small.jar -C out/classes .
```

Put `out/ricemath-optim-small.jar` on your class path. Start Java with `-Dricemath.optim-small.lib=<path of the C library>`; the library is in `target/release/`.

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

### derivativeRichardson

**In plain words:** Finds the slope of a rule with one input, at one point, with a method that is more exact than a plain difference. Use it to check a slope or to feed a method that needs a slope.

```java
Derivative derivativeRichardson(Fn1 f, double x)
```

**Inputs:** `f` (one number in, one out) and `x` (finite, in the units of the input). **Result:** the slope, in the units of the result per unit of the input, and the number of calls (4). **It fails when:** `x` or a value of `f` is not finite (kind 1 or 2).

None

None

### gradientRichardson

**In plain words:** Finds the slopes of a rule with several inputs, at one point, with a method that is more exact than `gradient_fd`. Use it when `gradient_fd` is not exact enough.

```java
Evaluated gradientRichardson(FnN f, double[] x)
```

**Inputs:** as `gradient_fd`. **Result:** the slopes, in the units of the result per unit of each input. **It fails when:** `x` is empty or not finite, `g` is too short, or a value of `f` is not finite.

None

None

### hessianFd

**In plain words:** Finds how fast the slopes of a rule change, at one point. The answer is a square table with one row and one column for each input. Use it to see how sharp a valley is.

```java
Evaluated hessianFd(FnN f, double[] x)
```

**Inputs:** `f` and `x` as `gradient_fd`; the output table needs `n` times `n` places. **Result:** the table, row by row, and the number of calls. **It fails when:** `x` is empty or not finite, the table is too short, or a value of `f` is not finite.

None

None

### levenbergMarquardtWeighted

**In plain words:** Fits a model to measurements when some measurements are more sure than others. Each measurement gets a weight. A high weight makes the fit follow that measurement more.

```java
Minimum levenbergMarquardtWeighted(FnVec residual, FnVec jacobian, double[] weights, double[] x, int m, Options o)
```

**Inputs:** as `levenberg_marquardt`, plus one weight for each measurement (zero or more, finite). **Result:** the fitted values and the cost. **It fails when:** the weights list does not have `m` places (kind 1).

None

None

### levenbergMarquardtRobust

**In plain words:** Fits a model to measurements when a few measurements are wrong. A loss rule makes the large misses count less, so a wrong measurement pulls the fit less.

```java
Minimum levenbergMarquardtRobust(FnVec residual, FnVec jacobian, int loss, double fScale, double[] x, int m, Options o)
```

**Inputs:** as `levenberg_marquardt`, plus `loss` (0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan) and `f_scale` (above 0, in the units of the residual). **Result:** the fitted values and the value of the loss. **It fails when:** `loss` is not 0 to 4 or `f_scale` is not above 0 (kind 1).

None

None

### nelderMeadBounded

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes.

```java
Minimum nelderMeadBounded(FnN f, double[] x, double[] lower, double[] upper, Options o)
```

**Inputs:** as `nelder_mead`, plus `lower` and `upper`, one limit for each input, in the units of that input. **Result:** the lowest point inside the limits and its value. **It fails when:** the start is outside the limits, a lower limit is not below its upper limit, or a limit is not finite or is missing (kind 1).

None

None

### powellBounded

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes. It often needs fewer calls than `nelder_mead_bounded` on smooth rules.

```java
Minimum powellBounded(FnN f, double[] x, double[] lower, double[] upper, Options o)
```

None

None

None

### curveValue

**In plain words:** Gives the response of the curve at one concentration.

```java
double curveValue(int curve, double[] p, double x)
```

**Inputs:** `curve`; `p`, the parameters in the order above (finite; `b` not 0; `g` above 0); `x`, the concentration (above 0; for Michaelis-Menten 0 or more).

**Result:** the response, in the units of your readings.

**It fails when:** `p` has the wrong length or a value that is not valid, or `x` is out of range.

```java
OptimSmall.curveValue(OptimSmall.LOGISTIC4, new double[] {2.0, 1.5, 0.0, 0.0}, 1.0); // 1.0
```

### curveValueBatch

**In plain words:** Gives the response of the curve at each concentration of a list, in one call.

```java
double[] curveValueBatch(int curve, double[] p, double[] x)
```

**Inputs:** `curve` and `p` as in [curveValue](#curvevalue); `x`, the concentrations.

**Result:** a list of responses, as long as `x`.

**It fails when:** the inputs of [curveValue](#curvevalue) are not valid for one concentration.

```java
OptimSmall.curveValueBatch(OptimSmall.LOGISTIC4, new double[] {2.0, 1.5, 0.0, 0.0}, new double[] {1.0, 2.0});
```

### curveInverseBatch

**In plain words:** Gives the concentration for each response of a list, in one call.

```java
double[] curveInverseBatch(int curve, double[] p, double[] y)
```

**Inputs:** `curve` and `p` as in [curveValue](#curvevalue); `y`, the responses.

**Result:** a list of concentrations, as long as `y`.

**It fails when:** the inputs of [curveInverse](#curveinverse) are not valid for one response.

### curveGradient

**In plain words:** Gives the response and its slope with respect to each parameter.

```java
CurveGradient curveGradient(int curve, double[] p, double x)
```

**Inputs:** the inputs of [curve_value](#curve_value), and `grad`, a list of at least as many numbers as the curve has parameters.

**Result:** the response; `grad` holds one slope per parameter, in the order of `p`.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid, or `grad` is too short.

### curveStart

**In plain words:** Finds start values for a fit from the data itself.

```java
double[] curveStart(int curve, double[] x, double[] y)
```

**Inputs:** `curve`; `x` and `y`, the concentrations and the readings (the same length, at least as many points as parameters, finite); `p`, the output list.

**Result:** `p` holds the start values. For the logistic curves the plateaus come from the readings at the smallest and the largest concentration, and the slope and `ln c` from a line through the scaled readings. For Michaelis-Menten they come from a line through `1 / y` against `1 / x`. `g` starts at 1.

**It fails when:** the data is not valid, `p` is too short, or the data has no curve in it (the two end readings are equal, or all Michaelis-Menten readings are 0). The error names `y`.

### curveWorkLen

**In plain words:** Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points.

```java
long curveWorkLen(int curve, int m)
```

**Inputs:** `curve`; `m`, the number of points.

**Result:** the length of the `work` list.

**It fails when:** it does not fail.

### curveFit

**In plain words:** Fits the curve to your readings by weighted least squares.

```java
Minimum curveFit(int curve, double[] x, double[] y, double[] weights, double[] p, Options o)
```

**Inputs:** `curve`; `x` and `y` (see [curve_start](#curve_start)); `weights`, one per point, finite and at least 0 (use `1 / s^2` for a reading with standard deviation `s`, or all 1); `p`, the start values, replaced by the best values; `options`; `work`, at least `curve_work_len(curve, m)` numbers.

**Result:** the final cost (half the weighted sum of squared residuals) and the usual counts. The parameters are in `p`.

**It fails when:** the data, the weights, `p`, the options or `work` are not valid; the start values give a response that is not finite; or the search reaches its limit (the best values are in `p`).

### curveCovariance

**In plain words:** Gives the error bars of the fitted parameters.

```java
double[] curveCovariance(int curve, double[] x, double[] weights, double[] p, double cost)
```

**Inputs:** `curve`; `x`; `weights`; `p`, the fitted values; `cost`, the cost that [curve_fit](#curve_fit) returned; `cov`, at least `n * n` numbers; `work`.

**Result:** `cov` holds the `n` by `n` covariance matrix, row by row. The square roots of its diagonal are the standard errors.

**It fails when:** an input is not valid, there are not more points than parameters, or the data cannot tell two parameters apart.

### curveValueU

**In plain words:** Gives the response of the fitted curve and its standard uncertainty.

```java
Estimate curveValueU(int curve, double[] p, double[] cov, double x)
```

**Inputs:** the inputs of [curve_value](#curve_value), and `cov` with at least `n * n` finite numbers.

**Result:** the response and `sqrt(g^T cov g)`, where `g` is the list of slopes. It is the uncertainty of the curve, not of a new reading.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid or `cov` is too short.

### curveInverse

**In plain words:** Gives the concentration that makes a given reading.

```java
double curveInverse(int curve, double[] p, double y)
```

**Inputs:** `curve`; `p`; `y`, the reading. It must lie strictly between the two plateaus.

**Result:** the concentration, in the units of `x`.

**It fails when:** `p` is not valid, `y` is not finite, or `y` is on or outside a plateau. The error names `y`. There is no number for such a reading.

### curveInverseU

**In plain words:** Gives the concentration for a reading and its standard uncertainty.

```java
Estimate curveInverseU(int curve, double[] p, double[] cov, double y, double sigmaY)
```

**Inputs:** the inputs of [curve_inverse](#curve_inverse), `cov` from [curve_covariance](#curve_covariance), and `sigma_y`, the standard uncertainty of the reading (finite, 0 or more).

**Result:** the concentration and its standard uncertainty. The rule is first order: `var(x) = (dx/dp)^T cov (dx/dp) + (sigma_y / f'(x))^2`. It is poor near a plateau.

**It fails when:** the inputs of [curve_inverse](#curve_inverse) are not valid, `cov` is too short or `sigma_y` is not valid.

### curveHalfResponse

**In plain words:** Gives the concentration where the curve is half way between its two plateaus.

```java
double curveHalfResponse(int curve, double[] p)
```

**Inputs:** `curve`; `p`.

**Result:** the concentration, always above 0. It is `c` for the four-parameter curve, `km` for Michaelis-Menten and `exp(ln c + ln(2^(1/g) - 1) / b)` for the five-parameter curve.

**It fails when:** `p` is not valid or the two plateaus are equal.

### curveHalfResponseU

**In plain words:** Gives the half-response concentration and its standard uncertainty.

```java
Estimate curveHalfResponseU(int curve, double[] p, double[] cov)
```

**Inputs:** the inputs of [curve_half_response](#curve_half_response), and `cov`.

**Result:** the concentration and `x * sqrt(h^T cov h)`, where `h` holds the slopes of `ln x` with respect to the parameters.

**It fails when:** the inputs of [curve_half_response](#curve_half_response) are not valid or `cov` is too short.

## bfgs, bfgsFd, lbfgs

`bfgs(FnGrad f, double[] x, Options o)` finds a minimum of a smooth function. `f.apply(x, g)` fills the gradient `g` and returns the value. `bfgsFd(FnN f, x, o)` needs no gradient. `lbfgs(f, x, history, o)` keeps `history` pairs. Set `gtol` in the options: the default is 0. `x` holds the best point after the call. The result is a `Minimum`. The `float` forms take `FnGradF32` and `FnNF32`. An invalid input throws `OptimSmallException`. An exception in `f` is thrown again after the C call.

```java
double[] x = {3, -2};
OptimSmall.Minimum m = OptimSmall.bfgs((v, g) -> { g[0] = 2 * v[0]; g[1] = 2 * v[1]; return v[0] * v[0] + v[1] * v[1]; },
    x, new OptimSmall.Options(0, 0, 0, 0, 1e-10, 0, 0));
// x is (0, 0) within 1e-9
```

Not in this language: lm_work_len nelder_mead_work_len powell_work_len nnls_work_len

## Fits with errors in x and in y

These methods fit a model to points that have an error in x and in y (orthogonal distance regression). The plain call is `odrFitModel(model, n, x, y, sigmaX, sigmaY, beta, options)`: `model` is `ODR_LINE`, `ODR_POLYNOMIAL` (degree 0 to 5), `ODR_EXPONENTIAL` (a exp(b x)), `ODR_POWER` (a x^b) or `ODR_CIRCLE`. `sigmaX` and `sigmaY` are the errors in the units of x and y. `beta` holds the start values and the fitted values after the call. The result is `OdrResult`: the sum of squares `s`, `scale`, `dof`, `iterations`, `evaluations`, `stop`, the corrections `delta` of x and the covariance `cov` of `beta`, row by row.

`odrFit(model, deriv, n, m, q, x, y, sigmaX, sigmaY, beta, options)` (`rm_optimsmall_odr_fit`) takes the model as a function `FnOdr` that fills the `q` values, and its derivatives as `FnOdrDeriv`. `odrFitFd` (`rm_optimsmall_odr_fit_fd`) needs no derivatives. `odrFitCov` (`rm_optimsmall_odr_fit_cov`) takes the covariance of the errors of each point. `odrFitImplicit` (`rm_optimsmall_odr_fit_implicit`) fits a model that is zero on the curve. `odrFixed` (`rm_optimsmall_odr_fixed`) keeps some parameters fixed and takes bounds. `odrWorkLen` (`rm_optimsmall_odr_work_len`) gives the work length; the other methods make the work space by themselves. Each fit method has a `float[]` form; the model functions still work on doubles. An invalid input throws `OptimSmallException`. An exception in a model is held, the C call ends with NaN values, and the exception is thrown again after the call.

```java
double[] beta = {5.0, -0.5};
OptimSmall.OdrResult r = OptimSmall.odrFitModel(OptimSmall.ODR_LINE, x.length, x, y, sx, sy, beta,
    new OptimSmall.Options(1e-14, 1e-14, 0.0, 1e-15, 1e-15, 200, 100000));
// beta is (5.4799, -0.4805) for the york case of tests/data/odr.tsv
```

The functions in the C names `rm_optimsmall_odr_fit_model` and `rm_optimsmall_odr_fit_model_f32` are `odrFitModel`.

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

Version 0.1: the first Java package. It has the functions of the library in the f64 and the f32 form, except the work-length functions (see "Not in this language").

More: [the Java directory on GitHub](https://github.com/ricemath/ricemath-optim-small/tree/main/java)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### bfgsWorkLen

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

### bfgsFdWorkLen

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

`long bfgsWorkLen(long n)` gives the BFGS workspace length, `n*n + 7*n`.
`long bfgsFdWorkLen(long n)` adds `n` entries for finite differences.
The units are scalars. Both call the C workspace helpers and return unsigned
`SIZE_MAX` (`-1L`) on overflow; `n` has the unsigned C `size_t` representation.
The high-level fit methods allocate their own workspace. `BfgsTest` checks these
helpers for each dimension in `tests/data/bfgs.tsv`, zero, and overflow.
