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
| 9 | cgo package | done |

## Use

- Module path: `ricemath.com/optim-small`, package `optimsmall`.
- Go 1.24 or newer, standard library only.
- Install from the module proxy: `go get ricemath.com/optim-small@latest`.
- See [go/README.md](../go/README.md) for the module README.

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
| `curve_value`, `curve_gradient`, `curve_start` | `CurveValue`, `CurveGradient`, `CurveStart` |
| `curve_work_len`, `curve_fit`, `curve_covariance` | `CurveWorkLen`, `CurveFit`, `CurveCovariance` |
| `curve_value_u`, `curve_inverse`, `curve_inverse_u` | `CurveValueU`, `CurveInverse`, `CurveInverseU` |
| `curve_half_response`, `curve_half_response_u` | `CurveHalfResponse`, `CurveHalfResponseU` |
| `Curve` | `Curve` (`Logistic4`, `Logistic5`, `MichaelisMenten`) |
| `nelder_mead_work_len` | `NelderMeadWorkLen` |
| `nelder_mead` | `NelderMead` |
| `nelder_mead_bounded` | `NelderMeadBounded` |
| `powell_work_len` | `PowellWorkLen` |
| `powell` | `Powell` |
| `powell_bounded` | `PowellBounded` |
| `bfgs_work_len`, `bfgs_fd_work_len`, `lbfgs_work_len` | `BfgsWorkLen`, `BfgsFdWorkLen`, `LbfgsWorkLen` |
| `bfgs` | `Bfgs` |
| `bfgs_fd` | `BfgsFd` |
| `lbfgs` | `Lbfgs` |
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

## cgo package

Import `ricemath.com/optim-small/cgo` as `optimsmallcgo`.
Build the static library from the repository root before building the Go package:

```sh
cargo build --release -p ricemath-optim-small-capi
```

With cgo enabled and a C compiler installed, this package returns the Rust float64
results through the C library. It accepts the pure Go package’s `Options[float64]`
and returns its result and error types, including errors readable with `errors.As`.
It covers the C header’s scalar solvers, Cholesky factor and solve, covariance,
finite differences, Nelder-Mead, Powell, Levenberg-Marquardt and workspace helpers.
The package comment lists newer methods that have no C export and remain pure Go.
With `CGO_ENABLED=0`, only the package documentation builds; wrappers are unavailable.
Callbacks run synchronously and must not retain their borrowed slices or panic
across the C boundary.

One run of `cd go && go test -run ^ -bench . -benchtime 1x ./cgo/`
on Intel(R) Xeon(R) CPU @ 2.80GHz (linux/amd64):

| Benchmark | ns/op |
| --- | ---: |
| PowellWorkLenGo | 994.0 |
| PowellWorkLenCgo | 2729 |
| GoldenGo | 3429 |
| GoldenCgo | 39402 |

These single-iteration measurements include cold-call overhead and are not stable
throughput estimates. Golden crosses the C boundary for each Go callback.
Choose pure Go by default for portability and lower call overhead; choose cgo when
you need the Rust implementation and its results. Objective callbacks still use
whatever arithmetic the caller supplies, so Go transcendental callbacks need not
match a Rust callback’s last bits. Agreement tests replay all 493 applicable fixture
rows: 375 of 383 successful value rows matched bits in this run; all met their
oracle bounds and the cross-package agreement bound.

## Calibration curves

`Curve` is `Logistic4`, `Logistic5` or `MichaelisMenten`. The parameters are `p = [a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`. The 11 functions are in the table above. `CurveValue` gives the response at a concentration `x` above 0. `CurveInverse` gives the concentration for a signal; the signal must lie between the two plateaus, or the call returns `InvalidInputError` named `y`. `CurveStart`, `CurveFit` and `CurveCovariance` fit measurements: `CurveWorkLen` gives the work length. Pass `nil` options for the defaults. A result with two values (`CurveValueU`, `CurveInverseU`, `CurveHalfResponseU`) returns the value and its standard uncertainty.

```go
p := []float64{0.1, 1.3, 0.7, 4.0}
y, _ := optimsmall.CurveValue(optimsmall.Logistic4, p, 2.5)
x, _ := optimsmall.CurveInverse(optimsmall.Logistic4, p, y)
_, err := optimsmall.CurveInverse(optimsmall.Logistic4, p, 5.0)
fmt.Printf("x = %.6f, error = %v\n", x, err)
```

Output:

```text
x = 2.500000, error = invalid input y: the signal is outside the two plateaus
```

## Non-negative and bounded least squares

These functions fit `A x = b` in least squares when the unknowns `x` cannot be negative or must stay between bounds. `a` is `m` rows and `n` columns (1 to 64), row by row; `b` has `m` numbers. Every function has a `work` slice. `NnlsWorkLen(m, n)` gives its size, `m*n + 2*m + 4*n`. The result is a `NnlsOutcome` with `ResidualNorm` (the units of `b`), `Iterations` and `FreeCount`. The unknowns are written to `x`. After the call the first `n` numbers of `work` are the dual vector `A'(b - A x)`.

| Function | What it does |
| --- | --- |
| `Nnls` | Finds `x >= 0` with the least squares error. |
| `NnlsWeighted` | The same, with a standard deviation `sigma` for each row (above 0, in the units of `b`). |
| `BoundedLeastSquares` | Finds `lower <= x <= upper`; a bound may be infinite. |
| `NnlsCovariance` | Gives the covariance of the free unknowns (`x > 0`) for the fixed free set; `work` needs `2*n*n` numbers. |
| `NnlsWithSumConstraint` | Finds `x >= 0` with `sum(x) = total`; `work` needs `NnlsWorkLen(m+1, n)` numbers. |
| `NnlsWorkLen` | Gives the work size. |

Errors: `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`) names the input, for example `m`, `n`, `a`, `b`, `work`, `sigma`, `lower`, `total`; it is also returned when the free columns depend on each other. `*IterationLimitError` is returned when `3*n` passes (`3*n + 10` for bounds) do not converge. The test `ExampleNnls` in `go/nnls_test.go` runs this example and checks its output:

```go
a := []float64{1, 0, 1, 1, 1, 2}
b := []float64{4, 2, 1}
x := make([]float64, 2)
work := make([]float64, optimsmall.NnlsWorkLen(3, 2))
out, err := optimsmall.Nnls(a, 3, 2, b, x, work)
fmt.Printf("x = %.4f %.4f, residual = %.4f, error = %v\n", x[0], x[1], out.ResidualNorm, err)
```

Output:

```text
x = 2.3333 0.0000, residual = 2.1602, error = <nil>
```
