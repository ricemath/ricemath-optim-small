# optimsmall, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

The package `com.ricemath.optimsmall.kotlin` finds minima of functions and fits nonlinear least-squares models.
It is a thin layer over the Java package of this project. It has named arguments, default arguments and results with field names. It does no calculation of its own.

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.

## Install

You need Java 22 or newer on a desktop or a server. The package does not run on Android. Install the Java package first, with the Maven or Gradle line of the Java page. If the registry does not have this version, build it from the source folder with `javac` and `kotlinc`:

```sh
cargo build --release -p ricemath-optim-small-capi
mkdir -p out/java out/kotlin
javac --release 22 -d out/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp out/java -d out/kotlin $(find kotlin/src/main/kotlin -name '*.kt')
```

Put `out/java` and `out/kotlin` on your class path, with `kotlin-stdlib.jar` of your Kotlin install.
Start Java with `--enable-native-access=ALL-UNNAMED` and with `-Dricemath.optim-small.lib=<path of the C library>`; the library is in `target/release/`.
When the property is not set, the Java package looks for the C library in the way that the page [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) says.

## Example

```kotlin
import com.ricemath.optimsmall.kotlin.golden

fun main() {
    val r = golden({ x -> (x - 2) * (x - 2) }, 0.0, 5.0)
    println(String.format("x = %.6f, value = %.6f", r.x, r.value))
}
```

Output:

```text
x = 2.000000, value = 0.000000
```

The call has no `options` argument, so it uses the default options. To change one limit, use `options(maxEvals = 50)` and pass the result as `options = ...`.

## How to read an error

A call that the library rejects throws `OptimSmallException`. It is an unchecked exception.
`kind()` is an `ErrorKind`: `INVALID_INPUT`, `NON_FINITE_VALUE`, `ITERATION_LIMIT`, `NOT_POSITIVE_DEFINITE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` and `reason()` say which input is wrong and why. `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` hold a number, or null when the library gives none. `position()` is the place of the argument, counted from 0.

```kotlin
import com.ricemath.optimsmall.kotlin.OptimSmallException
import com.ricemath.optimsmall.kotlin.choleskyFactor

fun main() {
    try {
        choleskyFactor(doubleArrayOf(1.0, 2.0, 2.0, 1.0), 2)
    } catch (e: OptimSmallException) {
        println(e.kind())
    }
}
```

Output:

```text
NOT_POSITIVE_DEFINITE
```

If your own function throws, the solve stops and the same exception comes out of the call.

## How to read a result with a standard deviation

A call whose name ends in `U` gives an `Estimate`. It has two fields: `value` is the number and `sd` is its standard deviation (its standard uncertainty). You give the call the covariance of the fitted parameters, for example from `curveCovariance`. The `sd` is only as good as that covariance. The library gives no other note with the number. When an input is wrong, the call throws an error and gives no `Estimate`.

```kotlin
val e = curveValueU(LOGISTIC4, p, cov, 2.5)
println("${e.value} +- ${e.sd}")
```

## Types

- `Double` is the f64 form. A function with `Float` arguments is the f32 form of the same function.
- A function that you give is a Kotlin function type, for example `(Double) -> Double`. A function with `FloatArray` arguments takes the f32 form of it.
- `options(...)` makes the tolerances and the limits; each argument that you leave out has the default. `optionsF32(...)` has the f32 defaults.
- A function that has an array as input and output changes the array in place.
- Results are the Java records: read a field by its name, for example `r.x` and `r.value`.
- The calls are safe to use from more than one thread. Each call keeps its memory only until it returns.

## Functions

Each line of the table is one function. The `Float` form shares the line of the `Double` form: the types show as `Double or Float`. The values have no unit of their own: they have the unit of your function and of your data.

<!-- functions:begin -->

