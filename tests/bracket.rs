//! Replay and property tests for the downhill bracket search.

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::bracket::bracket_min;
use ricemath_optim_small::{Error, Float, Options};

/// True when `b` lies strictly between `a` and `c` and `fb` is at most both end values.
fn bracket_holds<T: Float>(a: T, b: T, c: T, fa: T, fb: T, fc: T) -> bool {
    let between = (a < b && b < c) || (c < b && b < a);
    between && fb <= fa && fb <= fc
}

/// One `bracket_min` row: the problem from the two start points with the options of the row.
fn bracket_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a bracket row names a problem");
    let r = bracket_min(|x: T| p.f1(x), c.a(), c.b(), &c.options())?;
    assert!(
        bracket_holds(r.a, r.b, r.c, r.fa, r.fb, r.fc),
        "bracket property failed for {} {}",
        c.problem,
        c.variant
    );
    Ok(Outcome {
        values: vec![r.a, r.b, r.c, r.fa, r.fb, r.fc],
        evals: Some(r.evaluations),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("bracket_min", bracket_row);
    assert_eq!((r.rows, r.error_rows), (52, 4));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("bracket_min", bracket_row);
    assert_eq!((r.rows, r.error_rows), (52, 4));
}

/// Route P: an uphill pair is swapped, so both orders bracket the same parabola.
#[test]
fn uphill_start_is_swapped() {
    let o = Options::<f64>::default();
    let f = |x: f64| {
        let d = x - 2.0;
        d * d
    };
    let down = bracket_min(f, 5.0, 4.0, &o).unwrap();
    let up = bracket_min(f, 4.0, 5.0, &o).unwrap();
    assert_eq!(down.a.to_bits(), up.a.to_bits());
    assert_eq!(down.b.to_bits(), up.b.to_bits());
    assert_eq!(down.c.to_bits(), up.c.to_bits());
    assert_eq!(down.fa.to_bits(), up.fa.to_bits());
    assert_eq!(down.fb.to_bits(), up.fb.to_bits());
    assert_eq!(down.fc.to_bits(), up.fc.to_bits());
    assert!(bracket_holds(up.a, up.b, up.c, up.fa, up.fb, up.fc));
    let lo = up.a.min(up.c);
    let hi = up.a.max(up.c);
    assert!(lo < 2.0 && 2.0 < hi);
}

/// Route P: a function that falls without end stops at `max_evals` with that count.
#[test]
fn falling_line_hits_the_evaluation_limit() {
    let mut o = Options::<f64>::default();
    o.max_evals = 10;
    match bracket_min(|x: f64| x, 3.0, 2.0, &o) {
        Err(Error::IterationLimit {
            evaluations: 10,
            iterations: 0,
            x,
            value,
        }) => {
            assert!(x.is_finite());
            assert_eq!(x.to_bits(), value.to_bits());
        }
        other => panic!("expected IterationLimit, got {other:?}"),
    }
}

/// Route P: a non-finite value at the first start point is `NonFiniteValue`.
#[test]
fn nan_at_the_first_start_point() {
    match bracket_min(|_x: f64| f64::NAN, 0.0, 1.0, &Options::default()) {
        Err(Error::NonFiniteValue { evaluations: 1 }) => {}
        other => panic!("expected NonFiniteValue, got {other:?}"),
    }
}
