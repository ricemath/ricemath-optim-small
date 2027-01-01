//! Number-form coverage and executable examples for the first group of modules.

mod common;

use ricemath_optim_small as api;
use std::path::Path;

#[test]
fn given_module_lists_when_read_then_every_missing_form_has_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("SKIP: docs/number-forms is absent from the unpacked crate");
        return;
    }
    for module in [
        "bfgs",
        "calibration",
        "covariance",
        "linalg",
        "lm",
        "nelder_mead",
        "nnls",
        "odr",
        "powell",
    ] {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .expect("module list");
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason: {line}");
            }
            if cells[4] != "-" || cells[2] == "rounded" {
                assert!(!cells[7].is_empty(), "{module}: missing example: {line}");
            }
        }
    }
}

#[test]
fn given_curve_value_example_when_called_then_succeeds() {
    assert!(
        api::calibration::curve_value(api::calibration::Curve::MichaelisMenten, &[2.0, 0.0], 1.0)
            .is_ok(),
        "curve_value"
    );
}

#[test]
fn given_curve_gradient_example_when_called_then_succeeds() {
    assert!(
        api::calibration::curve_gradient(
            api::calibration::Curve::MichaelisMenten,
            &[2.0, 0.0],
            1.0,
            &mut [0.0; 2]
        )
        .is_ok(),
        "curve_gradient"
    );
}

#[test]
fn given_curve_start_example_when_called_then_succeeds() {
    assert!(
        api::calibration::curve_start(
            api::calibration::Curve::MichaelisMenten,
            &[1.0, 2.0, 3.0],
            &[1.0, 1.5, 1.8],
            &mut [0.0; 2]
        )
        .is_ok(),
        "curve_start"
    );
}

#[test]
fn given_curve_fit_example_when_called_then_succeeds() {
    assert!(
        api::calibration::curve_fit(
            api::calibration::Curve::MichaelisMenten,
            &[1.0, 2.0, 3.0],
            &[1.0, 1.5, 1.8],
            &[1.0; 3],
            &mut [0.0; 2],
            &api::Options::default(),
            &mut [0.0; 128]
        )
        .is_ok(),
        "curve_fit"
    );
}

#[test]
fn given_curve_covariance_example_when_called_then_succeeds() {
    assert!(
        api::calibration::curve_covariance(
            api::calibration::Curve::MichaelisMenten,
            &[1.0, 2.0, 3.0],
            &[1.0; 3],
            &[2.0, 0.0],
            1.0,
            &mut [0.0; 4],
            &mut [0.0; 128]
        )
        .is_ok(),
        "curve_covariance"
    );
}

#[test]
fn given_curve_inverse_example_when_called_then_succeeds() {
    assert!(
        api::calibration::curve_inverse(api::calibration::Curve::MichaelisMenten, &[2.0, 0.0], 1.0)
            .is_ok(),
        "curve_inverse"
    );
}

#[test]
fn given_curve_half_response_example_when_called_then_succeeds() {
    assert!(
        api::calibration::curve_half_response(
            api::calibration::Curve::MichaelisMenten,
            &[2.0, 0.0]
        )
        .is_ok(),
        "curve_half_response"
    );
}

#[test]
fn given_covariance_example_when_called_then_succeeds() {
    assert!(
        api::covariance::covariance(&[1.0, 2.0], 2, 1, 1.0, &mut [0.0; 1], &mut [0.0; 2]).is_ok(),
        "covariance"
    );
}

#[test]
fn given_covariance_unscaled_example_when_called_then_succeeds() {
    assert!(
        api::covariance::covariance_unscaled(&[1.0, 2.0], 2, 1, &mut [0.0; 1], &mut [0.0; 2])
            .is_ok(),
        "covariance_unscaled"
    );
}

#[test]
fn given_standard_errors_example_when_called_then_succeeds() {
    assert!(
        api::covariance::standard_errors(&[4.0], 1, &mut [0.0; 1]).is_ok(),
        "standard_errors"
    );
}

