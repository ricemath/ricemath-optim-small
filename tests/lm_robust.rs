//! Independent oracle replay and properties for robust least squares.
use ricemath_optim_small::lm::{Loss, levenberg_marquardt_robust, lm_robust_work_len};
use ricemath_optim_small::Options;
#[test]
fn linear_fit() {
    let mut x = [0.0_f64];
    let mut work = vec![0.0; lm_robust_work_len(1, 1)];
    let fit = levenberg_marquardt_robust(
        |x, r| r[0] = x[0] - 2.0, |_, j| j[0] = 1.0,
        Loss::Linear, 1.0, &mut x, 1, &Options::default(), &mut work,
    ).unwrap();
    assert!(fit.value < 1e-12);
}
