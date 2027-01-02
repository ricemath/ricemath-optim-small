# optimsmall, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

optimsmall finds the lowest point of a curve or a function, fits a model to measurements, and helps with the matrices and the slopes that those jobs need. The C# assembly `RiceMath.OptimSmall` calls the same native library as every other language of this project, so the answers agree.

Every function has an f64 form that uses `double` and an f32 form that uses `float`. Methods that take a function use a delegate. Slices are `Span<T>` or `ReadOnlySpan<T>`. A result that has several numbers is a `readonly record struct`.

## Install

Add the package to a project with this command:

```text
dotnet add package RiceMath.OptimSmall
```

This repository builds the package and tests it. The workflow `.github/workflows/nuget.yml` uploads the artifact `nuget-package`.

The package carries one native library for each of these platforms, at `runtimes/<rid>/native/`: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The loader finds that file with no setting.

You can also build from the source:

```text
cargo build --release -p ricemath-optim-small-capi
dotnet build csharp/src/RiceMath.OptimSmall.csproj
dotnet add reference csharp/src/RiceMath.OptimSmall.csproj
```

Set the environment variable `RICEMATH_OPTIM_SMALL_LIB` to the file of the C library that the first command builds (in `target/release/`) when you use the project reference. On a platform the package does not carry, build the library the same way and set that variable.

The assembly finds the native library in this order:

1. The file named by the environment variable `RICEMATH_OPTIM_SMALL_LIB`.
2. The library of the package, in `runtimes/<rid>/native/` or next to the assembly.
3. The system search path.

When none works, the exception names the variable `RICEMATH_OPTIM_SMALL_LIB` and the file name that it expects: `libricemath_optim_small_capi.so` on Linux, `libricemath_optim_small_capi.dylib` on macOS, `ricemath_optim_small_capi.dll` on Windows.

## Example

The test `readme example` in `csharp/tests/Program.cs` runs this call.

```csharp
using RiceMath.OptimSmall;

var options = OptimSmall.OptionsDefault();
Scalar r = OptimSmall.Golden(x => (x - 2) * (x - 2), 0.0, 5.0, options);
Console.WriteLine($"x = {r.X:F6}, value = {r.Value:F6}");
```

Output:

```text
x = 2.000000, value = 0.000000
```

The same call in F#:

```fsharp
open RiceMath.OptimSmall

let options = OptimSmall.OptionsDefault()
let r = OptimSmall.Golden(Fn1(fun x -> (x - 2.0) * (x - 2.0)), 0.0, 5.0, options)
printfn "x = %.6f, value = %.6f" r.X r.Value
```

The same call in Visual Basic:

```vb
Imports System

Module Example
    Sub Main()
        Dim options = RiceMath.OptimSmall.OptimSmall.OptionsDefault()
        Dim r = RiceMath.OptimSmall.OptimSmall.Golden(Function(x As Double) (x - 2) * (x - 2), 0.0, 5.0, options)
        Console.WriteLine("x = {0:F6}, value = {1:F6}", r.X, r.Value)
    End Sub
End Module
```

## How to read an error

A call that the library rejects throws `OptimSmallException`. `Kind` is an `ErrorKind`: `InvalidInput`, `NonFiniteValue`, `IterationLimit`, `NotPositiveDefinite`, `NullPointer`, `Panic` or `UnknownError`. A status code of the C library never comes back as a number.
`Field` and `Reason` say which input is wrong and why. `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` hold a number, or null when the library gives none. `Position` is the place of the argument, counted from 0, or -1.

```csharp
try
{
    OptimSmall.CholeskyFactor(new double[] { 1, 2, 2, 1 }, 2);
}
catch (OptimSmallException e)
{
    Console.WriteLine(e.Kind);
}
```

Output:

```text
NotPositiveDefinite
```

An exception that your own function throws does not cross the C call. The library catches it, stops the solve, and throws the same exception again in C# when the call returns.

