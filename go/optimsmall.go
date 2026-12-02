// Package optimsmall ports the Rust crate ricemath-optim-small in this repository:
// small optimizers, least squares, finite differences and dense linear algebra.
// It is unit-neutral: x, function values, residuals and their tolerances use the
// caller's units, as described in src/lib.rs.
package optimsmall

// Version is the version of the Rust crate being ported.
const Version = "0.1.0"

// Float is a supported floating-point type, including named types.
type Float interface{ ~float32 | ~float64 }
