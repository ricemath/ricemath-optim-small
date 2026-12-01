//! Replay and property tests for Brent's bounded minimizer.

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::brent::brent_min;
use ricemath_optim_small::{Error, Float, Options, Stop, golden};

fn brent_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a Brent row names a problem");
    let s = brent_min(|x: T| p.f1(x), c.a(), c.b(), &c.options())?;
    assert!(s.bracket.0 <= s.x && s.x <= s.bracket.1);
    assert_eq!(s.evaluations, s.iterations + 1);
    assert_eq!(s.stop, Stop::Tolerance);
    Ok(Outcome {
        values: vec![s.x, s.value],
        evals: Some(s.evaluations),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("brent_min", brent_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (49, 7, 42));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("brent_min", brent_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (35, 7, 0));
}

#[test]
fn fewer_evaluations_than_golden_over_fixture_value_rows() {
    let (mut brent_evals, mut golden_evals) = (0_u64, 0_u64);
    common::replay::<f64, _>("brent_min", |c| {
        let out = brent_row::<f64>(c)?;
        let p = c.problem().expect("a Brent row names a problem");
        let s = golden(|x: f64| p.f1(x), c.a(), c.b(), &c.options()).unwrap();
        brent_evals += u64::from(out.evals.unwrap());
        golden_evals += u64::from(s.evaluations);
        Ok(out)
    });
    assert!(brent_evals > 0 && brent_evals < golden_evals);
}

#[test]
fn interval_order_does_not_matter() {
    let o = Options::<f64>::default();
    let f = |x: f64| Float::exp(x) - 2.0 * x;
    let up = brent_min(f, -1.0, 2.0, &o).unwrap();
    let down = brent_min(f, 2.0, -1.0, &o).unwrap();
    assert_eq!(up.x.to_bits(), down.x.to_bits());
    assert!((up.x - core::f64::consts::LN_2).abs() < 1e-7);
}

#[test]
fn nan_trial_values_count_as_infinity() {
    let o = Options::<f64>::default();
    let s = brent_min(
        |x: f64| if x > 2.5 { f64::NAN } else { (x - 1.0).powi(2) },
        0.0,
        3.0,
        &o,
    )
    .unwrap();
    assert!((s.x - 1.0).abs() < 1e-7);
    // Force a non-finite second evaluation to exercise the rejected-trial rule.
    let mut calls = 0;
    let s = brent_min(
        |x: f64| {
            calls += 1;
            if calls == 2 {
                f64::NAN
            } else {
                (x - 1.0).powi(2)
            }
        },
        0.0,
        3.0,
        &o,
    )
    .unwrap();
    assert!((s.x - 1.0).abs() < 1e-7);
    assert_eq!(s.evaluations, calls);
}

#[test]
fn equal_endpoints_are_invalid_before_evaluation() {
    let mut calls = 0;
    let result = brent_min(
        |x: f32| {
            calls += 1;
            x * x
        },
        1.0,
        1.0,
        &Options::default(),
    );
    assert!(matches!(result, Err(Error::InvalidInput { name: "b", .. })));
    assert_eq!(calls, 0);
}
