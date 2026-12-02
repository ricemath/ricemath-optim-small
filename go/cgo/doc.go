// Package optimsmallcgo calls the Rust float64 optimization library through its C
// ABI. It requires cgo, a C compiler, and target/release/libricemath_optim_small_capi.a
// built with cargo build --release -p ricemath-optim-small-capi before Go builds.
// It uses optimsmall Options, Scalar, Bracket, Minimum, Stop, and error types.
// The pure Go package optimsmall is the default, including for float32.
//
// Functions without C exports remain pure Go only: CovarianceUnscaled,
// StandardErrors, Correlation, GradientRichardson, DerivativeRichardson,
// HessianFd, CholeskyLogdet, CholeskyInverse, CholeskyRank1Update,
// LmRobustWorkLen, LevenbergMarquardtWeighted, LevenbergMarquardtRobust,
// NelderMeadBounded, and PowellBounded.
package optimsmallcgo
