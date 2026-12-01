//! The results of the methods, and the rule for a function value that is not finite.

use crate::float::Float;

/// Why a method stopped with a result. Design point D6 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Stop {
    /// The stop rule of the method (its doc) holds.
    Tolerance,
    /// Least squares: the largest `|g_i|` of `J^T r` is at most `gtol`.
    Gradient,
    /// Least squares: the step is at most the x tolerance.
    SmallStep,
    /// A 1-D method cannot make a new point (the interval holds only adjacent floats).
    NoProgress,
}

/// The result of a 1-D minimizer ([`golden`](crate::golden::golden) and `brent_min`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Scalar<T> {
    /// The best point found.
    pub x: T,
    /// The function value at `x`.
    pub value: T,
    /// The last interval `(lo, hi)`, `lo < hi`; `x` is inside it.
    pub bracket: (T, T),
    /// The iterations made.
    pub iterations: u32,
    /// The function evaluations made.
    pub evaluations: u32,
    /// Why the method stopped.
    pub stop: Stop,
}

/// Three points that bracket a minimum (`bracket_min`): `b` lies between `a` and `c`, and
/// `fb <= fa`, `fb <= fc`. The points can be in rising or in falling order.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Bracket<T> {
    /// The first end.
    pub a: T,
    /// The middle point.
    pub b: T,
    /// The other end.
    pub c: T,
    /// `f(a)`.
    pub fa: T,
    /// `f(b)`.
    pub fb: T,
    /// `f(c)`.
    pub fc: T,
    /// The function evaluations made.
    pub evaluations: u32,
}

/// The result of a method on a slice (Nelder-Mead, Powell, Levenberg-Marquardt). The best
/// point is in the caller's slice `x`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Minimum<T> {
    /// The function value at the best point (least squares: half the sum of squares of the
    /// residuals).
    pub value: T,
    /// The iterations made.
    pub iterations: u32,
    /// The function evaluations made (least squares: the calls of the residual function,
    /// also those of a finite-difference Jacobian).
    pub evaluations: u32,
    /// The Jacobians computed (least squares only; 0 for the other methods).
    pub jacobians: u32,
    /// Why the method stopped.
    pub stop: Stop,
}

/// A function value for the comparisons of a method: NaN and both infinities count as
/// `+infinity`, so such a point is never better than a finite one (design point D4).
#[inline]
pub(crate) fn value<T: Float>(v: T) -> T {
    if v.is_finite() { v } else { T::INFINITY }
}

#[cfg(test)]
mod tests {
    use super::value;

    #[test]
    fn non_finite_values_count_as_infinity() {
        assert_eq!(value(1.5_f64).to_bits(), 1.5_f64.to_bits());
        assert_eq!(value(f64::NAN).to_bits(), f64::INFINITY.to_bits());
        assert_eq!(value(f32::NEG_INFINITY).to_bits(), f32::INFINITY.to_bits());
    }
}
