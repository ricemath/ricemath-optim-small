//! Tests of the Cholesky factor and the solve: every fixture row on the routes O, X and P,
//! and the properties of the method.

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::linalg::{cholesky_factor, cholesky_solve};
use ricemath_optim_small::{Error, Float};

/// One `cholesky_solve` row: factor `a`, then solve, and return the solution `b`.
fn cholesky_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let (n, mut a, mut b) = c.cholesky::<T>();
    cholesky_factor(&mut a, n)?;
    cholesky_solve(&a, n, &mut b)?;
    Ok(Outcome {
        values: b,
        evals: None,
    })
}

fn same<T: Float>(got: T, want: T) {
    assert_eq!(got.to_f64().to_bits(), want.to_f64().to_bits());
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("cholesky_solve", cholesky_row);
    assert_eq!((r.rows, r.error_rows), (19, 4));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("cholesky_solve", cholesky_row);
    assert_eq!((r.rows, r.error_rows), (19, 4));
}

/// Route P: `[[4, 2], [2, 3]]` factors as `[[2, 0], [1, sqrt 2]]` with the upper entry left
/// as it was, and `b = [2, 1]` solves as `[0.5, 0]`. A value past `n * n` or `n` is not
/// touched. An NaN in the upper triangle is not read.
fn sample<T: Float>() {
    let mut a = [
        T::from_f64(4.0),
        T::from_f64(2.0),
        T::from_f64(2.0),
        T::from_f64(3.0),
        T::from_f64(9.0),
    ];
    cholesky_factor(&mut a, 2).unwrap();
    same(a[0], T::TWO);
    same(a[1], T::TWO);
    same(a[2], T::ONE);
    same(a[3], T::TWO.sqrt());
    same(a[4], T::from_f64(9.0));
    let mut b = [T::from_f64(2.0), T::ONE, T::from_f64(8.0)];
    cholesky_solve(&a, 2, &mut b).unwrap();
    same(b[0], T::HALF);
    same(b[1], T::ZERO);
    same(b[2], T::from_f64(8.0));

    let mut poisoned = [T::from_f64(4.0), T::NAN, T::from_f64(2.0), T::from_f64(3.0)];
    cholesky_factor(&mut poisoned, 2).unwrap();
    assert!(poisoned[1].is_nan());
    same(poisoned[0], T::TWO);
    same(poisoned[2], T::ONE);
    same(poisoned[3], T::TWO.sqrt());
    let mut rhs = [T::from_f64(2.0), T::ONE];
    cholesky_solve(&poisoned, 2, &mut rhs).unwrap();
    same(rhs[0], T::HALF);
    same(rhs[1], T::ZERO);
}

#[test]
fn sample_factor_and_solve_f64() {
    sample::<f64>();
}

#[test]
fn sample_factor_and_solve_f32() {
    sample::<f32>();
}

/// A 3 by 3 factor with two-term dots, exact in both types. The upper triangle stays.
fn exact_three<T: Float>() {
    let mut a = [
        T::ONE,
        T::TWO,
        T::from_f64(3.0),
        T::TWO,
        T::from_f64(5.0),
        T::from_f64(10.0),
        T::from_f64(3.0),
        T::from_f64(10.0),
        T::from_f64(26.0),
    ];
    cholesky_factor(&mut a, 3).unwrap();
    same(a[0], T::ONE);
    same(a[1], T::TWO);
    same(a[2], T::from_f64(3.0));
    same(a[3], T::TWO);
    same(a[4], T::ONE);
    same(a[5], T::from_f64(10.0));
    same(a[6], T::from_f64(3.0));
    same(a[7], T::from_f64(4.0));
    same(a[8], T::ONE);
    let mut b = [T::from_f64(6.0), T::from_f64(17.0), T::from_f64(39.0)];
    cholesky_solve(&a, 3, &mut b).unwrap();
    same(b[0], T::ONE);
    same(b[1], T::ONE);
    same(b[2], T::ONE);
}

#[test]
fn exact_three_by_three() {
    exact_three::<f64>();
    exact_three::<f32>();
}

fn not_pd<T: Float>() {
    let mut indefinite = [T::ONE, T::TWO, T::TWO, T::ONE];
    assert!(matches!(
        cholesky_factor(&mut indefinite, 2),
        Err(Error::NotPositiveDefinite { column: 1 })
    ));
    let mut zero = [T::ZERO, T::ONE, T::ONE, T::ONE];
    assert!(matches!(
        cholesky_factor(&mut zero, 2),
        Err(Error::NotPositiveDefinite { column: 0 })
    ));
    let mut negative = [T::from_f64(-1.0), T::ZERO, T::ZERO, T::ONE];
    assert!(matches!(
        cholesky_factor(&mut negative, 2),
        Err(Error::NotPositiveDefinite { column: 0 })
    ));
    let mut nan = [T::NAN, T::ZERO, T::ZERO, T::ONE];
    assert!(matches!(
        cholesky_factor(&mut nan, 2),
        Err(Error::NotPositiveDefinite { column: 0 })
    ));
}

#[test]
fn not_positive_definite() {
    not_pd::<f64>();
    not_pd::<f32>();
}

fn input_name<T: Float>(result: Result<(), Error<T>>, name: &str) {
    match result {
        Err(Error::InvalidInput { name: got, .. }) => assert_eq!(got, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

fn input_errors_of<T: Float>() {
    input_name(cholesky_factor(&mut [T::ONE], 0), "n");
    input_name(cholesky_factor(&mut [T::ONE, T::ZERO, T::ZERO], 2), "a");
    input_name(cholesky_solve(&[T::ONE], 0, &mut [T::ONE]), "n");
    input_name(cholesky_solve(&[T::ONE], 2, &mut [T::ONE, T::ONE]), "l");
    let eye = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    input_name(cholesky_solve(&eye, 2, &mut [T::ONE]), "b");
    input_name(cholesky_solve::<T>(&[], 0, &mut []), "n");
    input_name(cholesky_factor::<T>(&mut [], usize::MAX), "a");
    input_name(cholesky_solve::<T>(&[], usize::MAX, &mut []), "l");

    // Invalid dimensions are rejected before any caller memory is changed.
    let mut short_matrix = [T::from_f64(4.0), T::TWO, T::TWO];
    input_name(cholesky_factor(&mut short_matrix, 2), "a");
    same(short_matrix[0], T::from_f64(4.0));
    let mut short_rhs = [T::from_f64(8.0)];
    input_name(cholesky_solve(&eye, 2, &mut short_rhs), "b");
    same(short_rhs[0], T::from_f64(8.0));
    input_name(cholesky_solve(&[], 2, &mut short_rhs), "l");
    same(short_rhs[0], T::from_f64(8.0));
}

#[test]
fn input_errors() {
    input_errors_of::<f64>();
    input_errors_of::<f32>();
}

/// The identity factor does not change `b`.
fn identity_keeps<T: Float>() {
    let eye = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    let mut b = [T::from_f64(3.0), T::from_f64(-4.0), T::from_f64(5.0)];
    cholesky_solve(&eye, 2, &mut b).unwrap();
    same(b[0], T::from_f64(3.0));
    same(b[1], T::from_f64(-4.0));
    same(b[2], T::from_f64(5.0));
    let eye1 = [T::ONE];
    let mut c = [T::from_f64(7.0)];
    cholesky_solve(&eye1, 1, &mut c).unwrap();
    same(c[0], T::from_f64(7.0));
}

#[test]
fn identity_leaves_the_right_hand_side() {
    identity_keeps::<f64>();
    identity_keeps::<f32>();
}
