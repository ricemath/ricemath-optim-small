# optimsmall, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

The Swift package `RiceMathOptimSmall` finds minima of functions and fits nonlinear least-squares models.
It calls the C library of this project. It needs no other package.

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package is not in a Swift package index. Use it from a checkout of the source.

## Install

You need Swift 6 and the Rust tool cargo. Build the C library, then use the `swift/` folder as a path dependency:

```sh
cargo build --release -p ricemath-optim-small-capi
```

```swift
// In the Package.swift of your program:
dependencies: [
    .package(path: "../ricemath-optim-small/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathOptimSmall", package: "swift"),
    ]),
]
```

Tell the linker where the library is. Use the same folder at run time:

```sh
swift build -Xlinker -L -Xlinker ../ricemath-optim-small/target/release \
    -Xlinker -rpath -Xlinker ../ricemath-optim-small/target/release
```

## Example

```swift
import Foundation
import RiceMathOptimSmall

let options = try optionsDefault()
let result = try golden({ x in (x - 2) * (x - 2) }, 0.0, 5.0, options)
print(String(format: "x = %.6f, value = %.6f", result.x, result.value))
```

Output:

```text
x = 2.000000, value = 0.000000
```

## How to read an error

A call that the library rejects throws `OptimSmallError`.
`kind` is an `ErrorKind`: `invalidInput`, `nonFiniteValue`, `iterationLimit`, `notPositiveDefinite`, `nullPointer`, `panic` or `unknownError`.
`field` and `reason` say which input is wrong and why. `expected`, `found`, `index`, `expectedValue` and `foundValue` hold a number, or `nil` when the library gives none. `position` is the place of the argument, counted from 0.

```swift
do {
    var matrix = [1.0, 2.0, 2.0, 1.0]
    try choleskyFactor(&matrix, 2)
} catch let error as OptimSmallError {
    print(error.kind)
}
```

Output:

```text
notPositiveDefinite
```

When the call stops at its limit, it throws `iterationLimit`. The best point is then in the array that you gave, when the call has one.

## How to read a result with a standard deviation

A function with `U` at the end of its name (for example `curveValueU`) takes the covariance matrix of the parameters.
It gives a result with two fields: `value` and `sigma`. `sigma` is the standard deviation of `value`. It has the same unit as `value`.
The note: `sigma` is only as good as the covariance that you give. A covariance from `curveCovariance` or `covariance` is the usual source.
The library has no call that works on a whole column of values in one step (no `bulk` and no `batch` call). Call the function once for each value.

## Types

- `Double` is the f64 form. A function with `Float` arguments is the f32 form of the same function. The table shows both forms in one line.
- A function that you give is a Swift closure. It gets `UnsafeBufferPointer` inputs and writes into `UnsafeMutableBufferPointer` outputs.
- `Options` holds the tolerances and the limits. `optionsDefault()` gives the defaults. `Options32` is the `Float` form.
- A function that has an array as input and output takes `inout [Double]` and changes the array in place.
- The functions work memory themselves. You do not give a work array.
- Results are `Sendable` structs. The `stop` field is a `Stop` value.
- All functions are safe to call from more than one thread. Each call keeps its memory only until it returns.

## Functions

Units: `x` is the unit of the input of your function. `value` is the unit of the result of your function.

