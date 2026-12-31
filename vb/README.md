# optimsmall, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)


optimsmall finds the lowest point of a curve or a function, fits a model to measurements, and helps with the matrices and the slopes that those jobs need. A Visual Basic program calls the C# assembly `RiceMath.OptimSmall`. That assembly calls the same native library as every other language of this project, so the answers agree.

This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: for Excel, see the page [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md).

There is no second wrapper. The C# page [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) has the full list of types and methods. A method that takes a function takes a Visual Basic lambda. An array of `Double` or `Single` goes where the C# method takes a span. A result that has several numbers is a structure with named fields.

## Install

Install the assembly with `dotnet add package RiceMath.OptimSmall --version 0.1.2`. If the registry does not have this version, build it from the source:

```text
cargo build --release -p ricemath-optim-small-capi
```

Then add a project reference to the C# assembly in your `.vbproj` file:

```text
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.OptimSmall.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_OPTIM_SMALL_LIB` to the file of the C library that the first command builds (in `target/release/`): `libricemath_optim_small_capi.so` on Linux, `libricemath_optim_small_capi.dylib` on macOS, `ricemath_optim_small_capi.dll` on Windows. When the library is not found, the exception names the variable and the file name.

## Example

```vb
Imports System
Imports RiceMath.OptimSmall

Module Example
    Sub Main()
        Dim options = OptimSmall.OptionsDefault()
        Dim r = OptimSmall.Golden(Function(x As Double) (x - 2) * (x - 2), 0.0, 5.0, options)
        Console.WriteLine("x = {0:F6}, value = {1:F6}", r.X, r.Value)
    End Sub
End Module
```

Output:

```text
x = 2.000000, value = 0.000000
```

## How to read an error

A call that the library rejects throws `OptimSmallException`. `Kind` is an `ErrorKind`: `InvalidInput`, `NonFiniteValue`, `IterationLimit`, `NotPositiveDefinite`, `NullPointer`, `Panic` or `UnknownError`. `Field` and `Reason` say which input is wrong and why. `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` hold a number, or Nothing when the library gives none. `Position` is the place of the argument, counted from 0, or -1.

```vb
Imports System
Imports RiceMath.OptimSmall

Module Example
    Sub Main()
        Try
            OptimSmall.CholeskyFactor(New Double() {1, 2, 2, 1}, 2)
        Catch e As OptimSmallException
            Console.WriteLine(e.Kind.ToString())
        End Try
    End Sub
End Module
```

Output:

```text
NotPositiveDefinite
```

An exception that your own function throws does not cross the C call. The library stops the solve, and the same exception comes out of the call.

## How to read a result with a standard deviation

The methods `CurveValueU`, `CurveInverseU` and `CurveHalfResponseU` return a pair: `Value` and `Sd`. `Sd` is the standard uncertainty of `Value`, from the covariance of the fitted parameters that you give. For `CurveValueU` it is the uncertainty of the curve, not of a new reading. A method that fits a model gives the covariance of the parameters; its square roots on the diagonal are the standard errors.

```vb
Dim r = OptimSmall.CurveValueU(curve, p, cov, x)
Console.WriteLine("{0} +/- {1}", r.Value, r.Sd)
```

## Functions

Each method has an f32 form with the same name that takes `Single`, arrays of `Single` and the `F32` types. The names are the names of the C# methods. Types, delegates and details of each method are on the C# page. The table has one line for each method.

