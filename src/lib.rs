//! Small optimizers for `f32` and `f64`.
//!
//! Bounded 1-D minimization by golden-section search ([`golden`](fn@golden)) now, and by the
//! rows of `PLAN.md`: Brent's 1-D method, a downhill bracket search, the Nelder-Mead and
//! Powell methods for minimization without derivatives, the Levenberg-Marquardt method for
//! nonlinear least squares (with a caller Jacobian or a forward-difference Jacobian),
//! finite-difference gradients and Jacobians, a Cholesky solve and the covariance of the
//! fitted parameters.
//!
//! The caller gives the function as a closure and the work memory as a slice. The crate
//! allocates nothing. It is `no_std` without the default feature `std`. All transcendental
//! math goes through `libm`, so results are the same bits on every platform. The crate is
//! unit-neutral: `x` and `f` are in the units of the caller (the tolerances of [`Options`]
//! are in the same units).
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. The
//! modules of the rows hold the description of what a row writes.
//!
//! ```
//! use ricemath_optim_small::{Options, golden};
//! // The minimum of cos(x) on [2, 5] is at pi.
//! let m = golden(|x: f64| x.cos(), 2.0, 5.0, &Options::default()).unwrap();
//! assert!((m.x - core::f64::consts::PI).abs() < 1e-7);
//! assert!((m.value + 1.0).abs() < 1e-14);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod options;
mod outcome;

pub mod golden;

pub mod bracket;
pub mod brent;
pub mod covariance;
pub mod diff;
pub mod linalg;
pub mod lm;
pub mod nelder_mead;
pub mod powell;

pub use error::Error;
pub use float::Float;
pub use options::Options;
pub use outcome::{Bracket, Minimum, Scalar, Stop};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use golden::golden;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
