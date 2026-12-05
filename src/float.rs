//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point D1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a method gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the methods accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    fn from_u32(v: u32) -> Self;
    /// The length `n` as a value (`n` above `u32::MAX` gives `u32::MAX`).
    fn from_len(n: usize) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = match exponent {
        // Preserve the sign and the high payload bits, and quiet signalling NaNs.
        0x7ff => 0x7f80_0000 | (fraction >> 29) | if fraction == 0 { 0 } else { 0x0040_0000 },
        1151.. => 0x7f80_0000,
        0..873 => 0,
        _ => {
            let significand = (1_u64 << 52) | fraction;
            // Subnormals round in units of 2^-149; normals retain 24 bits.
            let shift = if exponent < 897 { 926 - exponent } else { 29 };
            let rounded = round_significand(significand, shift);
            if exponent < 897 {
                rounded
            } else {
                // The hidden bit increments the exponent field. A carry also
                // handles rounding into the next binade or into infinity.
                ((exponent - 897) << 23) + rounded
            }
        }
    };
    // The result occupies 32 bits; extract its bytes without a narrowing cast.
    let [a, b, c, d, ..] = (sign | magnitude).to_le_bytes();
    f32::from_bits(u32::from_le_bytes([a, b, c, d]))
}

fn round_significand(significand: u64, shift: u64) -> u64 {
    let retained = significand >> shift;
    let discarded = significand & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    retained + u64::from(discarded > halfway || (discarded == halfway && retained & 1 != 0))
}

fn f64_to_f64(v: f64) -> f64 {
    v
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $cbrt:path, $exp:path, $cos:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                $from(f64::from(v))
            }
            #[inline]
            fn from_len(n: usize) -> Self {
                $from(f64::from(u32::try_from(n).unwrap_or(u32::MAX)))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn cbrt(self) -> Self {
                $cbrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f64_to_f32,
    f64::from,
    libm::sqrtf,
    libm::cbrtf,
    libm::expf,
    libm::cosf
);
impl_float!(
    f64,
    u64,
    f64_to_f64,
    f64_to_f64,
    libm::sqrt,
    libm::cbrt,
    libm::exp,
    libm::cos
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::cbrt(27.0_f64).to_bits(), 3.0_f64.to_bits());
        assert_eq!(Float::cbrt(-8.0_f32).to_bits(), (-2.0_f32).to_bits());
        assert_eq!(Float::exp(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::cos(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
    }

    #[test]
    fn conversion_rounds_midpoints_and_their_neighbours() {
        // Given adjacent finite f32 values, when their midpoint and its f64
        // neighbours are converted, then rounding is nearest with ties to even.
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 0x003f_ffff, 0x007f_fffe] {
                let lower_bits = (exponent << 23) | fraction;
                let lower = f64::from(f32::from_bits(lower_bits));
                let upper = f64::from(f32::from_bits(lower_bits + 1));
                let midpoint = f64::midpoint(lower, upper);
                let even_bits = lower_bits + (lower_bits & 1);
                for (value, expected) in [
                    (lower, lower_bits),
                    (upper, lower_bits + 1),
                    (midpoint, even_bits),
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    assert_eq!(<f32 as Float>::from_f64(value).to_bits(), expected);
                    assert_eq!(
                        <f32 as Float>::from_f64(-value).to_bits(),
                        expected | 0x8000_0000
                    );
                }
            }
        }
    }

    #[test]
    fn conversion_handles_overflow_zero_and_nonfinite_values() {
        // Given conversion extremes, when narrowed, then signs, overflow and
        // the high NaN payload bits follow the original IEEE conversion.
        let overflow = f64::from(f32::MAX) + libm::scalbn(1.0, 103);
        for (value, expected) in [
            (0.0, 0),
            (-0.0, 0x8000_0000),
            (f64::MIN_POSITIVE, 0),
            (f64::from_bits(1), 0),
            (f64::MAX, f32::INFINITY.to_bits()),
            (overflow, f32::INFINITY.to_bits()),
            (f64::from_bits(overflow.to_bits() - 1), f32::MAX.to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
            (f64::NEG_INFINITY, f32::NEG_INFINITY.to_bits()),
            (f64::from_bits(0x7ff0_0000_0000_0001), 0x7fc0_0000),
            (f64::from_bits(0xfffa_aaaa_a000_0000), 0xffd5_5555),
        ] {
            assert_eq!(<f32 as Float>::from_f64(value).to_bits(), expected);
        }
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(
            <f32 as Float>::from_u32(16_777_217).to_bits(),
            16_777_216.0_f32.to_bits()
        );
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert_eq!(<f64 as Float>::from_len(7).to_bits(), 7.0_f64.to_bits());
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(<f64 as Float>::ZERO.to_bits(), 0);
        assert_eq!(<f32 as Float>::ONE.to_bits(), 1.0_f32.to_bits());
    }
}
