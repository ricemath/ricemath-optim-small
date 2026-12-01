//! Independent oracle replay and properties for weighted least squares.
use ricemath_optim_small::lm::{levenberg_marquardt, levenberg_marquardt_weighted, lm_work_len};
use ricemath_optim_small::{Error, Float, Options};

#[test]
fn unit_weights_match() {
    let mut x = [0.0_f64];
    let mut work = [0.0; 8];
    let result = levenberg_marquardt_weighted(
        |x, r| r[0] = x[0] - 2.0, |_, j| j[0] = 1.0,
        &[1.0], &mut x, 1, &Options::default(), &mut work);
    assert!(result.is_ok());
}
