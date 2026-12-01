//! Replay and property tests for finite-difference derivatives.

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::diff::{gradient_fd, jacobian_fd};
use ricemath_optim_small::{Error, Float};

fn bits<T: Float>(x: &[T]) -> Vec<u64> {
    x.iter().map(|v| v.to_f64().to_bits()).collect()
}

fn gradient_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a derivative row names a problem");
    let mut x = c.x0::<T>();
    if c.variant == "empty_x" {
        x.clear();
    }
    let n = x.len();
    let mut g = vec![T::ZERO; n - usize::from(c.variant == "short_g")];
    let before = bits(&x);
    let result = gradient_fd(|v: &[T]| p.f(v), &mut x, &mut g);
    assert_eq!(bits(&x), before);
    let e = result?;
    assert_eq!(usize::try_from(e).unwrap(), 2 * n);
    Ok(Outcome {
        values: g,
        evals: Some(e),
    })
}

fn jacobian_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a derivative row names a problem");
    let mut x = c.x0::<T>();
    let n = x.len();
    let m = p.m();
    let mut r0 = vec![T::ZERO; m];
    p.residual(&x, &mut r0);
    if c.variant == "empty_r0" {
        r0.clear();
    }
    let mut jac = vec![T::ZERO; m * n - usize::from(c.variant == "short_jac")];
    let mut work = vec![T::ZERO; m - usize::from(c.variant == "short_work")];
    let before = bits(&x);
    let result = jacobian_fd(
        |v: &[T], r: &mut [T]| p.residual(v, r),
        &mut x,
        &r0,
        &mut jac,
        &mut work,
    );
    assert_eq!(bits(&x), before);
    let e = result?;
    assert_eq!(usize::try_from(e).unwrap(), n);
    Ok(Outcome {
        values: jac,
        evals: Some(e),
    })
}

#[test]
fn replay_f64() {
    let g = common::replay::<f64, _>("gradient_fd", gradient_row);
    assert_eq!((g.rows, g.error_rows), (38, 4));
    let j = common::replay::<f64, _>("jacobian_fd", jacobian_row);
    assert_eq!((j.rows, j.error_rows), (60, 4));
}

#[test]
fn replay_f32() {
    let g = common::replay::<f32, _>("gradient_fd", gradient_row);
    assert_eq!((g.rows, g.error_rows), (38, 4));
    let j = common::replay::<f32, _>("jacobian_fd", jacobian_row);
    assert_eq!((j.rows, j.error_rows), (60, 4));
}

#[test]
fn polynomial_gradient() {
    let mut x = [1.0_f64, 2.0];
    let mut g = [0.0; 2];
    let mut calls = 0;
    let e = gradient_fd(
        |v| {
            calls += 1;
            v[0] * v[0] + 3.0 * v[1]
        },
        &mut x,
        &mut g,
    )
    .unwrap();
    assert_eq!((e, calls), (4, 4));
    assert!((g[0] - 2.0).abs() < 1e-9);
    assert!((g[1] - 3.0).abs() < 1e-9);
    assert_eq!(x.map(f64::to_bits), [1.0_f64, 2.0].map(f64::to_bits));
}

#[test]
fn linear_jacobian() {
    let mut x = [0.5_f64, 0.0];
    let mut jac = [0.0; 4];
    let mut calls = 0;
    let e = jacobian_fd(
        |v, r| {
            calls += 1;
            r[0] = v[0] + 2.0 * v[1];
            r[1] = 3.0 * v[0];
        },
        &mut x,
        &[0.5, 1.5],
        &mut jac,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_eq!((e, calls), (2, 2));
    for (got, want) in jac.into_iter().zip([1.0, 2.0, 3.0, 0.0]) {
        assert!((got - want).abs() < 1e-6);
    }
    assert_eq!(x.map(f64::to_bits), [0.5_f64, 0.0].map(f64::to_bits));
}

fn restoration<T: Float>() {
    let mut x = [T::ZERO, -T::ZERO, -T::TWO];
    let before = bits(&x);
    let mut calls = 0;
    let e = gradient_fd(
        |v| {
            calls += 1;
            v.iter().fold(T::ZERO, |s, a| s + *a * *a)
        },
        &mut x,
        &mut [T::ZERO; 3],
    )
    .unwrap();
    assert_eq!((e, calls), (6, 6));
    assert_eq!(bits(&x), before);
    let e = jacobian_fd(
        |v, r| r[0] = v.iter().fold(T::ZERO, |s, a| s + *a),
        &mut x,
        &[-T::TWO],
        &mut [T::ZERO; 3],
        &mut [T::ZERO],
    )
    .unwrap();
    assert_eq!(e, 3);
    assert_eq!(bits(&x), before);
    for fail_at in 1..=6 {
        let mut calls = 0;
        let err = gradient_fd(
            |_| {
                calls += 1;
                if calls == fail_at { T::NAN } else { T::ZERO }
            },
            &mut x,
            &mut [T::ZERO; 3],
        );
        assert!(matches!(err, Err(Error::NonFiniteValue { .. })));
        assert_eq!(bits(&x), before);
    }
    for fail_at in 1..=3 {
        let mut calls = 0;
        let err = jacobian_fd(
            |_, r| {
                calls += 1;
                r[0] = if calls == fail_at {
                    T::INFINITY
                } else {
                    T::ZERO
                };
            },
            &mut x,
            &[T::ZERO],
            &mut [T::ZERO; 3],
            &mut [T::ZERO],
        );
        assert!(matches!(err, Err(Error::NonFiniteValue { .. })));
        assert_eq!(bits(&x), before);
    }
}

#[test]
fn restoration_on_success_and_nonfinite_values() {
    restoration::<f64>();
    restoration::<f32>();
}
