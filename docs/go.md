# optimsmall for Go

A pure Go port of every public function of this crate.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | golden, bracket and Brent scalar minimizers | done |
| 2 | options, errors and finite differences | done |
| 3 | Cholesky functions | done |
| 4 | covariance functions | done |
| 5 | Levenberg-Marquardt | done |
| 6 | Nelder-Mead | done |
| 7 | Powell | done |
| 8 | this document, the example and the README line | done |
| 9 | cgo package | planned |

## Use

- Module path: `github.com/ricemath/ricemath-optim-small-rust/go`, package `optimsmall`.
- Go 1.24 or newer, standard library only.
- The package is not published. Use it from a clone with a `replace` line in your `go.mod`:
  `replace github.com/ricemath/ricemath-optim-small-rust/go => ../path/to/clone/go`.

## API

Each function is generic over the type set `Float` (`float32` and `float64`). Units are the caller's: coordinates, objective values and residuals keep the units you give them.

| Rust name | Go name |
| --- | --- |
| `golden` | `Golden` |
| `bracket_min` | `BracketMin` |
| `brent_min` | `BrentMin` |
| `covariance` | `Covariance` |
| `covariance_unscaled` | `CovarianceUnscaled` |
| `standard_errors` | `StandardErrors` |
| `correlation` | `Correlation` |
| `gradient_richardson` | `GradientRichardson` |
| `derivative_richardson` | `DerivativeRichardson` |
| `gradient_fd` | `GradientFd` |
| `jacobian_fd` | `JacobianFd` |
| `hessian_fd` | `HessianFd` |
| `cholesky_factor` | `CholeskyFactor` |
| `cholesky_solve` | `CholeskySolve` |
| `cholesky_logdet` | `CholeskyLogdet` |
| `cholesky_inverse` | `CholeskyInverse` |
| `cholesky_rank1_update` | `CholeskyRank1Update` |
| `lm_work_len` | `LmWorkLen` |
| `lm_robust_work_len` | `LmRobustWorkLen` |
| `levenberg_marquardt` | `LevenbergMarquardt` |
| `levenberg_marquardt_fd` | `LevenbergMarquardtFd` |
| `levenberg_marquardt_weighted` | `LevenbergMarquardtWeighted` |
| `levenberg_marquardt_robust` | `LevenbergMarquardtRobust` |
| `nelder_mead_work_len` | `NelderMeadWorkLen` |
| `nelder_mead` | `NelderMead` |
| `nelder_mead_bounded` | `NelderMeadBounded` |
| `powell_work_len` | `PowellWorkLen` |
| `powell` | `Powell` |
| `powell_bounded` | `PowellBounded` |
| `Options` | `Options` |
| `Stop` | `Stop` |
| `Scalar`, `Bracket`, `Minimum` | `Scalar`, `Bracket`, `Minimum` |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` |
| `Error::NonFiniteValue` | `NonFiniteValueError`, `ErrNonFiniteValue` |
| `Error::IterationLimit` | `IterationLimitError`, `ErrIterationLimit` |
| `Error::NotPositiveDefinite` | `NotPositiveDefiniteError`, `ErrNotPositiveDefinite` |

## Errors

The 4 sentinels are `ErrInvalidInput`, `ErrNonFiniteValue`, `ErrIterationLimit` and `ErrNotPositiveDefinite`. Each error type matches its sentinel with `errors.Is`; read the fields with `errors.As`. The texts match the Rust `Display`:

- `invalid input <name>: <reason>`
- `non-finite function value at the start (<n> evaluations)`
- `limit reached after <i> iterations and <e> evaluations, best value <v>`
- `matrix not positive definite at column <c>`

## Results and bits

The Go functions take the steps of the Rust code. The transcendental functions of Go's `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`. A Go result can therefore differ from the Rust result in the last bits. Go results are within the tolerance of each fixture row, the same bounds as the Rust tests; they are not bit-identical to the Rust results. A product that feeds a sum is written `T(x*y) + z`, so no architecture fuses it into an FMA.

## Tests

The Go tests replay the fixture files. The Go steps of `tools/gate.sh` are:

```text
gofumpt, goimports, go vet, staticcheck
golangci-lint with go/.golangci.yml
go test -race
cross builds: linux/arm64, darwin/arm64, windows/amd64, js/wasm, linux/s390x (big-endian)
```

## Example

Minimize a parabola with `Golden`:

```go
f := func(x float64) float64 { return (x - 2) * (x - 2) }
options := optimsmall.Options[float64]{XtolAbs: 1e-8, XtolRel: 1e-8, FtolAbs: 0x1p-52, FtolRel: 0x1p-52, MaxIter: 10000, MaxEvals: 100000}
result, err := optimsmall.Golden(f, 0, 5, &options)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("x = %.10g, value < 1e-12: %v, stop = %v\n", result.X, result.Value < 1e-12, result.Stop)
```

Read an error with `errors.Is` and `errors.As`:

```go
f := func(x float64) float64 { return x * x }
_, err := optimsmall.Golden(f, math.NaN(), 5, nil)
var invalid *optimsmall.InvalidInputError
fmt.Println(errors.Is(err, optimsmall.ErrInvalidInput), errors.As(err, &invalid))
if invalid != nil {
	fmt.Printf("name = %s, text = %v\n", invalid.Name, err)
}
```

<!-- expected output of go/example_test.go -->

```text
x = 1.999999991, value < 1e-12: true, stop = Tolerance
true true
name = a, text = invalid input a: must be finite
```
