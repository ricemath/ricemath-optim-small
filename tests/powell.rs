//! Tests of Powell's direction-set method: fixture replay and route P.

mod common;

use common::problems::Problem;
use common::{Case, Outcome};
use ricemath_optim_small::powell::{powell, powell_work_len};
use ricemath_optim_small::{Error, Float, Options};

/// One `powell` row. `empty_x` passes an empty point; `short_work` drops one work value.
fn powell_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a powell row names a problem");
    let mut x = if c.variant == "empty_x" {
        Vec::new()
    } else {
        c.x0::<T>()
    };
    let mut len = powell_work_len(x.len());
    if c.variant == "short_work" {
        len = len.saturating_sub(1);
    }
    let mut work = vec![T::ZERO; len];
    let m = powell(|v: &[T]| p.f(v), &mut x, &c.options(), &mut work)?;
    let mut values = x;
    values.push(m.value);
    Ok(Outcome {
        values,
        evals: Some(m.evaluations),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("powell", powell_row);
    assert_eq!((r.rows, r.error_rows), (54, 6));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("powell", powell_row);
    assert_eq!((r.rows, r.error_rows), (30, 6));
}

/// Route P: the work length is `n n + 3 n`.
#[test]
fn work_length() {
    assert_eq!(powell_work_len(2), 10);
    assert_eq!(powell_work_len(4), 28);
}

/// Route P: Booth from the origin with the default options.
#[test]
fn booth_from_the_origin() {
    let p = Problem::Booth;
    let mut x = vec![0.0_f64, 0.0];
    let mut work = vec![0.0; powell_work_len(x.len())];
    powell(|v: &[f64]| p.f(v), &mut x, &Options::default(), &mut work).unwrap();
    assert!((x[0] - 1.0).abs() < 1e-6);
    assert!((x[1] - 3.0).abs() < 1e-6);
}

/// Route P: the value is never above `f(x0)`.
#[test]
fn value_not_above_start() {
    for p in [
        Problem::Sphere3,
        Problem::Beale,
        Problem::Ellipse4,
        Problem::Far2,
    ] {
        let mut x = match p {
            Problem::Sphere3 => vec![0.0_f64; 3],
            Problem::Ellipse4 => vec![0.0_f64; 4],
            _ => vec![1.0_f64, 1.0],
        };
        let start = p.f(&x);
        let mut work = vec![0.0; powell_work_len(x.len())];
        let m = powell(|v: &[f64]| p.f(v), &mut x, &Options::default(), &mut work).unwrap();
        assert!(m.value <= start);
    }
}

/// Route P: `max_evals = 12` stops with `IterationLimit`.
#[test]
fn evaluation_limit() {
    let p = Problem::Rosenbrock;
    let mut options = Options::<f64>::default();
    options.max_evals = 12;
    let mut x = vec![-1.2_f64, 1.0];
    let mut work = vec![0.0; powell_work_len(x.len())];
    let r = powell(|v: &[f64]| p.f(v), &mut x, &options, &mut work);
    assert!(matches!(r, Err(Error::IterationLimit { .. })));
}