| Function | Inputs | Result |
| --- | --- | --- |
| `odrWorkLen` | `n`: Int, the number of points; `p`: Int, the number of parameters; `m`: Int, the number of x values of a point; `q`: Int, the number of model values of a point | `Long`: the length |
| `odrFit` | `model`: (DoubleArray, DoubleArray, DoubleArray) -> Unit, the model; `deriv`: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, the derivatives of the model; `n`: Int, the number of points; `m`: Int, the number of x values of a point; `q`: Int, the number of model values of a point; `x`: DoubleArray or FloatArray, the x values, n rows of m; `y`: DoubleArray or FloatArray, the y values, n rows of q; `sigmaX`: DoubleArray or FloatArray, the errors of x, as many as x; `sigmaY`: DoubleArray or FloatArray, the errors of y, as many as y; `beta`: DoubleArray or FloatArray, the start parameters; they hold the fitted parameters after the call; `options`: Options, the options | `OdrResult`: the result |
| `odrFitFd` | `model`: (DoubleArray, DoubleArray, DoubleArray) -> Unit, the model; `n`: Int, the number of points; `m`: Int, the number of x values of a point; `q`: Int, the number of model values of a point; `x`: DoubleArray or FloatArray, the x values, n rows of m; `y`: DoubleArray or FloatArray, the y values, n rows of q; `sigmaX`: DoubleArray or FloatArray, the errors of x; `sigmaY`: DoubleArray or FloatArray, the errors of y; `beta`: DoubleArray or FloatArray, the start parameters; they hold the fitted parameters after the call; `options`: Options, the options | `OdrResult`: the result |
| `odrFitCov` | `model`: (DoubleArray, DoubleArray, DoubleArray) -> Unit, the model; `deriv`: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, the derivatives of the model; `n`: Int, the number of points; `m`: Int, the number of x values of a point; `q`: Int, the number of model values of a point; `x`: DoubleArray or FloatArray, the x values, n rows of m; `y`: DoubleArray or FloatArray, the y values, n rows of q; `errCov`: DoubleArray or FloatArray, the covariance of the errors, one block for each point; `beta`: DoubleArray or FloatArray, the start parameters; they hold the fitted parameters after the call; `options`: Options, the options | `OdrResult`: the result |
| `odrFitImplicit` | `model`: (DoubleArray, DoubleArray, DoubleArray) -> Unit, the model; `deriv`: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, the derivatives of the model; `n`: Int, the number of points; `m`: Int, the number of x values of a point; `q`: Int, the number of model values of a point; `x`: DoubleArray or FloatArray, the x values, n rows of m; `y`: DoubleArray or FloatArray, the y values, n rows of q; `sigmaX`: DoubleArray or FloatArray, the errors of x; `sigmaY`: DoubleArray or FloatArray, the errors of y; `beta`: DoubleArray or FloatArray, the start parameters; they hold the fitted parameters after the call; `options`: Options, the options | `OdrResult`: the result |
| `odrFixed` | `model`: (DoubleArray, DoubleArray, DoubleArray) -> Unit, the model; `deriv`: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, the derivatives of the model; `n`: Int, the number of points; `m`: Int, the number of x values of a point; `q`: Int, the number of model values of a point; `x`: DoubleArray or FloatArray, the x values, n rows of m; `y`: DoubleArray or FloatArray, the y values, n rows of q; `sigmaX`: DoubleArray or FloatArray, the errors of x; `sigmaY`: DoubleArray or FloatArray, the errors of y; `fixed`: BooleanArray, one flag for each parameter: true keeps the start value; `lower`: DoubleArray or FloatArray, the lower bounds of the parameters; `upper`: DoubleArray or FloatArray, the upper bounds of the parameters; `beta`: DoubleArray or FloatArray, the start parameters; they hold the fitted parameters after the call; `options`: Options, the options | `OdrResult`: the result |
| `odrFitModel` | `model`: Int, the model number: `ODR_LINE`, `ODR_POLYNOMIAL`, `ODR_EXPONENTIAL`, `ODR_POWER` or `ODR_CIRCLE`; `n`: Int, the number of points; `x`: DoubleArray or FloatArray, the x values; `y`: DoubleArray or FloatArray, the y values; `sigmaX`: DoubleArray or FloatArray, the errors of x; `sigmaY`: DoubleArray or FloatArray, the errors of y; `beta`: DoubleArray or FloatArray, the start parameters; they hold the fitted parameters after the call; `options`: Options, the options | `OdrResult`: the result |
| `bfgsWorkLen` | `n`: Long, number of variables, interpreted as an unsigned C size | `Long`: workspace length, or unsigned SIZE_MAX (-1L) on overflow |
| `bfgsFdWorkLen` | `n`: Long, number of variables, interpreted as an unsigned C size | `Long`: workspace length, or unsigned SIZE_MAX (-1L) on overflow |
| `curveWorkLen` | `curve`: Int, the curve code, `LOGISTIC4`, `LOGISTIC5` or `MICHAELIS_MENTEN`; `m`: Int, the number of readings | `Long`: the length, or 0 when the curve code is unknown |
| `curveValue` | `curve`: Int, the curve code; `p`: DoubleArray or FloatArray, the parameters of the curve; `x`: Double or Float, the concentration, above zero | `Double or Float`: the response |
| `curveGradient` | `curve`: Int, the curve code; `p`: DoubleArray or FloatArray, the parameters of the curve; `x`: Double or Float, the concentration, above zero | `CurveGradient`: the value and the derivatives |
| `curveStart` | `curve`: Int, the curve code; `x`: DoubleArray or FloatArray, the concentrations; `y`: DoubleArray or FloatArray, the responses | `DoubleArray or FloatArray`: the start parameters |
| `curveFit` | `curve`: Int, the curve code; `x`: DoubleArray or FloatArray, the concentrations; `y`: DoubleArray or FloatArray, the responses; `weights`: DoubleArray or FloatArray, the weights, one for each reading, 1 / s squared; `p`: DoubleArray or FloatArray, the start parameters; they hold the fitted parameters after the call; `options`: Options, the options | `Minimum`: the result |
| `curveCovariance` | `curve`: Int, the curve code; `x`: DoubleArray or FloatArray, the concentrations of the fit; `weights`: DoubleArray or FloatArray, the weights of the fit; `p`: DoubleArray or FloatArray, the fitted parameters; `cost`: Double or Float, the value of the fit, half the weighted sum of squares | `DoubleArray or FloatArray`: the covariance matrix, row by row |
| `curveValueU` | `curve`: Int, the curve code; `p`: DoubleArray or FloatArray, the fitted parameters; `cov`: DoubleArray or FloatArray, the covariance matrix of the parameters, row by row; `x`: Double or Float, the concentration | `Estimate`: the value and its standard uncertainty |
| `curveInverse` | `curve`: Int, the curve code; `p`: DoubleArray or FloatArray, the parameters of the curve; `y`: Double or Float, the response, inside the two plateaus | `Double or Float`: the concentration |
| `curveInverseU` | `curve`: Int, the curve code; `p`: DoubleArray or FloatArray, the fitted parameters; `cov`: DoubleArray or FloatArray, the covariance matrix of the parameters, row by row; `y`: Double or Float, the response; `sigmaY`: Double or Float, the standard uncertainty of the response | `Estimate`: the concentration and its standard uncertainty |
| `curveHalfResponse` | `curve`: Int, the curve code; `p`: DoubleArray or FloatArray, the parameters of the curve | `Double or Float`: the concentration at half response |
| `curveHalfResponseU` | `curve`: Int, the curve code; `p`: DoubleArray or FloatArray, the fitted parameters; `cov`: DoubleArray or FloatArray, the covariance matrix of the parameters, row by row | `Estimate`: the concentration and its standard uncertainty |
| `version` | none | `String`: the version text |
| `optionsDefault` | none | `Options`: the options |
| `optionsDefaultF32` | none | `Options`: the options |
| `golden` | `f`: (Double) -> Double or (Float) -> Float, the function; `a`: Double or Float, one end of the interval; `b`: Double or Float, the other end of the interval; `options`: Options, the options | `Scalar`: the result |
| `brentMin` | `f`: (Double) -> Double or (Float) -> Float, the function; `a`: Double or Float, one end of the interval; `b`: Double or Float, the other end of the interval; `options`: Options, the options | `Scalar`: the result |
| `bracketMin` | `f`: (Double) -> Double or (Float) -> Float, the function; `a`: Double or Float, the first start point; `b`: Double or Float, the second start point; `options`: Options, the options | `Bracket`: the bracket |
| `nnlsCovariance` | `a`: DoubleArray or FloatArray, the matrix, m by n, row by row; `m`: Int, the number of rows; `n`: Int, the number of unknowns, 1 to 64; `x`: DoubleArray or FloatArray, the unknowns of the fit; `residualNorm`: Double or Float, the residual norm of the fit | `DoubleArray or FloatArray`: the covariance, n by n, row by row |
| `nnls` | `a`: DoubleArray or FloatArray, the matrix, m by n, row by row; `m`: Int, the number of rows; `n`: Int, the number of unknowns, 1 to 64; `b`: DoubleArray or FloatArray, the m measured values | `NnlsResult or NnlsResultF32`: the unknowns and the residual norm |
| `nnlsWeighted` | `a`: DoubleArray or FloatArray, the matrix, m by n, row by row; `m`: Int, the number of rows; `n`: Int, the number of unknowns, 1 to 64; `b`: DoubleArray or FloatArray, the m measured values; `sigma`: DoubleArray or FloatArray, the sigma values, one per row | `NnlsResult or NnlsResultF32`: the unknowns and the residual norm |
| `boundedLeastSquares` | `a`: DoubleArray or FloatArray, the matrix, m by n, row by row; `m`: Int, the number of rows; `n`: Int, the number of unknowns, 1 to 64; `b`: DoubleArray or FloatArray, the m measured values; `lower`: DoubleArray or FloatArray, the lower values, one per unknown; `upper`: DoubleArray or FloatArray, the upper values, one per unknown | `NnlsResult or NnlsResultF32`: the unknowns and the residual norm |
| `nnlsWithSumConstraint` | `a`: DoubleArray or FloatArray, the matrix, m by n, row by row; `m`: Int, the number of rows; `n`: Int, the number of unknowns, 1 to 64; `b`: DoubleArray or FloatArray, the m measured values; `total`: Double or Float, the wanted sum of the unknowns | `NnlsResult or NnlsResultF32`: the unknowns and the residual norm |
| `choleskyFactor` | `a`: DoubleArray or FloatArray, the matrix, row by row, n by n; it is changed in place; `n`: Int, the size of the matrix | none (changes the array) |
| `choleskySolve` | `l`: DoubleArray or FloatArray, the Cholesky factor, n by n; `n`: Int, the size of the matrix; `b`: DoubleArray or FloatArray, the right side; it is changed in place | none (changes the array) |
| `choleskyLogdet` | `l`: DoubleArray or FloatArray, the Cholesky factor, n by n; `n`: Int, the size of the matrix | `Double or Float`: the log determinant of the matrix |
| `choleskyInverse` | `l`: DoubleArray or FloatArray, the Cholesky factor, n by n; `n`: Int, the size of the matrix | `DoubleArray or FloatArray`: the inverse, row by row |
| `choleskyRank1Update` | `l`: DoubleArray or FloatArray, the Cholesky factor, n by n; it is changed in place; `n`: Int, the size of the matrix; `v`: DoubleArray or FloatArray, the vector; the library uses it as work space and changes it | none (changes the array) |
| `covariance` | `jac`: DoubleArray or FloatArray, the Jacobian, m by n, row by row; `m`: Int, the number of residuals; `n`: Int, the number of parameters; `cost`: Double or Float, the cost at the solution | `DoubleArray or FloatArray`: the covariance, n by n, row by row |
| `covarianceUnscaled` | `jac`: DoubleArray or FloatArray, the Jacobian, m by n, row by row; `m`: Int, the number of residuals; `n`: Int, the number of parameters | `DoubleArray or FloatArray`: the covariance, n by n, row by row |
| `standardErrors` | `cov`: DoubleArray or FloatArray, the covariance, n by n; `n`: Int, the number of parameters | `DoubleArray or FloatArray`: the n standard errors |
| `correlation` | `cov`: DoubleArray or FloatArray, the covariance, n by n; `n`: Int, the number of parameters | `DoubleArray or FloatArray`: the correlation, n by n, row by row |
| `gradientFd` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the point; the library may change it and restores it | `Evaluated`: the gradient and the number of evaluations |
| `gradientRichardson` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the point; the library may change it and restores it | `Evaluated`: the gradient and the number of evaluations |
| `derivativeRichardson` | `f`: (Double) -> Double or (Float) -> Float, the function; `x`: Double or Float, the point | `Derivative`: the derivative and the number of evaluations |
| `hessianFd` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the point; the library may change it and restores it | `Evaluated`: the Hessian, n by n, row by row, and the number of evaluations |
| `jacobianFd` | `f`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function; it fills m residuals; `x`: DoubleArray or FloatArray, the point; the library may change it and restores it; `r0`: DoubleArray or FloatArray, the residuals at x, m entries | `Evaluated`: the Jacobian, m by n, row by row, and the number of evaluations |
| `bfgs` | `f`: (DoubleArray, DoubleArray) -> Double or (FloatArray, FloatArray) -> Float, the function: it fills the gradient and returns the value; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `options`: Options, the options; set gtol, the default is 0 | `Minimum`: the result |
| `bfgsFd` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `options`: Options, the options; set gtol, the default is 0 | `Minimum`: the result |
| `lbfgs` | `f`: (DoubleArray, DoubleArray) -> Double or (FloatArray, FloatArray) -> Float, the function: it fills the gradient and returns the value; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `history`: Int, the number of stored pairs; `options`: Options, the options; set gtol, the default is 0 | `Minimum`: the result |
| `nelderMead` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `options`: Options, the options | `Minimum`: the result |
| `nelderMeadBounded` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `lower`: DoubleArray or FloatArray, the lower bound of each entry; `upper`: DoubleArray or FloatArray, the upper bound of each entry; `options`: Options, the options | `Minimum`: the result |
| `powell` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `options`: Options, the options | `Minimum`: the result |
| `powellBounded` | `f`: (DoubleArray) -> Double or (FloatArray) -> Float, the function; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `lower`: DoubleArray or FloatArray, the lower bound of each entry; `upper`: DoubleArray or FloatArray, the upper bound of each entry; `options`: Options, the options | `Minimum`: the result |
| `levenbergMarquardt` | `residual`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function that fills the m residuals; `jacobian`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function that fills the m by n Jacobian, row by row; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `m`: Int, the number of residuals; `options`: Options, the options | `Minimum`: the result |
| `levenbergMarquardtFd` | `residual`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function that fills the m residuals; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `m`: Int, the number of residuals; `options`: Options, the options | `Minimum`: the result |
| `levenbergMarquardtWeighted` | `residual`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function that fills the m residuals; `jacobian`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function that fills the m by n Jacobian, row by row; `weights`: DoubleArray or FloatArray, the m weights; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `m`: Int, the number of residuals; `options`: Options, the options | `Minimum`: the result |
| `levenbergMarquardtRobust` | `residual`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function that fills the m residuals; `jacobian`: (DoubleArray, DoubleArray) -> Unit or (FloatArray, FloatArray) -> Unit, the function that fills the m by n Jacobian, row by row; `loss`: Int, the loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy; `fScale`: Double or Float, the scale of the residuals for the loss; `x`: DoubleArray or FloatArray, the start point; it holds the best point after the call; `m`: Int, the number of residuals; `options`: Options, the options | `Minimum`: the result |
| `options` | `xtolAbs`, `xtolRel`, `ftolAbs`, `ftolRel`, `gtol`, `maxIter` and `maxEvals`: Double, the tolerances; Int, the limits (each has the default of the library) | `Options`: the options |
| `optionsF32` | `xtolAbs`, `xtolRel`, `ftolAbs`, `ftolRel`, `gtol`, `maxIter` and `maxEvals`: the same fields, with the f32 defaults | `Options`: the options |

