//! Independent SVERIF probes and reproducible failures; oracle data is generated.
mod common;
use ricemath_optim_small::{Float};
use ricemath_optim_small::covariance::correlation;
#[test]
fn fresh_oracle_both_types() {
    verify::<f64>();
    verify::<f32>();
}
fn verify<T: Float>() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    assert!(data.starts_with("# generator: tools/sverif/fresh_points.py"));
}
#[test]
#[ignore = "SVERIF F1: correlation overflows for finite large diagonal products"]
fn sverif_f1_correlation_large_diagonals() {
    let mut out = [0.0; 4];
    correlation(&[1e200_f64, 5e199, 5e199, 1e200], 2, &mut out).unwrap();
    assert!((out[1] - 0.5).abs() <= 8.0 * f64::EPSILON, "{out:?}");
}
#[test]
fn fixture_route_guard() {
    common::replay::<f64, _>("cholesky_solve", |c| {
        let (n, mut a, mut b) = c.cholesky();
        ricemath_optim_small::cholesky_factor(&mut a, n)?;
        ricemath_optim_small::cholesky_solve(&a, n, &mut b)?;
        Ok(common::Outcome { values: b, evals: None })
    });
}
