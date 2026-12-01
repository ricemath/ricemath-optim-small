//! Tests of golden-section search (seed): the replay of every fixture row with the routes O, X
//! and P, and properties of the method.

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::{Error, Float, Options, Stop, golden};

/// One `golden` row: the problem on the interval `[a, b]` with the options of the row.
fn golden_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a golden row names a problem");
    let s = golden(|x: T| p.f1(x), c.a(), c.b(), &c.options())?;
    assert!(s.bracket.0 <= s.x && s.x <= s.bracket.1);
    Ok(Outcome {
        values: vec![s.x, s.value],
        evals: Some(s.evaluations),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("golden", golden_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (49, 7, 42));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("golden", golden_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (35, 7, 0));
}

/// Route P: the interval order does not matter, and each iteration costs one evaluation.
#[test]
fn interval_order_and_evaluation_count() {
    let o = Options::<f64>::default();
    let f = |x: f64| x.exp() - 2.0 * x;
    let up = golden(f, -1.0, 2.0, &o).unwrap();
    let down = golden(f, 2.0, -1.0, &o).unwrap();
    assert_eq!(up.x.to_bits(), down.x.to_bits());
    assert_eq!(up.evaluations, up.iterations + 2);
    assert_eq!(up.stop, Stop::Tolerance);
    assert!((up.x - core::f64::consts::LN_2).abs() < 1e-7);
}

/// Route P: a minimum at the lower end is approached from the inside, and a NaN value inside
/// the interval counts as +infinity.
#[test]
fn edge_minimum_and_nan_values() {
    let o = Options::<f32>::default();
    let s = golden(|x: f32| x, 1.0, 3.0, &o).unwrap();
    assert!(s.x > 1.0 && s.x - 1.0 < 1e-3);
    let s = golden(
        |x: f64| {
            if x > 2.5 {
                f64::NAN
            } else {
                (x - 1.0) * (x - 1.0)
            }
        },
        0.0,
        3.0,
        &Options::default(),
    )
    .unwrap();
    assert!((s.x - 1.0).abs() < 1e-7);
}

/// Route P: the evaluation limit gives the best point so far.
#[test]
fn evaluation_limit_gives_the_best_point() {
    let mut o = Options::<f64>::default();
    o.max_evals = 6;
    match golden(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &o) {
        Err(Error::IterationLimit {
            x, evaluations: 6, ..
        }) => assert!((x - 2.0).abs() < 1.0),
        other => panic!("expected IterationLimit, got {other:?}"),
    }
}
