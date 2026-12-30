//! The error type of every function, and the shared input checks.
//!
//! Design point D3 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments, and computes nothing before they pass. The first input that fails is the name
//! in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no result.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error<T> {
    /// An input is not valid: NaN, infinite, outside its domain, or a slice that is too short.
    InvalidInput {
        /// The name of the argument or option (for example `"a"`, `"x"`, `"m"`, `"work"`,
        /// `"xtol_abs"`, `"max_evals"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The function gave NaN or an infinite value at the start point, so the method cannot
    /// start (design point D4).
    NonFiniteValue {
        /// The function evaluations made.
        evaluations: u32,
    },
    /// The method reached `max_iter` iterations or `max_evals` evaluations before its stop
    /// rule held.
    IterationLimit {
        /// The best point of a 1-D method. A method on a slice leaves its best point in the
        /// slice `x` and gives NaN here.
        x: T,
        /// The function value at the best point (half the sum of squares for least squares).
        value: T,
        /// The iterations made.
        iterations: u32,
        /// The function evaluations made.
        evaluations: u32,
    },
    /// A matrix of a Cholesky factorization is not positive definite in the arithmetic of the
    /// type.
    NotPositiveDefinite {
        /// The column of the first pivot that is not greater than 0 (from 0).
        column: usize,
    },
}

impl<T: fmt::Display> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NonFiniteValue { evaluations } => write!(
                f,
                "non-finite function value at the start ({evaluations} evaluations)"
            ),
            Self::IterationLimit {
                value,
                iterations,
                evaluations,
                ..
            } => write!(
                f,
                "limit reached after {iterations} iterations and {evaluations} evaluations, best value {value}"
            ),
            Self::NotPositiveDefinite { column } => {
                write!(f, "matrix not positive definite at column {column}")
            }
        }
    }
}

impl<T: fmt::Debug + fmt::Display> core::error::Error for Error<T> {}

/// The error of an argument that is not valid.
pub(crate) fn invalid<T>(name: &'static str, reason: &'static str) -> Error<T> {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error<T>> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// An error when a result has a value that is not finite: the arithmetic overflowed.
pub(crate) fn check_result<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error<T>> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "the result is not finite (overflow)"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite};

    #[test]
    fn checks() {
        assert_eq!(check_finite("a", 1.0_f64), Ok(()));
        assert!(matches!(
            check_finite("a", f64::NAN),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(check_finite("b", f32::INFINITY).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e: Error<f64> = Error::InvalidInput {
            name: "a",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input a: x");
        assert_eq!(
            Error::<f64>::NonFiniteValue { evaluations: 1 }.to_string(),
            "non-finite function value at the start (1 evaluations)"
        );
        assert_eq!(
            Error::IterationLimit {
                x: 1.0_f64,
                value: 0.5,
                iterations: 3,
                evaluations: 5
            }
            .to_string(),
            "limit reached after 3 iterations and 5 evaluations, best value 0.5"
        );
        assert_eq!(
            Error::<f32>::NotPositiveDefinite { column: 2 }.to_string(),
            "matrix not positive definite at column 2"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
