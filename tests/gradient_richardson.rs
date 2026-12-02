//! Richardson gradient and scalar derivative behavior.
use ricemath_optim_small::diff::{derivative_richardson, gradient_richardson};
use ricemath_optim_small::{Error, Float};

fn bits<T: Float>(x: &[T]) -> Vec<u64> { x.iter().map(|v| v.to_f64().to_bits()).collect() }

#[test]
fn cubic_gradient_count_and_restore() {
    let mut x = [0.0_f64, 2.0];
    let before = bits(&x);
    let mut g = [0.0; 2];
    let mut calls = 0;
    let n = gradient_richardson(|v| { calls += 1; v[0] * v[0] * v[0] + v[1] * v[1] * v[1] }, &mut x, &mut g).unwrap();
    assert_eq!((n, calls, bits(&x)), (16, 16, before));
    assert!((g[0]).abs() < 1e-6);
    assert!((g[1] - 12.0).abs() < 1e-6);
}

#[test]
fn scalar_derivative_and_nonfinite_sample() {
    let (d, n) = derivative_richardson(|v: f64| v * v * v, 2.0).unwrap();
    assert_eq!(n, 4);
    assert!((d - 12.0).abs() < 1e-6);
    let e = derivative_richardson(|_| f64::NAN, 1.0).unwrap_err();
    assert!(matches!(e, Error::NonFiniteValue { evaluations: 2 }));
}

#[test]
fn invalid_inputs_are_rejected_before_calls() {
    let mut calls = 0;
    let mut empty: [f64; 0] = [];
    let mut out = [];
    assert!(matches!(gradient_richardson(|_| { calls += 1; 0.0 }, &mut empty, &mut out), Err(Error::InvalidInput { name: "x", .. })));
    assert_eq!(calls, 0);
}
