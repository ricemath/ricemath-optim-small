//! Table calls with shared calibration parameters and caller-owned output.
//!
//! Every row calls the scalar function without changing its arithmetic. All rows are
//! evaluated even after an error: failed rows receive NaN. The error holds the first
//! failed row and its scalar error. A length error has index `None` and leaves output
//! unchanged. Empty input with empty output succeeds without evaluating parameters.

use crate::calibration::{Curve, curve_inverse, curve_value};
use crate::error::invalid;
use crate::{Error, Float};

fn apply<T: Float>(
    curve: Curve,
    p: &[T],
    input: &[T],
    out: &mut [T],
    scalar: impl Fn(Curve, &[T], T) -> Result<T, Error<T>>,
) -> Result<(), (Option<usize>, Error<T>)> {
    if input.len() != out.len() {
        return Err((None, invalid("out", "length must equal input length")));
    }
    let mut first = None;
    for (index, (&value, slot)) in input.iter().zip(out.iter_mut()).enumerate() {
        match scalar(curve, p, value) {
            Ok(result) => *slot = result,
            Err(error) => {
                *slot = T::NAN;
                if first.is_none() {
                    first = Some((Some(index), error));
                }
            }
        }
    }
    first.map_or(Ok(()), Err)
}

/// Evaluate [`curve_value`] for each concentration with shared curve parameters.
///
/// # Usage
///
/// Pass shared curve parameters and equally sized input and output slices.
///
/// # References
///
/// Same method as `curve_value`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`curve_value`], [`curve_inverse`].
///
/// # Errors
///
/// Unequal input and output lengths return `(None, InvalidInput)` before writing.
/// Otherwise the first failed row returns `(Some(index), scalar_error)` after all rows
/// have been written; every failed row is NaN. Indices start at zero.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{batch::curve_value_batch, calibration::Curve};
/// let mut out = [0.0; 2];
/// curve_value_batch(Curve::MichaelisMenten, &[2.0, 0.0], &[1.0, 2.0], &mut out).unwrap();
/// assert_eq!(out[0], 1.0);
/// ```
pub fn curve_value_batch<T: Float>(
    curve: Curve,
    p: &[T],
    x: &[T],
    out: &mut [T],
) -> Result<(), (Option<usize>, Error<T>)> {
    apply(curve, p, x, out, curve_value)
}

/// Evaluate [`curve_inverse`] for each response with shared curve parameters.
///
/// # Usage
///
/// Pass shared curve parameters and equally sized input and output slices.
///
/// # References
///
/// Same method as `curve_inverse`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`curve_value`], [`curve_inverse`].
///
/// # Errors
///
/// Length errors leave output unchanged and have index `None`. All rows are evaluated;
/// invalid rows receive NaN and the first scalar error is returned with `Some(index)`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{batch::curve_inverse_batch, calibration::Curve};
/// let mut out = [0.0; 1];
/// curve_inverse_batch(Curve::MichaelisMenten, &[2.0, 0.0], &[1.0], &mut out).unwrap();
/// assert_eq!(out[0], 1.0);
/// ```
pub fn curve_inverse_batch<T: Float>(
    curve: Curve,
    p: &[T],
    y: &[T],
    out: &mut [T],
) -> Result<(), (Option<usize>, Error<T>)> {
    apply(curve, p, y, out, curve_inverse)
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
