//! Regression tests for mutation survivors at exact boundaries and evaluation budgets.
mod common;

use ricemath_optim_small::diff::hessian_fd;
use ricemath_optim_small::nelder_mead::nelder_mead_bounded;
use ricemath_optim_small::{Error, Options, bracket_min, powell};

#[test]
fn bracket_equal_values_preserve_direction_and_count() {
    let b = bracket_min(|_: f64| 7.0, 0.0, 1.0, &Options::default()).unwrap();
    assert_eq!((b.a, b.b, b.evaluations), (0.0, 1.0, 3));
    common::replay::<f64, _>("bracket_min", |c| {
        let p = c.problem().unwrap();
        let b = bracket_min(|x| p.f1(x), c.a(), c.b(), &c.options())?;
        Ok(common::Outcome {
            values: vec![b.a, b.b, b.c, b.fa, b.fb, b.fc],
            evals: Some(b.evaluations),
        })
    });
}

#[test]
fn hessian_samples_both_sides_in_prescribed_order() {
    let mut samples = Vec::new();
    let mut x = [2.0_f64, -3.0];
    let count = hessian_fd(
        |v| {
            samples.push(v.to_vec());
            v[0] * v[1]
        },
        &mut x,
        &mut [0.0; 4],
    )
    .unwrap();
    assert_eq!((count, samples.len()), (9, 9));
    assert_eq!(x, [2.0, -3.0]);
    assert!(samples[1][0] > x[0] && samples[2][0] < x[0]);
    assert!(samples[3][0] > x[0] && samples[3][1] > x[1]);
    assert!(samples[4][0] > x[0] && samples[4][1] < x[1]);
    assert!(samples[5][0] < x[0] && samples[5][1] > x[1]);
    assert!(samples[6][0] < x[0] && samples[6][1] < x[1]);
}

#[test]
fn simplex_initial_vertex_may_land_exactly_on_upper_bound() {
    let mut seen = Vec::new();
    let mut x = [0.0_f64];
    let mut o = Options::default();
    o.max_evals = 2;
    let _ = nelder_mead_bounded(
        |v| {
            seen.push(v[0]);
            1.0
        },
        &mut x,
        &[-1.0],
        &[0.05],
        &o,
        &mut [0.0; 7],
    );
    assert_eq!(seen, [0.0, 0.05]);
    let fixed = nelder_mead_bounded(|_| 1.0, &mut x, &[0.0], &[0.0], &o, &mut [0.0; 7]);
    assert!(fixed.is_ok());
}

#[test]
fn powell_line_budget_is_independent_of_outer_iteration_limit() {
    let mut o = Options::default();
    o.max_iter = 1;
    o.max_evals = 2;
    let mut x = [0.0_f64];
    let mut calls = 0;
    let e = powell(
        |v| {
            calls += 1;
            (v[0] - 3.0).powi(2)
        },
        &mut x,
        &o,
        &mut [0.0; 4],
    )
    .unwrap_err();
    assert!(x[0] > 2.999 && x[0] < 3.001);
    assert!(
        matches!(e, Error::IterationLimit { iterations: 1, evaluations, .. } if evaluations == calls)
    );
    assert!(calls > 2);
}

#[test]
fn powell_relative_value_tolerance_adds_both_magnitudes() {
    let mut o = Options::default();
    o.max_iter = 1;
    o.ftol_abs = 0.0;
    o.ftol_rel = 1.0;
    let mut x = [0.0_f64];
    let result = powell(|v| (v[0] - 0.5).powi(2) + 0.5, &mut x, &o, &mut [0.0; 4]).unwrap();
    assert_eq!(result.iterations, 1);
    assert!((result.value - 0.5).abs() < 1e-12);
}

#[test]
fn simplex_shrink_evaluation_total_matches_callback_count() {
    let mut calls = 0;
    let mut x = [2.0_f64, 3.0];
    let result = ricemath_optim_small::nelder_mead(
        |_| {
            calls += 1;
            1.0
        },
        &mut x,
        &Options::default(),
        &mut [0.0; 15],
    )
    .unwrap();
    assert!(result.iterations > 1);
    assert_eq!(result.evaluations, calls);
    assert_eq!(x, [2.0, 3.0]);
}

#[test]
fn powell_equal_decreases_replace_first_direction() {
    // Quantized coordinates make the equal decreases exact, rather than near ties.
    let mut x = [0.0_f64; 2];
    let mut work = [0.0; 10];
    let mut o = Options::default();
    o.max_iter = 1;
    let _ = powell(
        |v| {
            let a = (v[0] * 4.0).round() / 4.0;
            let b = (v[1] * 4.0).round() / 4.0;
            (a - 1.0).powi(2)
                + (b - 1.0).powi(2)
                + 4.0 * a * b
                + 0.125 * (a * b * (a - 1.0)).powi(2)
        },
        &mut x,
        &o,
        &mut work,
    );
    assert_eq!(&work[..2], &[0.0, 1.0]);
}

#[test]
fn powell_zero_extrapolation_test_does_not_replace_direction() {
    let mut x = [0.0_f64; 2];
    let mut work = [0.0; 10];
    let mut o = Options::default();
    o.max_iter = 1;
    let _ = powell(
        |v| (1.0 - v[0]).max(0.0).powi(2) + (1.0 - v[1]).max(0.0).powi(2),
        &mut x,
        &o,
        &mut work,
    );
    assert!(x.iter().all(|v| *v >= 1.0));
    assert_eq!(&work[..4], &[1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn powell_extrapolation_uses_squared_value_decrease() {
    let mut x = [0.0_f64; 2];
    let mut work = [0.0; 10];
    let mut o = Options::default();
    o.max_iter = 1;
    let _ = powell(
        |v| {
            let a = v[0] - 1.0;
            let b = v[1] - 1.0;
            16.0 * (a * a + b * b - a * b)
        },
        &mut x,
        &o,
        &mut work,
    );
    assert!(work[2] > 0.49 && work[2] < 0.51);
    assert!(work[3] > 0.74 && work[3] < 0.76);
}