<!-- swift-functions:begin -->
| Function | Inputs | Result | What it does |
|---|---|---|---|
| `errorKind` | `code` | `ErrorKind` | Gives the kind of an error status |
| `errorKindName` | `code` | `String` | Gives the name of an error kind |
| `version` | none | `String` | Gives the version text of the C library |
| `optionsDefault`, `optionsDefaultF32` | none | `Options` | Gives the default options |
| `golden` | `f` (returns the unit of the value), `a` (unit of x), `b` (unit of x), `options` (tolerances in the units of x and of the value) | `Scalar` | Finds the lowest point of a curve with one valley, between two known limits |
| `brentMin` | `f` (returns the unit of the value), `a` (unit of x), `b` (unit of x), `options` (tolerances in the units of x and of the value) | `Scalar` | Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule |
| `bracketMin` | `f` (returns the unit of the value), `a` (unit of x), `b` (unit of x), `options` (tolerances in the units of x and of the value) | `Bracket` | Finds an interval that surely holds a valley, when you only know two start points |
| `choleskyFactor` | `a` (unit of x), `n` (count or index) | nothing | Splits a symmetric matrix into a triangle that you can reuse |
| `choleskySolve` | `l`, `n` (count or index), `b` (unit of x) | nothing | Solves a set of equations that has a symmetric matrix, after you have split the matrix |
| `covariance` | `jac`, `m` (count or index), `n` (count or index), `cost` (unit of the cost), `cov` | nothing | Tells you how uncertain your fitted values are |
| `gradientFd` | `f` (returns the unit of the value), `x` (unit of x), `g` | `UInt` | Finds the slopes of a rule with several inputs, at one point |
| `jacobianFd` | `f` (returns the unit of the value), `x` (unit of x), `r0`, `jac` | `UInt` | Finds the table of slopes of a rule that gives several results, at one point |
| `nelderMead` | `f` (returns the unit of the value), `x` (unit of x), `options` (tolerances in the units of x and of the value) | `Minimum` | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes |
| `powell` | `f` (returns the unit of the value), `x` (unit of x), `options` (tolerances in the units of x and of the value) | `Minimum` | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes |
| `bfgs` | `f` (returns the unit of the value), `x` (unit of x), `options` (tolerances in the units of x and of the value) | `Minimum` | Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes |
| `bfgsFd` | `f` (returns the unit of the value), `x` (unit of x), `options` (tolerances in the units of x and of the value) | `Minimum` | Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes |
| `lbfgs` | `f` (returns the unit of the value), `x` (unit of x), `history` (count or index), `options` (tolerances in the units of x and of the value) | `Minimum` | Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes |
| `levenbergMarquardt` | `residual`, `jacobian`, `x` (unit of x), `m` (count or index), `options` (tolerances in the units of x and of the value) | `Minimum` | Fits a model to your measurements, when you can give the slopes of the model |
| `levenbergMarquardtFd` | `residual`, `x` (unit of x), `m` (count or index), `options` (tolerances in the units of x and of the value) | `Minimum` | Fits a model to your measurements, when you cannot give the slopes of the model |
| `nelderMeadWorkLen` | `n` (count) | `Int` (count of values) | Tells you how many spare numbers `nelder_mead` needs |
| `powellWorkLen` | `n` (count) | `Int` (count of values) | Tells you how many spare numbers `powell` needs |
| `bfgsWorkLen` | `n` (count) | `Int` (count of values) | Tells you how many spare numbers `bfgs` needs |
| `bfgsFdWorkLen` | `n` (count) | `Int` (count of values) | Tells you how many spare numbers `bfgs_fd` needs |
| `lbfgsWorkLen` | `n` (count), `history` (count) | `Int` (count of values) | Tells you how many spare numbers `lbfgs` needs |
| `lmWorkLen` | `m` (count), `n` (count) | `Int` (count of values) | Tells you how many spare numbers the two fitting functions need |
| `gradientRichardson` | `f` (returns the unit of the value), `x` (unit of x), `g` | `UInt` | Finds the slopes of a rule with several inputs, at one point, with a method that is more exact than `gradient_fd` |
| `derivativeRichardson` | `f` (returns the unit of the value), `x` (unit of x) | `DerivativeRichardsonResult` | Finds the slope of a rule with one input, at one point, with a method that is more exact than a plain difference |
| `hessianFd` | `f` (returns the unit of the value), `x` (unit of x), `hess` | `UInt` | Finds how fast the slopes of a rule change, at one point |
| `choleskyLogdet` | `l`, `n` (count or index) | `Double` | Calls the C function `rm_optimsmall_cholesky_logdet` |
| `choleskyInverse` | `l`, `n` (count or index), `out` | nothing | Calls the C function `rm_optimsmall_cholesky_inverse` |
| `choleskyRank1Update` | `l`, `n` (count or index), `v` | nothing | Calls the C function `rm_optimsmall_cholesky_rank1_update` |
| `covarianceUnscaled` | `jac`, `m` (count or index), `n` (count or index), `cov` | nothing | Calls the C function `rm_optimsmall_covariance_unscaled` |
| `standardErrors` | `cov`, `n` (count or index), `se` | nothing | Calls the C function `rm_optimsmall_standard_errors` |
| `correlation` | `cov`, `n` (count or index), `corr` | nothing | Calls the C function `rm_optimsmall_correlation` |
| `levenbergMarquardtWeighted` | `residual`, `jacobian`, `weights` (no unit), `x` (unit of x), `m` (count or index), `options` (tolerances in the units of x and of the value) | `Minimum` | Fits a model to measurements when some measurements are more sure than others |
| `levenbergMarquardtRobust` | `residual`, `jacobian`, `loss` (count or index), `fScale`, `x` (unit of x), `m` (count or index), `options` (tolerances in the units of x and of the value) | `Minimum` | Fits a model to measurements when a few measurements are wrong |
| `nelderMeadBounded` | `f` (returns the unit of the value), `x` (unit of x), `lower` (unit of x), `upper` (unit of x), `options` (tolerances in the units of x and of the value) | `Minimum` | Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit |
| `powellBounded` | `f` (returns the unit of the value), `x` (unit of x), `lower` (unit of x), `upper` (unit of x), `options` (tolerances in the units of x and of the value) | `Minimum` | Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit |
| `odrFit` | `model`, `deriv`, `n` (count or index), `m` (count or index), `q` (count or index), `x` (unit of x), `y` (unit of y), `sigmaX`, `sigmaY`, `beta`, `delta`, `cov`, `options` (tolerances in the units of x and of the value) | `Odr` | Fits a model when both x and y have errors, and you can give the slopes of the model |
| `odrFitCov` | `model`, `deriv`, `n` (count or index), `m` (count or index), `q` (count or index), `x` (unit of x), `y` (unit of y), `errCov`, `beta`, `delta`, `cov`, `options` (tolerances in the units of x and of the value) | `Odr` | Fits a model when both x and y have errors that are linked, with one covariance matrix for each point |
| `odrFitFd` | `model`, `n` (count or index), `m` (count or index), `q` (count or index), `x` (unit of x), `y` (unit of y), `sigmaX`, `sigmaY`, `beta`, `delta`, `cov`, `options` (tolerances in the units of x and of the value) | `Odr` | Fits a model when both x and y have errors, and you cannot give the slopes of the model |
| `odrFitImplicit` | `model`, `deriv`, `n` (count or index), `m` (count or index), `q` (count or index), `x` (unit of x), `y` (unit of y), `sigmaX`, `sigmaY`, `beta`, `delta`, `cov`, `options` (tolerances in the units of x and of the value) | `Odr` | Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors |
| `odrFixed` | `model`, `deriv`, `n` (count or index), `m` (count or index), `q` (count or index), `x` (unit of x), `y` (unit of y), `sigmaX`, `sigmaY`, `fixed`, `lower` (unit of x), `upper` (unit of x), `beta`, `delta`, `cov`, `options` (tolerances in the units of x and of the value) | `Odr` | Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds |
| `odrWorkLen` | `n` (count), `p` (count), `m` (count), `q` (count) | `Int` (count of values) | Tells you how many spare numbers the fits with errors in x and y need |
| `odrFitModel` | `model` (count or index), `n` (count or index), `x` (unit of x), `y` (unit of y), `sigmaX`, `sigmaY`, `beta`, `delta`, `cov`, `options` (tolerances in the units of x and of the value) | `Odr` | Calls the C function `rm_optimsmall_odr_fit_model` |
| `curveValue` | `curve` (count or index), `p` (unit of the curve parameters), `x` (unit of x) | `Double` | Gives the response of the curve at one concentration |
| `curveGradient` | `curve` (count or index), `p` (unit of the curve parameters), `x` (unit of x), `grad` | `Double` | Gives the response and its slope with respect to each parameter |
| `curveStart` | `curve` (count or index), `x` (unit of x), `y` (unit of y), `p` (unit of the curve parameters) | nothing | Finds start values for a fit from the data itself |
| `curveFit` | `curve` (count or index), `x` (unit of x), `y` (unit of y), `weights` (no unit), `p` (unit of the curve parameters), `options` (tolerances in the units of x and of the value) | `Minimum` | Fits the curve to your readings by weighted least squares |
| `curveCovariance` | `curve` (count or index), `x` (unit of x), `weights` (no unit), `p` (unit of the curve parameters), `cost` (unit of the cost), `cov` | nothing | Gives the error bars of the fitted parameters |
| `curveValueU` | `curve` (count or index), `p` (unit of the curve parameters), `cov`, `x` (unit of x) | `CurveValueUResult` | Gives the response of the fitted curve and its standard uncertainty |
| `curveInverse` | `curve` (count or index), `p` (unit of the curve parameters), `y` (unit of y) | `Double` | Gives the concentration that makes a given reading |
| `curveInverseU` | `curve` (count or index), `p` (unit of the curve parameters), `cov`, `y` (unit of y), `sigmaY` | `CurveInverseUResult` | Gives the concentration for a reading and its standard uncertainty |
| `curveHalfResponse` | `curve` (count or index), `p` (unit of the curve parameters) | `Double` | Gives the concentration where the curve is half way between its two plateaus |
| `curveHalfResponseU` | `curve` (count or index), `p` (unit of the curve parameters), `cov` | `CurveHalfResponseUResult` | Gives the half-response concentration and its standard uncertainty |
| `curveValueBatch` | `curve` (count or index), `p` (unit of the curve parameters), `x` (unit of x), `out` | nothing | Calls the C function `rm_optimsmall_curve_value_batch` |
| `curveInverseBatch` | `curve` (count or index), `p` (unit of the curve parameters), `y` (unit of y), `out` | nothing | Calls the C function `rm_optimsmall_curve_inverse_batch` |
| `curveWorkLen` | `curve` (count), `m` (count) | `Int` (count of values) | Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points |
| `lmRobustWorkLen` | `m` (count), `n` (count) | `Int` (count of values) | Gives the number of work values that the call needs |
| `nnls` | `a` (unit of x), `m` (count or index), `n` (count or index), `b` (unit of x), `x` (unit of x) | `NnlsResult` | Finds the best non-negative amounts `x` so that `A x` is close to `b` |
| `nnlsWeighted` | `a` (unit of x), `m` (count or index), `n` (count or index), `b` (unit of x), `sigma` (same unit as the value), `x` (unit of x) | `NnlsWeightedResult` | Like [nnls](#nnls), when each measurement has its own standard deviation |
| `boundedLeastSquares` | `a` (unit of x), `m` (count or index), `n` (count or index), `b` (unit of x), `lower` (unit of x), `upper` (unit of x), `x` (unit of x) | `BoundedLeastSquaresResult` | Finds the best amounts `x` with `lower <= x <= upper` for each unknown |
| `nnlsCovariance` | `a` (unit of x), `m` (count or index), `n` (count or index), `x` (unit of x), `residualNorm`, `cov` | nothing | Gives the uncertainty of the amounts that [nnls](#nnls) left above zero |
| `nnlsWithSumConstraint` | `a` (unit of x), `m` (count or index), `n` (count or index), `b` (unit of x), `total` (unit of the sum), `x` (unit of x) | `NnlsWithSumConstraintResult` | Finds non-negative shares that add up to `total` |
| `nnlsWorkLen` | `m` (count), `n` (count) | `Int` (count of values) | Tells how many spare numbers [nnls](#nnls) needs for `m` rows and `n` columns |
<!-- swift-functions:end -->

## Release notes

No release yet. The package is not in a Swift package index.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
