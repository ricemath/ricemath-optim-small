//! Replay and property tests for least-squares parameter covariance.

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::covariance::covariance;
use ricemath_optim_small::{Error, Float};

fn covariance_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let (m, n, jac, cost) = c.covariance::<T>();
    let mut cov = vec![T::ZERO; (n * n).saturating_sub(usize::from(c.variant == "short_cov"))];
    let mut work =
        vec![T::ZERO; (n * n + n).saturating_sub(usize::from(c.variant == "short_work"))];
    covariance(&jac, m, n, cost, &mut cov, &mut work)?;
    Ok(Outcome {
        values: cov,
        evals: None,
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("covariance", covariance_row);
    assert_eq!((r.rows, r.error_rows), (28, 6));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("covariance", covariance_row);
    assert_eq!((r.rows, r.error_rows), (28, 6));
}

/// Route P/X: symmetry and the independent normal-equation identity, in both types.
fn matrix_properties<T: Float>() {
    let jac = [1.0, 2.0, 2.0, -1.0, 1.0, 1.0, 3.0, 1.0].map(T::from_f64);
    let mut cov = [T::ZERO; 5];
    let mut work = [T::ZERO; 7];
    cov[4] = T::from_f64(19.0);
    work[6] = T::from_f64(23.0);
    covariance(&jac, 4, 2, T::from_f64(3.0), &mut cov, &mut work).unwrap();
    let eps = T::EPSILON.to_f64();
    assert!((cov[1] - cov[2]).abs().to_f64() <= 64.0 * eps * cov[1].abs().to_f64());
    // J^T J = [[15, 4], [4, 7]], s^2 = 3. Check A cov = s^2 I.
    for (i, row) in [[15.0, 4.0], [4.0, 7.0]].iter().enumerate() {
        for j in 0..2 {
            let terms = [row[0] * cov[j].to_f64(), row[1] * cov[2 + j].to_f64()];
            let want = if i == j { 3.0 } else { 0.0 };
            let bound = 64.0 * eps * (terms[0].abs() + terms[1].abs());
            assert!((terms[0] + terms[1] - want).abs() <= bound);
        }
    }
    assert_eq!(cov[4].to_f64().to_bits(), 19.0_f64.to_bits());
    assert_eq!(work[6].to_f64().to_bits(), 23.0_f64.to_bits());
}

#[test]
fn symmetry_and_normal_equation_identity() {
    matrix_properties::<f64>();
    matrix_properties::<f32>();
}

fn scalar_and_singular<T: Float>() {
    let mut cov = [T::ZERO];
    let mut work = [T::ZERO; 2];
    covariance(&[T::ONE; 3], 3, 1, T::ONE, &mut cov, &mut work).unwrap();
    assert!((cov[0] - T::ONE / T::from_f64(3.0)).abs() <= T::EPSILON);
    covariance(&[T::ONE; 3], 3, 1, T::ZERO, &mut cov, &mut work).unwrap();
    assert_eq!(cov[0].to_f64().to_bits(), 0.0_f64.to_bits());
    let jac = [T::ONE, T::ZERO, T::ONE, T::ZERO, T::ONE, T::ZERO];
    assert!(matches!(
        covariance(&jac, 3, 2, T::ONE, &mut [T::ZERO; 4], &mut [T::ZERO; 6]),
        Err(Error::NotPositiveDefinite { column: 1 })
    ));
}

#[test]
fn scalar_variance_zero_cost_and_zero_column() {
    scalar_and_singular::<f64>();
    scalar_and_singular::<f32>();
}

fn input_name<T: Float>(result: Result<(), Error<T>>, name: &str) {
    match result {
        Err(Error::InvalidInput { name: got, .. }) => assert_eq!(got, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

fn input_errors<T: Float>() {
    let mut cov = [T::from_f64(7.0)];
    let mut work = [T::from_f64(9.0); 2];
    input_name(covariance(&[], 0, 0, T::NAN, &mut cov, &mut work), "n");
    input_name(covariance(&[], 1, 1, T::NAN, &mut cov, &mut work), "m");
    input_name(covariance(&[], 3, 1, T::NAN, &mut cov, &mut work), "jac");
    for cost in [-T::ONE, T::NAN, T::INFINITY] {
        input_name(
            covariance(&[T::ONE; 3], 3, 1, cost, &mut [], &mut []),
            "cost",
        );
    }
    input_name(
        covariance(&[T::ONE; 3], 3, 1, T::ONE, &mut [], &mut []),
        "cov",
    );
    input_name(
        covariance(&[T::ONE; 3], 3, 1, T::ONE, &mut cov, &mut work[..1]),
        "work",
    );
    input_name(
        covariance(&[], usize::MAX, 2, T::ONE, &mut cov, &mut work),
        "jac",
    );
    assert_eq!(cov[0].to_f64().to_bits(), 7.0_f64.to_bits());
    for value in work {
        assert_eq!(value.to_f64().to_bits(), 9.0_f64.to_bits());
    }
}

#[test]
fn input_order_and_unchanged_buffers() {
    input_errors::<f64>();
    input_errors::<f32>();
}
