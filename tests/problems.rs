//! Tests of the test problems (seed): the Rust problems of `tests/common/problems.rs` give the
//! values of the oracle problems of `tools/oracle/formulas.py` (function rows `problem`).

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::{Error, Float};

/// One `problem` row: the function value (`f`), the residuals (`r`) or the Jacobian (`j`) at
/// the point `x0`.
fn problem_row<T: Float>(c: &Case) -> Outcome<T> {
    let p = c.problem().expect("a problem row names a problem");
    let x = c.x0::<T>();
    let values = match c.variant.as_str() {
        "f" if p.is_scalar() => vec![p.f1(x[0])],
        "f" => vec![p.f(&x)],
        "r" => {
            let mut r = vec![T::ZERO; p.m()];
            p.residual(&x, &mut r);
            r
        }
        _ => {
            let mut j = vec![T::ZERO; p.m() * x.len()];
            p.jacobian(&x, &mut j);
            j
        }
    };
    Outcome {
        values,
        evals: None,
    }
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("problem", |c| Ok::<_, Error<f64>>(problem_row(c)));
    assert_eq!((r.rows, r.error_rows), (102, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("problem", |c| Ok::<_, Error<f32>>(problem_row(c)));
    assert_eq!((r.rows, r.error_rows), (102, 0));
}