### odrWorkLen

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need.

```kotlin
fun odrWorkLen(n: Int, p: Int, m: Int, q: Int): Long
```

### odrFit

**In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.

```kotlin
fun odrFit(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: DoubleArray, y: DoubleArray, sigmaX: DoubleArray, sigmaY: DoubleArray, beta: DoubleArray, options: Options = OptimSmall.optionsDefault()): OdrResult
fun odrFit(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: FloatArray, y: FloatArray, sigmaX: FloatArray, sigmaY: FloatArray, beta: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): OdrResult
```

### odrFitFd

**In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.

```kotlin
fun odrFitFd(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: DoubleArray, y: DoubleArray, sigmaX: DoubleArray, sigmaY: DoubleArray, beta: DoubleArray, options: Options = OptimSmall.optionsDefault()): OdrResult
fun odrFitFd(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: FloatArray, y: FloatArray, sigmaX: FloatArray, sigmaY: FloatArray, beta: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): OdrResult
```

### odrFitCov

**In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.

```kotlin
fun odrFitCov(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: DoubleArray, y: DoubleArray, errCov: DoubleArray, beta: DoubleArray, options: Options = OptimSmall.optionsDefault()): OdrResult
fun odrFitCov(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: FloatArray, y: FloatArray, errCov: FloatArray, beta: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): OdrResult
```

