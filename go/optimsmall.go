package optimsmall

// Version is the version of the Rust crate being ported.
const Version = "0.1.1"

// Float is a supported floating-point type, including named types.
type Float interface{ ~float32 | ~float64 }
