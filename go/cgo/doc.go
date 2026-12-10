// Package optimsmallcgo calls the Rust float64 optimization library through its C
// ABI. It requires cgo, a C compiler, and target/release/libricemath_optim_small_capi.a
// built with cargo build --release -p ricemath-optim-small-capi before Go builds.
// It uses optimsmall Options, Scalar, Bracket, Minimum, Stop, and error types.
// The pure Go package optimsmall is the default, including for float32.
//
// This package is for tests in a clone of the repository. It does not build from the module
// cache. Build the C library first (cargo build --release of the capi crate, as tools/gate.sh
// does). Then run go test -tags ricemath_capi ./cgo/... in go/. Without the tag ricemath_capi
// this package is empty.
//
// Functions without C exports remain pure Go only: CovarianceUnscaled,
// StandardErrors, Correlation, GradientRichardson, DerivativeRichardson,
// HessianFd, CholeskyLogdet, CholeskyInverse, CholeskyRank1Update,
// LmRobustWorkLen, LevenbergMarquardtWeighted, LevenbergMarquardtRobust,
// NelderMeadBounded, and PowellBounded.
package optimsmallcgo
