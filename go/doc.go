// Package optimsmall finds minima of functions and fits nonlinear least-squares models.
// It is a port of the Rust crate ricemath-optim-small.
//
// The package calculates:
//   - scalar minimization: [Golden], [BracketMin] and [BrentMin];
//   - derivative-free minimization: [NelderMead], [NelderMeadBounded], [Powell] and [PowellBounded];
//   - nonlinear least squares: [LevenbergMarquardt], [LevenbergMarquardtFd],
//     [LevenbergMarquardtWeighted] and [LevenbergMarquardtRobust];
//   - finite differences: [GradientFd], [JacobianFd], [HessianFd], [GradientRichardson] and [DerivativeRichardson];
//   - covariance of fitted parameters: [Covariance], [CovarianceUnscaled], [StandardErrors] and [Correlation];
//   - Cholesky functions: [CholeskyFactor], [CholeskySolve], [CholeskyLogdet], [CholeskyInverse]
//     and [CholeskyRank1Update].
//
// # Pure Go
//
// The package is pure Go. It uses the standard library only. It needs no cgo and no other module.
//
// # Types
//
// Each function is generic over the type set [Float]: float32 and float64.
// Units are the caller's. Coordinates, objective values and residuals keep the units you give them.
// Settings are in [Options]. Results are [Scalar], [Bracket] and [Minimum]. The stop reason is [Stop].
//
// # Errors
//
// A function returns an error value. It does not panic on bad input.
// The error types are [InvalidInputError], [NonFiniteValueError], [IterationLimitError]
// and [NotPositiveDefiniteError].
// Each one matches its sentinel with errors.Is: [ErrInvalidInput], [ErrNonFiniteValue],
// [ErrIterationLimit] and [ErrNotPositiveDefinite].
// Read the fields with errors.As.
//
// # Examples
//
// See the examples of this package, for example the Golden example in example_test.go.
package optimsmall