| Method | What it does |
| --- | --- |
| `OdrWorkLen` | Tells you how many spare numbers the fits with errors in x and y need. |
| `OdrFit` | Fits a model when both x and y have errors, and you can give the slopes of the model. |
| `OdrFitCov` | Fits a model when both x and y have errors that are linked, with one covariance matrix for each point. |
| `OdrFitFd` | Fits a model when both x and y have errors, and you cannot give the slopes of the model. |
| `OdrFitImplicit` | Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors. |
| `OdrFixed` | Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds. |
| `OdrFitModel` | Fits a ready model (line, polynomial, exponential, power or circle) to points that have an error in x and in y. |
| `CurveWorkLen` | Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points. |
| `CurveValue` | Gives the response of the curve at one concentration. |
| `CurveGradient` | Gives the response and its slope with respect to each parameter. |
| `CurveStart` | Finds start values for a fit from the data itself. |
| `CurveFit` | Fits the curve to your readings by weighted least squares. |
| `CurveCovariance` | Gives the error bars of the fitted parameters. |
| `CurveInverse` | Gives the concentration that makes a given reading. |
| `CurveHalfResponse` | Gives the concentration where the curve is half way between its two plateaus. |
| `CurveHalfResponseU` | Gives the half-response concentration and its standard uncertainty. |
| `CurveInverseU` | Gives the concentration for a reading and its standard uncertainty. |
| `CurveValueU` | Gives the response of the fitted curve and its standard uncertainty. |
| `Version` | Gives the version text of the C library. |
| `Golden` | Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search. |
| `BrentMin` | Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth. |
| `BracketMin` | Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search. |
| `OptionsDefault` | Gives the default options (f64). |
| `CholeskyFactor` | Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish. |
| `CholeskySolve` | Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side. |
| `CholeskyLogdet` | Gives the natural log of the determinant of a matrix from its Cholesky factor. |
| `CholeskyInverse` | Gives the inverse of a matrix from its Cholesky factor. |
| `CholeskyRank1Update` | Updates a Cholesky factor when a rank-one term is added to the matrix. |
| `Covariance` | Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values. |
| `CovarianceUnscaled` | Gives the covariance of the fitted parameters before the scale of the residuals is applied. |
| `StandardErrors` | Gives the standard error of each parameter from a covariance matrix. |
| `Correlation` | Gives the correlation matrix from a covariance matrix. |
| `GradientFd` | Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes. |
| `GradientRichardson` | Finds the slopes of a rule with several inputs, at one point, with a method that is more exact than `gradient_fd`. Use it when `gradient_fd` is not exact enough. |
| `HessianFd` | Finds how fast the slopes of a rule change, at one point. The answer is a square table with one row and one column for each input. Use it to see how sharp a valley is. |
| `DerivativeRichardson` | Finds the slope of a rule with one input, at one point, with a method that is more exact than a plain difference. Use it to check a slope or to feed a method that needs a slope. |
| `JacobianFd` | Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them. |
| `NelderMead` | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules. |
| `Powell` | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth. |
| `Bfgs` | Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes. |
| `BfgsFd` | Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences. |
| `Lbfgs` | Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory. |
| `NelderMeadBounded` | Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes. |
| `PowellBounded` | Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes. It often needs fewer calls than `nelder_mead_bounded` on smooth rules. |
| `LevenbergMarquardt` | Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best. |
| `LevenbergMarquardtFd` | Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write. |
| `LevenbergMarquardtWeighted` | Fits a model to measurements when some measurements are more sure than others. Each measurement gets a weight. A high weight makes the fit follow that measurement more. |
| `LevenbergMarquardtRobust` | Fits a model to measurements when a few measurements are wrong. A loss rule makes the large misses count less, so a wrong measurement pulls the fit less. |
| `Nnls` | Finds the best non-negative amounts `x` so that `A x` is close to `b`. Use it for shares of components, activities or mixing fractions. |
| `NnlsWeighted` | Like [nnls](#nnls), when each measurement has its own standard deviation. |
| `BoundedLeastSquares` | Finds the best amounts `x` with `lower <= x <= upper` for each unknown. A bound may be infinite. |
| `NnlsWithSumConstraint` | Finds non-negative shares that add up to `total`. |
| `NnlsCovariance` | Gives the uncertainty of the amounts that [nnls](#nnls) left above zero. This is the covariance for a fixed free set: an unknown held at zero has no symmetric uncertainty, and near a bound the true spread is cut off. For that case repeat the fit on noisy copies of the data (Monte Carlo). |
| `OptionsDefaultF32` | Gives the default options (f32). |

Not in this language: lm_work_len nelder_mead_work_len powell_work_len bfgs_work_len bfgs_fd_work_len lbfgs_work_len nnls_work_len

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