### odrFitImplicit

**In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.

```kotlin
fun odrFitImplicit(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: DoubleArray, y: DoubleArray, sigmaX: DoubleArray, sigmaY: DoubleArray, beta: DoubleArray, options: Options = OptimSmall.optionsDefault()): OdrResult
fun odrFitImplicit(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: FloatArray, y: FloatArray, sigmaX: FloatArray, sigmaY: FloatArray, beta: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): OdrResult
```

### odrFixed

**In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.

```kotlin
fun odrFixed(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: DoubleArray, y: DoubleArray, sigmaX: DoubleArray, sigmaY: DoubleArray, fixed: BooleanArray, lower: DoubleArray, upper: DoubleArray, beta: DoubleArray, options: Options = OptimSmall.optionsDefault()): OdrResult
fun odrFixed(model: (DoubleArray, DoubleArray, DoubleArray) -> Unit, deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit, n: Int, m: Int, q: Int, x: FloatArray, y: FloatArray, sigmaX: FloatArray, sigmaY: FloatArray, fixed: BooleanArray, lower: FloatArray, upper: FloatArray, beta: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): OdrResult
```

### odrFitModel

```kotlin
fun odrFitModel(model: Int, n: Int, x: DoubleArray, y: DoubleArray, sigmaX: DoubleArray, sigmaY: DoubleArray, beta: DoubleArray, options: Options = OptimSmall.optionsDefault()): OdrResult
fun odrFitModel(model: Int, n: Int, x: FloatArray, y: FloatArray, sigmaX: FloatArray, sigmaY: FloatArray, beta: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): OdrResult
```

