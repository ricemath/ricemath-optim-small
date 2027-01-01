//! The exact input numbers through the public types, and the tool that writes the `_f32` and `_ratio` forms.

use ricemath_optim_small::{ExactNumber, Fraction};

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!((1, 3).to_f64(), Fraction::new(1, 3).and_then(Fraction::to_float));
    assert_eq!((1, 0).to_f64(), None);
}
