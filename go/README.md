# optimsmall

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/optim-small.svg)](https://pkg.go.dev/ricemath.com/optim-small)

This package finds minima of functions and fits nonlinear least-squares models. It is a port of the Rust crate `ricemath-optim-small` of this repository.

## Install

```sh
go get ricemath.com/optim-small@latest
```

The module needs Go 1.24 or later. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	optimsmall "ricemath.com/optim-small"
)

func main() {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	options := optimsmall.Options[float64]{XtolAbs: 1e-8, XtolRel: 1e-8, FtolAbs: 0x1p-52, FtolRel: 0x1p-52, MaxIter: 10000, MaxEvals: 100000}
	result, err := optimsmall.Golden(f, 0, 5, &options)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.10g, value < 1e-12: %v, stop = %v\n", result.X, result.Value < 1e-12, result.Stop)
}
```

```text
x = 1.999999991, value < 1e-12: true, stop = Tolerance
```

## Functions

Each function is generic over `Float` (`float32` and `float64`).

| Name | What it does |
| --- | --- |
| `Golden` | Golden-section minimization of a scalar function. |
| `BracketMin` | Finds a bracket of a minimum. |
| `BrentMin` | Brent minimization of a scalar function. |
| `NelderMead`, `NelderMeadBounded`, `NelderMeadWorkLen` | Nelder-Mead simplex minimization, with bounds, and its work length. |
| `Powell`, `PowellBounded`, `PowellWorkLen` | Powell direction-set minimization, with bounds, and its work length. |
| `LevenbergMarquardt`, `LevenbergMarquardtFd`, `LevenbergMarquardtWeighted`, `LevenbergMarquardtRobust` | Nonlinear least squares. |
| `LmWorkLen`, `LmRobustWorkLen` | Work lengths for least squares. |
| `Covariance`, `CovarianceUnscaled`, `StandardErrors`, `Correlation` | Covariance of fitted parameters. |
| `GradientFd`, `JacobianFd`, `HessianFd`, `GradientRichardson`, `DerivativeRichardson` | Finite differences. |
| `CholeskyFactor`, `CholeskySolve`, `CholeskyLogdet`, `CholeskyInverse`, `CholeskyRank1Update` | Cholesky functions. |
| `Options`, `Stop`, `Scalar`, `Bracket`, `Minimum` | Settings, stop reason and result types. |

## Errors

There are 4 sentinels: `ErrInvalidInput`, `ErrNonFiniteValue`, `ErrIterationLimit` and `ErrNotPositiveDefinite`.
Each error type matches its sentinel with `errors.Is`. Read the fields with `errors.As`.

## Accuracy

The Go functions take the steps of the Rust code.
The functions of Go `math` are not the libm algorithms. Go computes the `float32` ones in `float64`.
A Go result can differ from the Rust result in the last bits.
Go results are within the tolerance of each fixture row. They are not bit-identical to the Rust results.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`.
The version is the version of the Rust crate.
Version 0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/optim-small
- https://github.com/ricemath/ricemath-optim-small/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