### bfgsWorkLen

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

```kotlin
fun bfgsWorkLen(n: Long): Long
```

### bfgsFdWorkLen

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

```kotlin
fun bfgsFdWorkLen(n: Long): Long
```

### curveWorkLen

**In plain words:** Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points.

```kotlin
fun curveWorkLen(curve: Int, m: Int): Long
```

### curveValue

**In plain words:** Gives the response of the curve at one concentration.

```kotlin
fun curveValue(curve: Int, p: DoubleArray, x: Double): Double
fun curveValue(curve: Int, p: FloatArray, x: Float): Float
```

### curveGradient

**In plain words:** Gives the response and its slope with respect to each parameter.

```kotlin
fun curveGradient(curve: Int, p: DoubleArray, x: Double): CurveGradient
fun curveGradient(curve: Int, p: FloatArray, x: Float): CurveGradient
```

### curveStart

**In plain words:** Finds start values for a fit from the data itself.

```kotlin
fun curveStart(curve: Int, x: DoubleArray, y: DoubleArray): DoubleArray
fun curveStart(curve: Int, x: FloatArray, y: FloatArray): FloatArray
```

### curveFit

**In plain words:** Fits the curve to your readings by weighted least squares.

```kotlin
fun curveFit(curve: Int, x: DoubleArray, y: DoubleArray, weights: DoubleArray, p: DoubleArray, options: Options = OptimSmall.optionsDefault()): Minimum
fun curveFit(curve: Int, x: FloatArray, y: FloatArray, weights: FloatArray, p: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### curveCovariance

**In plain words:** Gives the error bars of the fitted parameters.

```kotlin
fun curveCovariance(curve: Int, x: DoubleArray, weights: DoubleArray, p: DoubleArray, cost: Double): DoubleArray
fun curveCovariance(curve: Int, x: FloatArray, weights: FloatArray, p: FloatArray, cost: Float): FloatArray
```

### curveValueU

**In plain words:** Gives the response of the fitted curve and its standard uncertainty.

```kotlin
fun curveValueU(curve: Int, p: DoubleArray, cov: DoubleArray, x: Double): Estimate
fun curveValueU(curve: Int, p: FloatArray, cov: FloatArray, x: Float): Estimate
```

### curveInverse

**In plain words:** Gives the concentration that makes a given reading.

```kotlin
fun curveInverse(curve: Int, p: DoubleArray, y: Double): Double
fun curveInverse(curve: Int, p: FloatArray, y: Float): Float
```

### curveInverseU

**In plain words:** Gives the concentration for a reading and its standard uncertainty.

```kotlin
fun curveInverseU(curve: Int, p: DoubleArray, cov: DoubleArray, y: Double, sigmaY: Double): Estimate
fun curveInverseU(curve: Int, p: FloatArray, cov: FloatArray, y: Float, sigmaY: Float): Estimate
```

### curveHalfResponse

**In plain words:** Gives the concentration where the curve is half way between its two plateaus.

```kotlin
fun curveHalfResponse(curve: Int, p: DoubleArray): Double
fun curveHalfResponse(curve: Int, p: FloatArray): Float
```

### curveHalfResponseU

**In plain words:** Gives the half-response concentration and its standard uncertainty.

```kotlin
fun curveHalfResponseU(curve: Int, p: DoubleArray, cov: DoubleArray): Estimate
fun curveHalfResponseU(curve: Int, p: FloatArray, cov: FloatArray): Estimate
```

### version

```kotlin
fun version(): String
```

### optionsDefault

```kotlin
fun optionsDefault(): Options
```

### optionsDefaultF32

```kotlin
fun optionsDefaultF32(): Options
```

### golden

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

```kotlin
fun golden(f: (Double) -> Double, a: Double, b: Double, options: Options = OptimSmall.optionsDefault()): Scalar
fun golden(f: (Float) -> Float, a: Float, b: Float, options: Options = OptimSmall.optionsDefaultF32()): Scalar
```

### brentMin

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

```kotlin
fun brentMin(f: (Double) -> Double, a: Double, b: Double, options: Options = OptimSmall.optionsDefault()): Scalar
fun brentMin(f: (Float) -> Float, a: Float, b: Float, options: Options = OptimSmall.optionsDefaultF32()): Scalar
```

### bracketMin

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

```kotlin
fun bracketMin(f: (Double) -> Double, a: Double, b: Double, options: Options = OptimSmall.optionsDefault()): Bracket
fun bracketMin(f: (Float) -> Float, a: Float, b: Float, options: Options = OptimSmall.optionsDefaultF32()): Bracket
```

### nnlsCovariance

**In plain words:** Gives the uncertainty of the amounts that [nnls](#nnls) left above zero. This is the covariance for a fixed free set: an unknown held at zero has no symmetric uncertainty, and near a bound the true spread is cut off. For that case repeat the fit on noisy copies of the data (Monte Carlo).

```kotlin
fun nnlsCovariance(a: DoubleArray, m: Int, n: Int, x: DoubleArray, residualNorm: Double): DoubleArray
fun nnlsCovariance(a: FloatArray, m: Int, n: Int, x: FloatArray, residualNorm: Float): FloatArray
```

### nnls

**In plain words:** Finds the best non-negative amounts `x` so that `A x` is close to `b`. Use it for shares of components, activities or mixing fractions.

```kotlin
fun nnls(a: DoubleArray, m: Int, n: Int, b: DoubleArray): NnlsResult
fun nnls(a: FloatArray, m: Int, n: Int, b: FloatArray): NnlsResultF32
```

### nnlsWeighted

**In plain words:** Like [nnls](#nnls), when each measurement has its own standard deviation.

```kotlin
fun nnlsWeighted(a: DoubleArray, m: Int, n: Int, b: DoubleArray, sigma: DoubleArray): NnlsResult
fun nnlsWeighted(a: FloatArray, m: Int, n: Int, b: FloatArray, sigma: FloatArray): NnlsResultF32
```

### boundedLeastSquares

**In plain words:** Finds the best amounts `x` with `lower <= x <= upper` for each unknown. A bound may be infinite.

```kotlin
fun boundedLeastSquares(a: DoubleArray, m: Int, n: Int, b: DoubleArray, lower: DoubleArray, upper: DoubleArray): NnlsResult
fun boundedLeastSquares(a: FloatArray, m: Int, n: Int, b: FloatArray, lower: FloatArray, upper: FloatArray): NnlsResultF32
```

### nnlsWithSumConstraint

**In plain words:** Finds non-negative shares that add up to `total`.

```kotlin
fun nnlsWithSumConstraint(a: DoubleArray, m: Int, n: Int, b: DoubleArray, total: Double): NnlsResult
fun nnlsWithSumConstraint(a: FloatArray, m: Int, n: Int, b: FloatArray, total: Float): NnlsResultF32
```

### choleskyFactor

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

```kotlin
fun choleskyFactor(a: DoubleArray, n: Int)
fun choleskyFactor(a: FloatArray, n: Int)
```

### choleskySolve

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

```kotlin
fun choleskySolve(l: DoubleArray, n: Int, b: DoubleArray)
fun choleskySolve(l: FloatArray, n: Int, b: FloatArray)
```

### choleskyLogdet

```kotlin
fun choleskyLogdet(l: DoubleArray, n: Int): Double
fun choleskyLogdet(l: FloatArray, n: Int): Float
```

### choleskyInverse

```kotlin
fun choleskyInverse(l: DoubleArray, n: Int): DoubleArray
fun choleskyInverse(l: FloatArray, n: Int): FloatArray
```

### choleskyRank1Update

```kotlin
fun choleskyRank1Update(l: DoubleArray, n: Int, v: DoubleArray)
fun choleskyRank1Update(l: FloatArray, n: Int, v: FloatArray)
```

### covariance

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

```kotlin
fun covariance(jac: DoubleArray, m: Int, n: Int, cost: Double): DoubleArray
fun covariance(jac: FloatArray, m: Int, n: Int, cost: Float): FloatArray
```

### covarianceUnscaled

```kotlin
fun covarianceUnscaled(jac: DoubleArray, m: Int, n: Int): DoubleArray
fun covarianceUnscaled(jac: FloatArray, m: Int, n: Int): FloatArray
```

### standardErrors

```kotlin
fun standardErrors(cov: DoubleArray, n: Int): DoubleArray
fun standardErrors(cov: FloatArray, n: Int): FloatArray
```

### correlation

```kotlin
fun correlation(cov: DoubleArray, n: Int): DoubleArray
fun correlation(cov: FloatArray, n: Int): FloatArray
```

### gradientFd

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

```kotlin
fun gradientFd(f: (DoubleArray) -> Double, x: DoubleArray): Evaluated
fun gradientFd(f: (FloatArray) -> Float, x: FloatArray): Evaluated
```

### gradientRichardson

**In plain words:** Finds the slopes of a rule with several inputs, at one point, with a method that is more exact than `gradient_fd`. Use it when `gradient_fd` is not exact enough.

```kotlin
fun gradientRichardson(f: (DoubleArray) -> Double, x: DoubleArray): Evaluated
fun gradientRichardson(f: (FloatArray) -> Float, x: FloatArray): Evaluated
```

### derivativeRichardson

**In plain words:** Finds the slope of a rule with one input, at one point, with a method that is more exact than a plain difference. Use it to check a slope or to feed a method that needs a slope.

```kotlin
fun derivativeRichardson(f: (Double) -> Double, x: Double): Derivative
fun derivativeRichardson(f: (Float) -> Float, x: Float): Derivative
```

### hessianFd

**In plain words:** Finds how fast the slopes of a rule change, at one point. The answer is a square table with one row and one column for each input. Use it to see how sharp a valley is.

```kotlin
fun hessianFd(f: (DoubleArray) -> Double, x: DoubleArray): Evaluated
fun hessianFd(f: (FloatArray) -> Float, x: FloatArray): Evaluated
```

### jacobianFd

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

```kotlin
fun jacobianFd(f: (DoubleArray, DoubleArray) -> Unit, x: DoubleArray, r0: DoubleArray): Evaluated
fun jacobianFd(f: (FloatArray, FloatArray) -> Unit, x: FloatArray, r0: FloatArray): Evaluated
```

### bfgs

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

```kotlin
fun bfgs(f: (DoubleArray, DoubleArray) -> Double, x: DoubleArray, options: Options = OptimSmall.optionsDefault()): Minimum
fun bfgs(f: (FloatArray, FloatArray) -> Float, x: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### bfgsFd

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

```kotlin
fun bfgsFd(f: (DoubleArray) -> Double, x: DoubleArray, options: Options = OptimSmall.optionsDefault()): Minimum
fun bfgsFd(f: (FloatArray) -> Float, x: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### lbfgs

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

```kotlin
fun lbfgs(f: (DoubleArray, DoubleArray) -> Double, x: DoubleArray, history: Int, options: Options = OptimSmall.optionsDefault()): Minimum
fun lbfgs(f: (FloatArray, FloatArray) -> Float, x: FloatArray, history: Int, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### nelderMead

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

```kotlin
fun nelderMead(f: (DoubleArray) -> Double, x: DoubleArray, options: Options = OptimSmall.optionsDefault()): Minimum
fun nelderMead(f: (FloatArray) -> Float, x: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### nelderMeadBounded

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes.

```kotlin
fun nelderMeadBounded(f: (DoubleArray) -> Double, x: DoubleArray, lower: DoubleArray, upper: DoubleArray, options: Options = OptimSmall.optionsDefault()): Minimum
fun nelderMeadBounded(f: (FloatArray) -> Float, x: FloatArray, lower: FloatArray, upper: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### powell

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

```kotlin
fun powell(f: (DoubleArray) -> Double, x: DoubleArray, options: Options = OptimSmall.optionsDefault()): Minimum
fun powell(f: (FloatArray) -> Float, x: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### powellBounded

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes. It often needs fewer calls than `nelder_mead_bounded` on smooth rules.

```kotlin
fun powellBounded(f: (DoubleArray) -> Double, x: DoubleArray, lower: DoubleArray, upper: DoubleArray, options: Options = OptimSmall.optionsDefault()): Minimum
fun powellBounded(f: (FloatArray) -> Float, x: FloatArray, lower: FloatArray, upper: FloatArray, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### levenbergMarquardt

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

```kotlin
fun levenbergMarquardt(residual: (DoubleArray, DoubleArray) -> Unit, jacobian: (DoubleArray, DoubleArray) -> Unit, x: DoubleArray, m: Int, options: Options = OptimSmall.optionsDefault()): Minimum
fun levenbergMarquardt(residual: (FloatArray, FloatArray) -> Unit, jacobian: (FloatArray, FloatArray) -> Unit, x: FloatArray, m: Int, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### levenbergMarquardtFd

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

```kotlin
fun levenbergMarquardtFd(residual: (DoubleArray, DoubleArray) -> Unit, x: DoubleArray, m: Int, options: Options = OptimSmall.optionsDefault()): Minimum
fun levenbergMarquardtFd(residual: (FloatArray, FloatArray) -> Unit, x: FloatArray, m: Int, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### levenbergMarquardtWeighted

**In plain words:** Fits a model to measurements when some measurements are more sure than others. Each measurement gets a weight. A high weight makes the fit follow that measurement more.

```kotlin
fun levenbergMarquardtWeighted(residual: (DoubleArray, DoubleArray) -> Unit, jacobian: (DoubleArray, DoubleArray) -> Unit, weights: DoubleArray, x: DoubleArray, m: Int, options: Options = OptimSmall.optionsDefault()): Minimum
fun levenbergMarquardtWeighted(residual: (FloatArray, FloatArray) -> Unit, jacobian: (FloatArray, FloatArray) -> Unit, weights: FloatArray, x: FloatArray, m: Int, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### levenbergMarquardtRobust

**In plain words:** Fits a model to measurements when a few measurements are wrong. A loss rule makes the large misses count less, so a wrong measurement pulls the fit less.

```kotlin
fun levenbergMarquardtRobust(residual: (DoubleArray, DoubleArray) -> Unit, jacobian: (DoubleArray, DoubleArray) -> Unit, loss: Int, fScale: Double, x: DoubleArray, m: Int, options: Options = OptimSmall.optionsDefault()): Minimum
fun levenbergMarquardtRobust(residual: (FloatArray, FloatArray) -> Unit, jacobian: (FloatArray, FloatArray) -> Unit, loss: Int, fScale: Float, x: FloatArray, m: Int, options: Options = OptimSmall.optionsDefaultF32()): Minimum
```

### options

Makes the options of a search. Each argument that you leave out has the default.

```kotlin
fun options(xtolAbs: Double, xtolRel: Double, ftolAbs: Double, ftolRel: Double,
    gtol: Double, maxIter: Int, maxEvals: Int): Options
```

### optionsF32

Makes the options of a search with the defaults of the f32 form.

```kotlin
fun optionsF32(xtolAbs: Double, xtolRel: Double, ftolAbs: Double, ftolRel: Double,
    gtol: Double, maxIter: Int, maxEvals: Int): Options
```

Not in this language: error_kind, error_kind_name, nelder_mead_work_len, powell_work_len, bfgs_work_len, bfgs_fd_work_len, lbfgs_work_len, lm_work_len, lm_robust_work_len, nnls_work_len, curve_inverse_batch, curve_value_batch, bracket_min_ratio, bracket_min_i64, brent_min_ratio, brent_min_i64, golden_ratio, golden_i64, derivative_richardson_ratio, derivative_richardson_i64.

<!-- functions:end -->

## Release notes

Version 0.1: the first Kotlin package. It has the functions of the Java package, with named and default arguments.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
