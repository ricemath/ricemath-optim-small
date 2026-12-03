//! Exact-outcome tests for the Levenberg-Marquardt and robust LM code paths.
use ricemath_optim_small::lm::{levenberg_marquardt, lm_work_len};
use ricemath_optim_small::Options;

#[test]
fn explore() {
    for (name, p) in [("cubic", 3), ("quint", 5)] {
        let r = move |x: &[f64], r: &mut [f64]| {
            let v = (x[0] + x[1] - 1.0).powi(p);
            r[0] = v;
            r[1] = v;
        };
        let j = move |x: &[f64], j: &mut [f64]| {
            let d = f64::from(p) * (x[0] + x[1] - 1.0).powi(p - 1);
            j.copy_from_slice(&[d, d, d, d]);
        };
        let mut x = [0.0, 0.0];
        let mut w = vec![0.0; lm_work_len(2, 2)];
        let mut o = Options::<f64>::default();
        o.xtol_abs = 0.0;
        o.xtol_rel = 0.0;
        o.max_iter = 400;
        let res = levenberg_marquardt(r, j, &mut x, 2, &o, &mut w);
        println!("{name} {res:?} {x:?}");
    }
}