The C library may run on any thread. There is no shared state, so several threads may call it at the same time.

## Functions

`Version()` gives the version text of the C library. `OptionsDefault()` and `OptionsDefaultF32()` give the default options. Each method below also has an f32 form with the same name that takes `float`, `Span<float>` and the `F32` types (`OptionsF32`, `ScalarF32`, `BracketF32`, `MinimumF32`, `Fn1F32`, `FnNF32`, `FnVecF32`).

These methods also exist, in both forms. They work like the ones below.
`CholeskyLogdet`, `CholeskyInverse`, `CholeskyRank1Update`, `CovarianceUnscaled`, `StandardErrors`, `Correlation`, `GradientRichardson`, `DerivativeRichardson`, `HessianFd`, `NelderMeadBounded`, `PowellBounded`, `LevenbergMarquardtWeighted` and `LevenbergMarquardtRobust`.

### BracketMin

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

```csharp
Bracket BracketMin(Fn1 f, double a, double b, Options options)
```

Inputs:

- `f`: the function
- `a`: the first start point
- `b`: the second start point
- `options`: the options

Result: a `Bracket`: the three points `A`, `B`, `C`, their values and the count of evaluations.

### BrentMin

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

```csharp
Scalar BrentMin(Fn1 f, double a, double b, Options options)
```

Inputs:

- `f`: the function
- `a`: one end of the interval
- `b`: the other end of the interval
- `options`: the options

Result: a `Scalar`: the best input `X`, its `Value`, the last interval `Lo` and `Hi`, the counts, and the `Stop` reason.

### Golden

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

```csharp
Scalar Golden(Fn1 f, double a, double b, Options options)
```

Inputs:

- `f`: the function
- `a`: one end of the interval
- `b`: the other end of the interval
- `options`: the options

Result: a `Scalar`: the best input `X`, its `Value`, the last interval `Lo` and `Hi`, the counts, and the `Stop` reason.

### Covariance

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

```csharp
double[] Covariance(ReadOnlySpan<double> jac, int m, int n, double cost)
```

Inputs:

- `jac`: the Jacobian, m by n, row by row
- `m`: the number of residuals
- `n`: the number of parameters
- `cost`: the cost at the solution

Result: the covariance as an array, n by n, row by row.

### GradientFd

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

```csharp
Evaluated<double> GradientFd(FnN f, Span<double> x)
```

Inputs:

- `f`: the function
- `x`: the point; the library may change it and restores it

Result: an `Evaluated<double>`: `Values` and the count of `Evaluations`.

### JacobianFd

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

```csharp
Evaluated<double> JacobianFd(FnVec f, Span<double> x, ReadOnlySpan<double> r0)
```

Inputs:

- `f`: the function; it fills m residuals
- `x`: the point; the library may change it and restores it
- `r0`: the residuals at x, m entries

Result: an `Evaluated<double>`: `Values` and the count of `Evaluations`.

### CholeskyFactor

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

```csharp
void CholeskyFactor(Span<double> a, int n)
```

Inputs:

- `a`: the matrix, row by row, n by n; it is changed in place
- `n`: the size of the matrix

Result: nothing; the span that you pass is changed in place.

### CholeskySolve

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

```csharp
void CholeskySolve(ReadOnlySpan<double> l, int n, Span<double> b)
```

Inputs:

- `l`: the Cholesky factor, n by n
- `n`: the size of the matrix
- `b`: the right side; it is changed in place

Result: nothing; the span that you pass is changed in place.

### LevenbergMarquardt

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

```csharp
Minimum LevenbergMarquardt(FnVec residual, FnVec jacobian, Span<double> x, int m, Options options)
```

Inputs:

- `residual`: the function that fills the m residuals
- `jacobian`: the function that fills the m by n Jacobian, row by row
- `x`: the start point; it holds the best point after the call
- `m`: the number of residuals
- `options`: the options

Result: a `Minimum`: the best `Value`, the counts, and the `Stop` reason. `x` holds the best point.

