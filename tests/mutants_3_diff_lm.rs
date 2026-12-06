//! Boundary regressions for differentiation, linear algebra, and scalar searches.
mod common;

use ricemath_optim_small::covariance::standard_errors;
use ricemath_optim_small::diff::{derivative_richardson, gradient_richardson};
use ricemath_optim_small::lm::{Loss, levenberg_marquardt_robust, lm_robust_work_len};
use ricemath_optim_small::{Error, Options, Stop, cholesky_factor, golden};

#[test]
fn fixture_replay_cholesky() {
    common::replay::<f64, _>("cholesky_solve", |case| {
        let (n, mut a, mut b) = case.cholesky();
        cholesky_factor(&mut a, n)?;
        ricemath_optim_small::cholesky_solve(&a, n, &mut b)?;
        Ok(common::Outcome {
            values: b,
            evals: None,
        })
    });
}

#[test]
fn richardson_rejects_each_single_nonfinite_sample_and_restores_bits() {
    for bad_call in 1..=4 {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut calls = 0;
            let mut x = [-0.0_f64];
            let mut g = [42.0];
            let result = gradient_richardson(
                |_| {
                    calls += 1;
                    if calls == bad_call { bad } else { 1.0 }
                },
                &mut x,
                &mut g,
            );
            let expected = if bad_call <= 2 { 2 } else { 4 };
            assert!(
                matches!(result, Err(Error::NonFiniteValue { evaluations }) if evaluations == expected)
            );
            assert_eq!(calls, expected);
            assert_eq!(x[0].to_bits(), (-0.0_f64).to_bits());
            assert_eq!(g, [42.0]);
            calls = 0;
            let result = derivative_richardson(
                |_| {
                    calls += 1;
                    if calls == bad_call { bad } else { 1.0 }
                },
                0.0_f64,
            );
            assert!(
                matches!(result, Err(Error::NonFiniteValue { evaluations }) if evaluations == expected)
            );
            assert_eq!(calls, expected);
        }
    }
}

#[test]
fn scalar_richardson_quintic_at_zero_and_nonunit_scale() {
    // The derivative of x^5 is 5 x^4; the fourth-order stencil error is tiny
    // at the intended local steps, but large for a unit-sized perturbation.
    for x in [0.0_f64, 0.25, 4.0] {
        let (got, calls) = derivative_richardson(|v| v.powi(5), x).unwrap();
        let exact = 5.0 * x.powi(4);
        assert!((got - exact).abs() <= 1e-8 * (1.0 + exact));
        assert_eq!(calls, 4);
    }
}

#[test]
fn cholesky_preserves_complete_surplus_rows() {
    // The leading diagonal matrix factors exactly; all later rows are caller data.
    for n in [1_usize, 2, 3] {
        let mut a = vec![8.0_f64; n * (n + 4)];
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] = if i == j { 4.0 } else { 0.0 };
            }
        }
        cholesky_factor(&mut a, n).unwrap();
        assert!(a[n * n..].iter().all(|v| v.to_bits() == 8.0_f64.to_bits()));
        for i in 0..n {
            assert_eq!(a[i * n + i].to_bits(), 2.0_f64.to_bits());
        }
    }
}

#[test]
fn zero_variance_has_zero_standard_error_with_its_sign() {
    let mut se = [9.0_f64; 3];
    standard_errors(&[0.0, 7.0, 7.0, -0.0], 2, &mut se).unwrap();
    assert_eq!(
        se.map(f64::to_bits),
        [0.0_f64.to_bits(), (-0.0_f64).to_bits(), 9.0_f64.to_bits()]
    );
}

#[test]
fn golden_accepts_one_finite_initial_value_on_either_side() {
    let mut options = Options::default();
    options.xtol_abs = 1.0;
    options.xtol_rel = 0.0;
    for finite_left in [false, true] {
        let mut calls = 0;
        let result = golden(
            |x: f64| {
                calls += 1;
                if (x < 0.5) == finite_left {
                    7.0
                } else {
                    f64::NAN
                }
            },
            0.0,
            1.0,
            &options,
        )
        .unwrap();
        assert_eq!((calls, result.evaluations, result.iterations), (2, 2, 0));
        assert_eq!(result.value.to_bits(), 7.0_f64.to_bits());
        assert_eq!(result.stop, Stop::Tolerance);
        assert_eq!(result.x < 0.5, finite_left);
    }
}

#[test]
fn robust_workspace_exact_length_is_accepted() {
    let mut x = [2.0_f64];
    let mut work = vec![0.0; lm_robust_work_len(1, 1)];
    let fit = levenberg_marquardt_robust(
        |_, r| r[0] = 0.0,
        |_, j| j[0] = 1.0,
        Loss::Huber,
        1.0,
        &mut x,
        1,
        &Options::default(),
        &mut work,
    )
    .unwrap();
    assert_eq!(fit.value.to_bits(), 0.0_f64.to_bits());
    assert_eq!((fit.iterations, fit.evaluations, fit.jacobians), (1, 3, 1));
    assert_eq!(x, [2.0]);
}

#[test]
fn robust_pass_limit_is_checked_at_equality() {
    let mut x = [0.0_f64];
    let mut work = vec![0.0; lm_robust_work_len(1, 1)];
    let mut options = Options::default();
    options.max_iter = 1;
    options.gtol = 0.5;
    let result = levenberg_marquardt_robust(
        |v, r| r[0] = v[0] - 2.0,
        |_, j| j[0] = 1.0,
        Loss::Huber,
        1.0,
        &mut x,
        1,
        &options,
        &mut work,
    );
    assert!(matches!(
        result,
        Err(Error::IterationLimit {
            iterations: 1,
            evaluations: 4,
            ..
        })
    ));
    assert!(x[0] > 1.9 && x[0] < 2.0);
}

#[test]
fn failed_lm_factorization_updates_damping_before_retry() {
    // A nonfinite Jacobian is permitted by the callback type. The finite second
    // column supplies damping; the first column makes every factorization fail.
    // Scratch exposes the second diagonal of A + mu I on the final retry.
    let mut x = [0.0_f64; 2];
    let mut work = [0.0; 22];
    let mut options = Options::default();
    options.max_iter = 4;
    let result = ricemath_optim_small::levenberg_marquardt(
        |_, r| r.fill(1.0),
        |_, j| j.copy_from_slice(&[f64::NAN, 1.0, f64::NAN, 0.0]),
        &mut x,
        2,
        &options,
        &mut work,
    );
    assert!(matches!(
        result,
        Err(Error::IterationLimit {
            iterations: 4,
            evaluations: 1,
            ..
        })
    ));
    // Initial damping is 0.001; retries multiply it by 2, then 4, then 8.
    assert!((work[15] - 1.064).abs() < 1e-14);
    assert_eq!(x, [0.0, 0.0]);
}

#[test]
fn scalar_richardson_samples_scale_with_coordinate_units() {
    let mut unit = Vec::new();
    let mut scaled = Vec::new();
    let a = derivative_richardson(
        |v: f64| {
            unit.push(v);
            v
        },
        1.0,
    )
    .unwrap();
    let b = derivative_richardson(
        |v: f64| {
            scaled.push(v);
            v
        },
        4.0,
    )
    .unwrap();
    assert_eq!(a, (1.0, 4));
    assert_eq!(b, (1.0, 4));
    assert_eq!(unit.len(), 4);
    for (u, s) in unit.into_iter().zip(scaled) {
        assert_eq!((4.0 * u).to_bits(), s.to_bits());
    }
}
