//! The replay helper accepts exact data and rejects wrong results. The accept tests feed the
//! helper the fixture values themselves (no function of the crate), so they prove that the
//! bounds of every function of the plan hold for exact data; each `should_panic` test gives
//! the helper a broken result and expects the panic with the list of failed rows.

mod common;

use common::{Case, Outcome};
use ricemath_optim_small::{Error, Float, golden};

/// The functions of the plan.
const ALL: [&str; 12] = [
    "problem",
    "golden",
    "brent_min",
    "bracket_min",
    "nelder_mead",
    "powell",
    "cholesky_solve",
    "gradient_fd",
    "jacobian_fd",
    "levenberg_marquardt",
    "levenberg_marquardt_fd",
    "covariance",
];

/// The oracle itself: the row's value at its index (the other components 0), or the error
/// that the row names.
fn oracle<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    match c.error.as_str() {
        "-" => {
            let mut values = vec![T::ZERO; c.index + 1];
            values[c.index] = T::from_f64(c.o);
            Ok(Outcome {
                values,
                evals: None,
            })
        }
        "NonFiniteValue" => Err(Error::NonFiniteValue { evaluations: 1 }),
        "IterationLimit" => Err(Error::IterationLimit {
            x: T::NAN,
            value: T::NAN,
            iterations: 0,
            evaluations: 0,
        }),
        "NotPositiveDefinite" => Err(Error::NotPositiveDefinite { column: 0 }),
        other => Err(Error::InvalidInput {
            name: Box::leak(
                other
                    .trim_start_matches("InvalidInput:")
                    .to_string()
                    .into_boxed_str(),
            ),
            reason: "the oracle",
        }),
    }
}

#[test]
fn exact_data_passes_every_function_f64() {
    for function in ALL {
        common::replay::<f64, _>(function, oracle);
    }
}

#[test]
fn exact_data_passes_every_function_f32() {
    for function in ALL {
        common::replay::<f32, _>(function, oracle);
    }
}

/// A golden-section search with a changed result.
fn golden_changed<T: Float>(
    c: &Case,
    factor: f64,
    extra_evals: u32,
) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a golden row names a problem");
    let s = golden(|x: T| p.f1(x), c.a(), c.b(), &c.options())?;
    Ok(Outcome {
        values: vec![s.x * T::from_f64(factor), s.value],
        evals: Some(s.evaluations + extra_evals),
    })
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_a_minimizer_off_by_a_small_factor() {
    common::replay::<f64, _>("golden", |c| golden_changed::<f64>(c, 1.0 + 1e-5, 0));
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_too_many_evaluations() {
    common::replay::<f64, _>("golden", |c| golden_changed::<f64>(c, 1.0, 10_000));
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_a_wrong_error_name() {
    common::replay::<f64, _>("golden", |c| {
        golden_changed::<f64>(c, 1.0, 0).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_nelder_mead_values_off_by_ten_percent() {
    common::replay::<f32, _>("nelder_mead", |c| {
        oracle::<f32>(c).map(|o| Outcome {
            values: o.values.iter().map(|v| *v * 1.1 + 0.01).collect(),
            evals: None,
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn rejects_an_f32_problem_value_off_in_the_last_bits() {
    common::replay::<f32, _>("problem", |c| {
        oracle::<f32>(c).map(|o| Outcome {
            values: o.values.iter().map(|v| *v * (1.0 + 1e-4) + 1e-4).collect(),
            evals: None,
        })
    });
}
