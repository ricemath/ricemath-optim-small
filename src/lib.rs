//! Small optimizers for `f32` and `f64`.
//!
//! Bounded 1-D minimization by golden-section search ([`golden`](fn@golden)) and Brent's
//! method ([`brent_min`](fn@brent_min)), a downhill bracket search
//! ([`bracket_min`](fn@bracket_min)), the Nelder-Mead ([`nelder_mead`](fn@nelder_mead)) and
//! Powell ([`powell`](fn@powell)) methods for minimization without derivatives, the
//! Levenberg-Marquardt method for nonlinear least squares with a caller Jacobian
//! ([`levenberg_marquardt`](fn@levenberg_marquardt)) or a forward-difference Jacobian
//! ([`levenberg_marquardt_fd`](fn@levenberg_marquardt_fd)), finite-difference gradients and
//! Jacobians ([`gradient_fd`](fn@gradient_fd), [`jacobian_fd`](fn@jacobian_fd)), a Cholesky
//! solve ([`cholesky_factor`](fn@cholesky_factor), [`cholesky_solve`](fn@cholesky_solve)) and
//! the covariance of the fitted parameters ([`covariance`](fn@covariance)).
//!
//! The caller gives the function as a closure and the work memory as a slice. The crate
//! allocates nothing. It is `no_std` without the default feature `std`. All transcendental
//! math goes through `libm`, so results are the same bits on every platform. The crate is
//! unit-neutral: `x` and `f` are in the units of the caller (the tolerances of [`Options`]
//! use coordinate units for `xtol_abs`, objective units for `ftol_abs`, and dimensionless
//! relative tolerances). Gradient tolerances have objective units per coordinate unit.
//! Numerical arithmetic and accumulation use the caller type T, including `f32`.
//! `cholesky_logdet` evaluates each logarithm in f64 before rounding to T; robust LM
//! does the same for the Cauchy log1p and Arctan atan, then accumulates in T.
//! Callback arithmetic is controlled by the caller.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_optim_small::{Options, golden};
//! // The minimum of cos(x) on [2, 5] is at pi.
//! let m = golden(|x: f64| x.cos(), 2.0, 5.0, &Options::default()).unwrap();
//! assert!((m.x - core::f64::consts::PI).abs() < 1e-7);
//! assert!((m.value + 1.0).abs() < 1e-14);
//! ```
//!
//! Every function is also at the crate root:
//!
//! ```
//! use ricemath_optim_small::{
//!     brent_min, bracket_min, cholesky_factor, cholesky_solve, covariance, golden, gradient_fd,
//!     jacobian_fd, levenberg_marquardt, levenberg_marquardt_fd, lm_work_len, nelder_mead,
//!     nelder_mead_work_len, powell, powell_work_len,
//! };
//! ```
//!
//! A least-squares fit of `y = a x` to the points (1, 2), (2, 4), (3, 6):
//!
//! ```
//! use ricemath_optim_small::{Options, levenberg_marquardt, lm_work_len};
//! let resid = |p: &[f64], r: &mut [f64]| {
//!     for (i, ri) in r.iter_mut().enumerate() {
//!         let x = (i + 1) as f64;
//!         *ri = p[0] * x - 2.0 * x;
//!     }
//! };
//! let jac = |_p: &[f64], j: &mut [f64]| {
//!     for (i, ji) in j.iter_mut().enumerate() {
//!         *ji = (i + 1) as f64;
//!     }
//! };
//! let mut p = [0.5];
//! let mut work = vec![0.0; lm_work_len(3, 1)];
//! levenberg_marquardt(resid, jac, &mut p, 3, &Options::default(), &mut work).unwrap();
//! assert!((p[0] - 2.0).abs() < 1e-8);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod number;
mod options;
mod outcome;

pub mod golden;

pub mod batch;
pub mod bfgs;
pub mod bracket;
pub mod brent;
pub mod calibration;
pub mod covariance;
pub mod diff;
pub mod linalg;
pub mod lm;
pub mod nelder_mead;
pub mod nnls;
pub mod odr;
pub mod powell;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use options::Options;
pub use outcome::{Bracket, Minimum, Scalar, Stop};

// Root-level re-exports of the functions.
pub use bfgs::{bfgs, bfgs_fd, bfgs_fd_work_len, bfgs_work_len, lbfgs, lbfgs_work_len};
pub use bracket::bracket_min;
pub use brent::brent_min;
pub use covariance::covariance;
pub use diff::{gradient_fd, jacobian_fd};
pub use golden::golden;
pub use linalg::{cholesky_factor, cholesky_solve};
pub use lm::{levenberg_marquardt, levenberg_marquardt_fd, lm_work_len};
pub use nelder_mead::{nelder_mead, nelder_mead_work_len};
pub use odr::{
    OdrData, OdrDataCov, OdrLimits, OdrOut, OdrOutcome, odr_fit, odr_fit_cov, odr_fit_fd,
    odr_fit_implicit, odr_fixed, odr_work_len,
};
pub use powell::{powell, powell_work_len};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