### LevenbergMarquardtFd

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

```csharp
Minimum LevenbergMarquardtFd(FnVec residual, Span<double> x, int m, Options options)
```

Inputs:

- `residual`: the function that fills the m residuals
- `x`: the start point; it holds the best point after the call
- `m`: the number of residuals
- `options`: the options

Result: a `Minimum`: the best `Value`, the counts, and the `Stop` reason. `x` holds the best point.

### NelderMead

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

```csharp
Minimum NelderMead(FnN f, Span<double> x, Options options)
```

Inputs:

- `f`: the function
- `x`: the start point; it holds the best point after the call
- `options`: the options

Result: a `Minimum`: the best `Value`, the counts, and the `Stop` reason. `x` holds the best point.

### Powell

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

```csharp
Minimum Powell(FnN f, Span<double> x, Options options)
```

Inputs:

- `f`: the function
- `x`: the start point; it holds the best point after the call
- `options`: the options

Result: a `Minimum`: the best `Value`, the counts, and the `Stop` reason. `x` holds the best point.

Not in this language: lm_work_len nelder_mead_work_len powell_work_len bfgs_work_len bfgs_fd_work_len lbfgs_work_len nnls_work_len
### Bfgs

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

```csharp
Minimum Bfgs(FnGrad f, Span<double> x, Options options)
```

Inputs: `f` (the function; for `Bfgs` and `Lbfgs` it writes the slopes into `g` and returns the value), `x` (the start point; it holds the best point after the call), `options` (set `Gtol`: the default is 0). The `F32` form takes `float`.

Result: a `Minimum`. An invalid input throws `OptimSmallException`; an exception in `f` is thrown again after the C call.

```csharp
var x = new double[] { 3, -2 };
var m = OptimSmall.Bfgs((v, g) => { g[0] = 2 * v[0]; g[1] = 2 * v[1]; return (v[0] * v[0]) + (v[1] * v[1]); },
    x, OptimSmall.OptionsDefault() with { Gtol = 1e-10 });
// x is (0, 0) within 1e-9; m.Stop is StopReason.Gradient
```

### BfgsFd

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

```csharp
Minimum BfgsFd(FnN f, Span<double> x, Options options)
```

Inputs: `f` (the function; for `Bfgs` and `Lbfgs` it writes the slopes into `g` and returns the value), `x` (the start point; it holds the best point after the call), `options` (set `Gtol`: the default is 0). The `F32` form takes `float`.

Result: a `Minimum`. An invalid input throws `OptimSmallException`; an exception in `f` is thrown again after the C call.

### Lbfgs

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

```csharp
Minimum Lbfgs(FnGrad f, Span<double> x, int history, Options options)
```

Inputs: `f` (the function; for `Bfgs` and `Lbfgs` it writes the slopes into `g` and returns the value), `x` (the start point; it holds the best point after the call), `history` (past steps to keep), `options` (set `Gtol`: the default is 0). The `F32` form takes `float`.

Result: a `Minimum`. An invalid input throws `OptimSmallException`; an exception in `f` is thrown again after the C call.

These C functions have no C# method, for these reasons:

- `rm_optimsmall_error_kind`: C# gives the error kind as `ErrorKind`, so a status code never comes back as a number.
- `rm_optimsmall_error_kind_name`: the name of the `ErrorKind` is the name text.
- `rm_optimsmall_nelder_mead_work_len`: C# makes the work space by itself.
- `rm_optimsmall_powell_work_len`: C# makes the work space by itself.
- `rm_optimsmall_bfgs_work_len`: C# makes the work space by itself.
- `rm_optimsmall_bfgs_fd_work_len`: C# makes the work space by itself.
- `rm_optimsmall_lbfgs_work_len`: C# makes the work space by itself.
- `rm_optimsmall_lm_work_len`: C# makes the work space by itself.
- `rm_optimsmall_lm_robust_work_len`: C# makes the work space by itself.
- `rm_optimsmall_nnls_work_len`: C# makes the work space by itself.

