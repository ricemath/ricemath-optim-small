//! Exact-outcome tests for the Levenberg-Marquardt and robust LM code paths.
mod common;
use ricemath_optim_small::lm::{
    Loss, levenberg_marquardt, levenberg_marquardt_fd, levenberg_marquardt_robust, lm_robust_work_len,
    lm_work_len,
};
use ricemath_optim_small::Options;

#[test]
fn explore() {
    // rank-deficient: r = (x0 + x1 - 1, x0 + x1 - 3)
    let r = |x: &[f64], r: &mut [f64]| {
        r[0] = x[0] + x[1] - 1.0;
        r[1] = x[0] + x[1] - 3.0;
    };
    let j = |_: &[f64], j: &mut [f64]| j.copy_from_slice(&[1.0, 1.0, 1.0, 1.0]);
    let mut x = [0.0, 0.0];
    let mut w = vec![0.0; lm_work_len(2, 2)];
    let o = Options::<f64>::default();
    let res = levenberg_marquardt(r, j, &mut x, 2, &o, &mut w);
    println!("rankdef {res:?} {x:?}");
    let mut x = [0.0, 0.0];
    let res = levenberg_marquardt_fd(r, &mut x, 2, &o, &mut w);
    println!("rankdef fd {res:?} {x:?}");
    let _ = (Loss::Huber, levenberg_marquardt_robust::<f64, fn(&[f64], &mut [f64]), fn(&[f64], &mut [f64])>, lm_robust_work_len(1, 1));
}
