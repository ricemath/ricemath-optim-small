//! Tests of the Nelder-Mead simplex method: fixture replay and route P.

mod common;

use common::problems::Problem;
use common::{Case, Outcome};
use ricemath_optim_small::nelder_mead::{nelder_mead, nelder_mead_work_len};
use ricemath_optim_small::{Error, Float, Options, Stop};

/// One `nelder_mead` row. `empty_x` passes an empty point; `short_work` drops one work value.
fn nelder_mead_row<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a nelder_mead row names a problem");
    let mut x = if c.variant == "empty_x" {
        Vec::new()
    } else {
        c.x0::<T>()
    };
    let mut len = nelder_mead_work_len(x.len());
    if c.variant == "short_work" {
        len = len.saturating_sub(1);
    }
    let mut work = vec![T::ZERO; len];
    let m = nelder_mead(|v: &[T]| p.f(v), &mut x, &c.options(), &mut work)?;
    let mut values = x;
    values.push(m.value);
    Ok(Outcome {
        values,
        evals: Some(m.evaluations),
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("nelder_mead", nelder_mead_row);
    assert_eq!((r.rows, r.error_rows), (54, 6));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("nelder_mead", nelder_mead_row);
    assert_eq!((r.rows, r.error_rows), (30, 6));
}

/// Route P: the work length is `(n + 1) n + (n + 1) + 3 n`.
#[test]
fn work_length() {
    assert_eq!(nelder_mead_work_len(2), 15);
    assert_eq!(nelder_mead_work_len(4), 37);
}

/// Route P: Rosenbrock from `(-1.2, 1)` with the default options.
#[test]
fn rosenbrock_from_the_standard_start() {
    let p = Problem::Rosenbrock;
    let mut x = vec![-1.2_f64, 1.0];
    let start = p.f(&x);
    let mut work = vec![0.0; nelder_mead_work_len(x.len())];
    let m = nelder_mead(|v: &[f64]| p.f(v), &mut x, &Options::default(), &mut work).unwrap();
    assert!(m.value <= start);
    assert_eq!(m.stop, Stop::Tolerance);
    assert!((x[0] - 1.0).abs() < 1e-6);
    assert!((x[1] - 1.0).abs() < 1e-6);
}

/// Route P: a NaN for `x0 > 3` counts as +infinity, and the sphere still converges.
#[test]
fn nan_past_three_counts_as_infinity() {
    let mut x = vec![2.9_f64, 0.5];
    let mut work = vec![0.0; nelder_mead_work_len(x.len())];
    let m = nelder_mead(
        |v: &[f64]| {
            if v[0] > 3.0 {
                f64::NAN
            } else {
                v[0] * v[0] + v[1] * v[1]
            }
        },
        &mut x,
        &Options::default(),
        &mut work,
    )
    .unwrap();
    assert_eq!(m.stop, Stop::Tolerance);
    assert!(x[0].abs() < 1e-5);
    assert!(x[1].abs() < 1e-5);
    assert!(m.value < 1e-8);
}

/// Route P: `max_evals = 12` stops with `IterationLimit` and leaves that vertex in `x`.
#[test]
fn evaluation_limit_keeps_the_best_vertex() {
    let p = Problem::Rosenbrock;
    let mut options = Options::<f64>::default();
    options.max_evals = 12;
    let mut x = vec![-1.2_f64, 1.0];
    let mut work = vec![0.0; nelder_mead_work_len(x.len())];
    match nelder_mead(|v: &[f64]| p.f(v), &mut x, &options, &mut work) {
        Err(Error::IterationLimit {
            x: point, value, ..
        }) => {
            assert!(point.is_nan());
            assert!(x.iter().all(|component| component.is_finite()));
            assert_eq!(p.f(&x).to_bits(), value.to_bits());
        }
        other => panic!("expected IterationLimit, got {other:?}"),
    }
}
