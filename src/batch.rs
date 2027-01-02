//! Batch calls for tables: one call for all rows of a table of readings or concentrations.
//!
//! A loop over a table in a slow language costs more than the formula. Each `<name>_batch`
//! takes one slice for each input and writes into a result slice of the caller. It does not
//! allocate. The plain function is the definition: each element has the same bits as the plain
//! function gives for the same row. The loop calls the plain function and reorders no sum.
use crate::calibration::{Curve, curve_inverse, curve_value};
use crate::error::{Error, invalid};

/// The first row of a batch call with an invalid input, and the error of the plain function.
///
/// For a length error, `index` is `usize::MAX`: no row is to blame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchError {
    /// The position of the first invalid row, or `usize::MAX` for a length error.
    pub index: usize,
    /// The error that the plain function returns for that row.
    pub error: Error<f64>,
}

fn run(
    input: &[f64],
    out: &mut [f64],
    mut plain: impl FnMut(f64) -> Result<f64, Error<f64>>,
) -> Result<(), BatchError> {
    if input.len() != out.len() {
        return Err(BatchError {
            index: usize::MAX,
            error: invalid(
                "out",
                "the result slice must have the length of the input slice",
            ),
        });
    }
    let mut first = None;
    for (i, (slot, &v)) in out.iter_mut().zip(input).enumerate() {
        match plain(v) {
            Ok(r) => *slot = r,
            Err(error) => {
                *slot = f64::NAN;
                first.get_or_insert(BatchError { index: i, error });
            }
        }
    }
    first.map_or(Ok(()), Err)
}

/// The response of a calibration curve at each concentration of a table.
///
/// `out[i]` is the result of [`curve_value`] for `x[i]`, with the same bits. An element with an
/// invalid input gets NaN, and the call goes on with the next element.
///
/// # Usage
///
/// Use it for a table of concentrations. `out` must have the length of `x`.
///
/// # Errors
///
/// Returns the first row with an invalid input, with the error of [`curve_value`] for that row.
/// A length difference between `x` and `out` is `InvalidInput` for `out`, with no element written.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::batch::curve_value_batch;
/// use ricemath_optim_small::calibration::Curve;
/// let p = [10.0_f64, 2.0, 0.0, 1.0];
/// let mut out = [0.0; 2];
/// curve_value_batch(Curve::Logistic4, &p, &[1.0, 1.0], &mut out).unwrap();
/// assert!((out[0] - 5.5).abs() < 1e-14 && out[0].to_bits() == out[1].to_bits());
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_value`.
/// - Kind: definition; the plain function is the definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_value`] for one concentration; [`curve_inverse_batch`] for the other direction.
pub fn curve_value_batch(
    curve: Curve,
    p: &[f64],
    x: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    run(x, out, |v| curve_value(curve, p, v))
}

/// The concentration of a calibration curve for each response of a table.
///
/// `out[i]` is the result of [`curve_inverse`] for `y[i]`, with the same bits. An element with
/// an invalid input gets NaN, and the call goes on with the next element.
///
/// # Usage
///
/// Use it for a table of readings. `out` must have the length of `y`.
///
/// # Errors
///
/// Returns the first row with an invalid input, with the error of [`curve_inverse`] for that row.
/// A length difference between `y` and `out` is `InvalidInput` for `out`, with no element written.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::batch::curve_inverse_batch;
/// use ricemath_optim_small::calibration::Curve;
/// let p = [0.0_f64, 1.0, 0.0, 10.0];
/// let mut out = [0.0; 1];
/// curve_inverse_batch(Curve::Logistic4, &p, &[5.0], &mut out).unwrap();
/// assert!((out[0] - 1.0).abs() < 1e-14);
/// ```
///
/// # References
///
/// - How it works: `docs/methods/calibration.md#curve_inverse`.
/// - Kind: definition; the plain function is the definition.
/// - Status: complete.
///
/// # See also
///
/// [`curve_inverse`] for one reading; [`curve_value_batch`] for the other direction.
pub fn curve_inverse_batch(
    curve: Curve,
    p: &[f64],
    y: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    run(y, out, |v| curve_inverse(curve, p, v))
}