#[test]
fn given_correlation_example_when_called_then_succeeds() {
    assert!(
        api::covariance::correlation(&[4.0], 1, &mut [0.0; 1]).is_ok(),
        "correlation"
    );
}

#[test]
fn given_cholesky_solve_example_when_called_then_succeeds() {
    assert!(
        api::linalg::cholesky_solve(&[2.0], 1, &mut [0.0; 1]).is_ok(),
        "cholesky_solve"
    );
}

#[test]
fn given_cholesky_logdet_example_when_called_then_succeeds() {
    assert!(
        api::linalg::cholesky_logdet(&[1.0_f64], 1).is_ok(),
        "cholesky_logdet"
    );
}

#[test]
fn given_cholesky_inverse_example_when_called_then_succeeds() {
    assert!(
        api::linalg::cholesky_inverse(&[2.0], 1, &mut [0.0; 1]).is_ok(),
        "cholesky_inverse"
    );
}

#[test]
fn given_nelder_mead_bounded_example_when_called_then_succeeds() {
    assert!(
        api::nelder_mead::nelder_mead_bounded(
            |_: &[f64]| 0.0,
            &mut [0.0; 1],
            &[0.0],
            &[1.0],
            &api::Options::default(),
            &mut [0.0; 128]
        )
        .is_ok(),
        "nelder_mead_bounded"
    );
}

#[test]
fn given_nnls_example_when_called_then_succeeds() {
    assert!(
        api::nnls::nnls(
            &[1.0, 2.0],
            2,
            1,
            &[1.0, 2.0],
            &mut [0.0; 1],
            &mut [0.0; 128]
        )
        .is_ok(),
        "nnls"
    );
}

#[test]
fn given_nnls_weighted_example_when_called_then_succeeds() {
    assert!(
        api::nnls::nnls_weighted(
            &[1.0, 2.0],
            2,
            1,
            &[1.0, 2.0],
            &[1.0; 2],
            &mut [0.0; 1],
            &mut [0.0; 128]
        )
        .is_ok(),
        "nnls_weighted"
    );
}

#[test]
fn given_bounded_least_squares_example_when_called_then_succeeds() {
    assert!(
        api::nnls::bounded_least_squares(
            &[1.0, 2.0],
            2,
            1,
            &[1.0, 2.0],
            &[0.0],
            &[2.0],
            &mut [0.0; 1],
            &mut [0.0; 128]
        )
        .is_ok(),
        "bounded_least_squares"
    );
}

#[test]
fn given_nnls_covariance_example_when_called_then_succeeds() {
    assert!(
        api::nnls::nnls_covariance(
            &[1.0, 2.0],
            2,
            1,
            &[1.0],
            1.0,
            &mut [0.0; 1],
            &mut [0.0; 128]
        )
        .is_ok(),
        "nnls_covariance"
    );
}

#[test]
fn given_nnls_with_sum_constraint_example_when_called_then_succeeds() {
    assert!(
        api::nnls::nnls_with_sum_constraint(
            &[1.0, 2.0],
            2,
            1,
            &[1.0, 2.0],
            1.0,
            &mut [0.0; 1],
            &mut [0.0; 128]
        )
        .is_ok(),
        "nnls_with_sum_constraint"
    );
}

#[test]
fn given_powell_bounded_example_when_called_then_succeeds() {
    assert!(
        api::powell::powell_bounded(
            |_: &[f64]| 0.0,
            &mut [0.0; 1],
            &[0.0],
            &[1.0],
            &api::Options::default(),
            &mut [0.0; 128]
        )
        .is_ok(),
        "powell_bounded"
    );
}

#[test]
fn given_existing_fixtures_when_replayed_then_plain_results_stay_valid() {
    common::replay::<f64, _>("golden", |case| {
        let problem = case.problem().expect("fixture problem");
        let result = api::golden(|x| problem.f1(x), case.a(), case.b(), &case.options())?;
        Ok(common::Outcome {
            values: vec![result.x, result.value],
            evals: Some(result.evaluations),
        })
    });
}
