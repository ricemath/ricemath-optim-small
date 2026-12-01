//! Oracle replay and properties for the central-difference Hessian.
use ricemath_optim_small::diff::hessian_fd;
use ricemath_optim_small::{Error, Float};

fn bits<T: Float>(x: &[T]) -> Vec<u64> {
    x.iter().map(|v| v.to_f64().to_bits()).collect()
}

fn quadratic<T: Float>() {
    let mut x = [T::ONE, -T::ZERO];
    let before = bits(&x);
    let mut h = [T::NAN; 5];
    let mut calls = 0;
    let count = hessian_fd(|v| {
        calls += 1;
        v[0] * v[0] + T::TWO * v[0] * v[1] + T::from_f64(3.0) * v[1] * v[1]
    }, &mut x, &mut h).unwrap();
    assert_eq!((count, calls), (9, 9));
    assert_eq!(bits(&x), before);
    for (got, want) in h.iter().zip([2.0, 2.0, 2.0, 6.0]) {
        assert!((got.to_f64() - want).abs() <= 16.0 * T::EPSILON.sqrt().to_f64());
    }
    assert_eq!(h[1].to_f64().to_bits(), h[2].to_f64().to_bits());
    assert!(h[4].is_nan());
}

#[test]
fn quadratic_matrix_symmetry_and_restoration() {
    quadratic::<f64>();
    quadratic::<f32>();
}