### CurveValue

**In plain words:** Gives the response of the curve at one concentration.

```csharp
double CurveValue(Curve curve, ReadOnlySpan<double> p, double x)
```

**Inputs:** `curve`; `p`, the parameters in the order above (finite; `b` not 0; `g` above 0); `x`, the concentration (above 0; for Michaelis-Menten 0 or more).

**Result:** the response, in the units of your readings.

**It fails when:** `p` has the wrong length or a value that is not valid, or `x` is out of range.

```csharp
OptimSmall.CurveValue(Curve.Logistic4, new double[] { 2.0, 1.5, 0.0, 0.0 }, 1.0); // 1.0
```

### CurveValueBatch

**In plain words:** Gives the response of the curve at each concentration of a table, in one call.

```csharp
void CurveValueBatch(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> x, Span<double> result)
```

**Inputs:** the inputs of [curve_value](#curve_value), with `x` a list of concentrations, and `result`, a list of the same length as `x`.

**Result:** `result` holds one response for each concentration, with the bits of `CurveValue`. An element with an input that is not valid is NaN.

**It fails when:** `p` is not valid, or `result` has a different length from `x`, or an element of `x` is out of range. The exception has the index of the first bad element.

```csharp
var r = new double[2];
OptimSmall.CurveValueBatch(Curve.Logistic4, new double[] { 2.0, 1.5, 0.0, 0.0 }, new double[] { 1.0, 2.0 }, r); // r[0] is 1.0
```

### CurveInverseBatch

**In plain words:** Gives the concentration for each response of a table, in one call.

```csharp
void CurveInverseBatch(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> y, Span<double> result)
```

**Inputs:** the inputs of [curve_inverse](#curve_inverse), with `y` a list of responses, and `result`, a list of the same length as `y`.

**Result:** `result` holds one concentration for each response, with the bits of `CurveInverse`. An element with an input that is not valid is NaN.

**It fails when:** `p` is not valid, or `result` has a different length from `y`, or an element of `y` is out of range. The exception has the index of the first bad element.

### CurveGradient

**In plain words:** Gives the response and its slope with respect to each parameter.

```csharp
double CurveGradient(Curve curve, ReadOnlySpan<double> p, double x, Span<double> grad)
```

**Inputs:** the inputs of [curve_value](#curve_value), and `grad`, a list of at least as many numbers as the curve has parameters.

**Result:** the response; `grad` holds one slope per parameter, in the order of `p`.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid, or `grad` is too short.

### CurveStart

**In plain words:** Finds start values for a fit from the data itself.

```csharp
void CurveStart(Curve curve, ReadOnlySpan<double> x, ReadOnlySpan<double> y, Span<double> p)
```

**Inputs:** `curve`; `x` and `y`, the concentrations and the readings (the same length, at least as many points as parameters, finite); `p`, the output list.

**Result:** `p` holds the start values. For the logistic curves the plateaus come from the readings at the smallest and the largest concentration, and the slope and `ln c` from a line through the scaled readings. For Michaelis-Menten they come from a line through `1 / y` against `1 / x`. `g` starts at 1.

**It fails when:** the data is not valid, `p` is too short, or the data has no curve in it (the two end readings are equal, or all Michaelis-Menten readings are 0). The error names `y`.

### CurveWorkLen

**In plain words:** Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points.

```csharp
int CurveWorkLen(Curve curve, int m)
```

**Inputs:** `curve`; `m`, the number of points.

**Result:** the length of the `work` list.

**It fails when:** it does not fail.

### CurveFit

**In plain words:** Fits the curve to your readings by weighted least squares.

```csharp
Minimum CurveFit(Curve curve, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> weights, Span<double> p, Options options)
```

**Inputs:** `curve`; `x` and `y` (see [curve_start](#curve_start)); `weights`, one per point, finite and at least 0 (use `1 / s^2` for a reading with standard deviation `s`, or all 1); `p`, the start values, replaced by the best values; `options`; `work`, at least `curve_work_len(curve, m)` numbers.

**Result:** the final cost (half the weighted sum of squared residuals) and the usual counts. The parameters are in `p`.

**It fails when:** the data, the weights, `p`, the options or `work` are not valid; the start values give a response that is not finite; or the search reaches its limit (the best values are in `p`).

### CurveCovariance

**In plain words:** Gives the error bars of the fitted parameters.

```csharp
double[] CurveCovariance(Curve curve, ReadOnlySpan<double> x, ReadOnlySpan<double> weights, ReadOnlySpan<double> p, double cost)
```

**Inputs:** `curve`; `x`; `weights`; `p`, the fitted values; `cost`, the cost that [curve_fit](#curve_fit) returned; `cov`, at least `n * n` numbers; `work`.

**Result:** `cov` holds the `n` by `n` covariance matrix, row by row. The square roots of its diagonal are the standard errors.

**It fails when:** an input is not valid, there are not more points than parameters, or the data cannot tell two parameters apart.

### CurveValueU

**In plain words:** Gives the response of the fitted curve and its standard uncertainty.

```csharp
(double Value, double Sd) CurveValueU(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> cov, double x)
```

**Inputs:** the inputs of [curve_value](#curve_value), and `cov` with at least `n * n` finite numbers.

**Result:** the response and `sqrt(g^T cov g)`, where `g` is the list of slopes. It is the uncertainty of the curve, not of a new reading.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid or `cov` is too short.

### CurveInverse

**In plain words:** Gives the concentration that makes a given reading.

```csharp
double CurveInverse(Curve curve, ReadOnlySpan<double> p, double y)
```

**Inputs:** `curve`; `p`; `y`, the reading. It must lie strictly between the two plateaus.

**Result:** the concentration, in the units of `x`.

**It fails when:** `p` is not valid, `y` is not finite, or `y` is on or outside a plateau. The error names `y`. There is no number for such a reading.

### CurveInverseU

**In plain words:** Gives the concentration for a reading and its standard uncertainty.

```csharp
(double Value, double Sd) CurveInverseU(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> cov, double y, double sigmaY)
```

**Inputs:** the inputs of [curve_inverse](#curve_inverse), `cov` from [curve_covariance](#curve_covariance), and `sigma_y`, the standard uncertainty of the reading (finite, 0 or more).

**Result:** the concentration and its standard uncertainty. The rule is first order: `var(x) = (dx/dp)^T cov (dx/dp) + (sigma_y / f'(x))^2`. It is poor near a plateau.

**It fails when:** the inputs of [curve_inverse](#curve_inverse) are not valid, `cov` is too short or `sigma_y` is not valid.

### CurveHalfResponse

**In plain words:** Gives the concentration where the curve is half way between its two plateaus.

```csharp
double CurveHalfResponse(Curve curve, ReadOnlySpan<double> p)
```

**Inputs:** `curve`; `p`.

**Result:** the concentration, always above 0. It is `c` for the four-parameter curve, `km` for Michaelis-Menten and `exp(ln c + ln(2^(1/g) - 1) / b)` for the five-parameter curve.

**It fails when:** `p` is not valid or the two plateaus are equal.

### CurveHalfResponseU

**In plain words:** Gives the half-response concentration and its standard uncertainty.

```csharp
(double Value, double Sd) CurveHalfResponseU(Curve curve, ReadOnlySpan<double> p, ReadOnlySpan<double> cov)
```

**Inputs:** the inputs of [curve_half_response](#curve_half_response), and `cov`.

**Result:** the concentration and `x * sqrt(h^T cov h)`, where `h` holds the slopes of `ln x` with respect to the parameters.

**It fails when:** the inputs of [curve_half_response](#curve_half_response) are not valid or `cov` is too short.

## Least squares with limits

These methods take a matrix `a` as a flat row-major span with `m` rows and `n` columns (`n` from 1 to 64). Each has a `float` form (`rm_optimsmall_*_f32`). The result is `NnlsResult` (`NnlsResultF32`): `X`, `ResidualNorm`, `Iterations` and `FreeCount`.

- `Nnls(a, m, n, b)` (`rm_optimsmall_nnls`): the best fit with every unknown at least 0.
- `NnlsWeighted(a, m, n, b, sigma)` (`rm_optimsmall_nnls_weighted`): the same, with the error `sigma` of each row.
- `BoundedLeastSquares(a, m, n, b, lower, upper)` (`rm_optimsmall_bounded_least_squares`): each unknown between its bounds.
- `NnlsWithSumConstraint(a, m, n, b, total)` (`rm_optimsmall_nnls_with_sum_constraint`): the sum of the unknowns is held at `total`.
- `NnlsCovariance(a, m, n, x, residualNorm)` (`rm_optimsmall_nnls_covariance`): the `n` by `n` covariance of the free unknowns, row by row. An unknown at 0 gives zeros.

Errors: `OptimSmallException` with kind `InvalidInput` and the name of the input. There are no callbacks.

```csharp
using RiceMath.OptimSmall;

var r = OptimSmall.Nnls(new double[] { 1, 0, 0, 1 }, 2, 2, new double[] { 1, -1 });
Console.WriteLine($"{r.X[0]} {r.X[1]} {r.ResidualNorm}");
```

Output: `1 0 1`.


### Fit with errors in both axes

**In plain words:** Fits a model to points that have an error in x and in y (orthogonal distance regression).

The plain call is `OdrFitModel(model, n, x, y, sigmaX, sigmaY, beta, options)`. `model` is `OdrModel.Line`, `Polynomial` (degree 0 to 5, from the length of `beta`), `Exponential` (a exp(b x)), `Power` (a x^b) or `Circle` (x holds the pairs (x, y); y holds zeros). `sigmaX` and `sigmaY` are the errors, in the units of x and y. `beta` holds the start values and the fitted values after the call. The result is `OdrResult`: the sum of squares `S`, `Scale`, `Dof`, `Iterations`, `Evaluations`, `Stop`, the corrections `Delta` of x and the covariance `Cov` of `beta`, row by row. This is the C function `rm_optimsmall_odr_fit_model`.

`OdrFit(model, deriv, n, m, q, x, y, sigmaX, sigmaY, beta, options)` (`rm_optimsmall_odr_fit`) takes the model as a function `FnOdr` that fills the `q` values of one point, and its derivatives as `FnOdrDeriv`. `OdrFitFd` (`rm_optimsmall_odr_fit_fd`) needs no derivatives. `OdrFitCov` (`rm_optimsmall_odr_fit_cov`) takes the covariance of the errors of each point. `OdrFitImplicit` (`rm_optimsmall_odr_fit_implicit`) fits a model that is zero on the curve. `OdrFixed` (`rm_optimsmall_odr_fixed`) keeps some parameters fixed and takes bounds. `OdrWorkLen` (`rm_optimsmall_odr_work_len`) gives the work length; the other methods make the work space by themselves. Each fit method has an `F32` form that takes `float`. An invalid input throws `OptimSmallException`. An exception in a model is held, the C call ends with NaN values, and the exception is thrown again after the call.

```csharp
var beta = new double[] { 5.0, -0.5 };
OdrResult r = OptimSmall.OdrFitModel(OdrModel.Line, x.Length, x, y, sx, sy, beta,
    new Options(1e-14, 1e-14, 0.0, 1e-15, 1e-15, 200, 100000));
// beta is (5.4799, -0.4805) for the york case of tests/data/odr.tsv
```

## Release notes

Version 0.1: the first C# package. It has every function of the library in the f64 and the f32 form.

More: [the C# directory on GitHub](https://github.com/ricemath/ricemath-optim-small/tree/main/csharp)

## Technical notes

See the source folder for the language binding.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
