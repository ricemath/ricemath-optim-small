//! Checks of the equations and documentation used to close the method register.

mod common;

use ricemath_optim_small::{Options, golden};

#[test]
fn given_named_methods_when_register_is_complete_then_derivations_are_present() {
    for (text, names, marker) in [
        (
            include_str!("../docs/methods/golden.md"),
            "golden",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/bracket.md"),
            "bracket_min",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/brent.md"),
            "brent_min",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/bfgs.md"),
            "bfgs bfgs_fd lbfgs",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/lm.md"),
            "levenberg_marquardt levenberg_marquardt_fd levenberg_marquardt_weighted levenberg_marquardt_robust",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/calibration.md"),
            "curve_fit",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/nnls.md"),
            "nnls nnls_weighted nnls_covariance nnls_with_sum_constraint bounded_least_squares",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/linalg.md"),
            "cholesky_rank1_update",
            "Derivation:",
        ),
        (
            include_str!("../docs/methods/nelder_mead.md"),
            "nelder_mead nelder_mead_bounded",
            "Definition:",
        ),
        (
            include_str!("../docs/methods/powell.md"),
            "powell powell_bounded",
            "Definition:",
        ),
    ] {
        for name in names.split_whitespace() {
            let heading = format!("## {name}\n");
            let section = text
                .split_once(&heading)
                .unwrap()
                .1
                .split("\n## ")
                .next()
                .unwrap();
            assert!(section.contains(marker), "{name}");
        }
    }
}

#[test]
fn given_oracle_rows_when_golden_is_replayed_then_all_routes_agree() {
    let report = common::replay::<f64, _>("golden", |case| {
        let p = case.problem().unwrap();
        let s = golden(|x: f64| p.f1(x), case.a(), case.b(), &case.options())?;
        Ok(common::Outcome {
            values: vec![s.x, s.value],
            evals: Some(s.evaluations),
        })
    });
    assert!(report.rows > 0);
}

#[test]
fn given_quadratic_when_scalar_searches_finish_then_derivative_vanishes() {
    use ricemath_optim_small::{bracket_min, brent_min};
    let f = |x: f64| (x - 0.75).powi(2);
    let bracket = bracket_min(f, 0.0, 0.25, &Options::default()).unwrap();
    assert!(bracket.fb <= bracket.fa && bracket.fb <= bracket.fc);
    for result in [
        golden(f, bracket.a, bracket.c, &Options::default()).unwrap(),
        brent_min(f, bracket.a, bracket.c, &Options::default()).unwrap(),
    ] {
        let h = f64::EPSILON.cbrt();
        let derivative = (f(result.x + h) - f(result.x - h)) / (2.0 * h);
        assert!(derivative.abs() < 1e-7);
    }
}

#[test]
fn given_one_bfgs_step_when_inverse_is_updated_then_secant_and_positivity_hold() {
    use ricemath_optim_small::{Error, bfgs, bfgs_work_len};
    let start = [1.0_f64, 2.0];
    let mut x = start;
    let mut work = vec![0.0; bfgs_work_len(2)];
    let mut options = Options::default();
    options.max_iter = 1;
    let result = bfgs(
        |v, g| {
            g[0] = 2.0 * v[0];
            g[1] = 6.0 * v[1];
            v[0] * v[0] + 3.0 * v[1] * v[1]
        },
        &mut x,
        &options,
        &mut work,
    );
    assert!(matches!(result, Err(Error::IterationLimit { .. })));
    let s = [x[0] - start[0], x[1] - start[1]];
    let y = [2.0 * s[0], 6.0 * s[1]];
    assert!(s[0] * y[0] + s[1] * y[1] > 0.0);
    for (row, si) in work[..4].chunks_exact(2).zip(s) {
        assert!((row[0] * y[0] + row[1] * y[1] - si).abs() < 1e-12);
    }
    assert!((work[1] - work[2]).abs() < 1e-12);
    assert!(work[0] > 0.0 && work[0] * work[3] - work[1] * work[2] > 0.0);
}

#[test]
fn given_linear_residual_when_lm_takes_one_step_then_damped_normal_equation_holds() {
    use ricemath_optim_small::{Error, levenberg_marquardt};
    let mut x = [0.0_f64];
    let mut options = Options::default();
    options.max_iter = 1;
    let result = levenberg_marquardt(
        |x, r| r[0] = 2.0 * x[0] - 4.0,
        |_, j| j[0] = 2.0,
        &mut x,
        1,
        &options,
        &mut [0.0; 8],
    );
    assert!(matches!(result, Err(Error::IterationLimit { .. })));
    // A=J'J=4, g=J'r=-8, mu0=1e-3 A. The accepted dx must solve (A+mu)dx=-g.
    assert!(((4.0 + 1e-3 * 4.0) * x[0] - 8.0).abs() < 1e-12);
}

#[test]
fn given_nonnegative_solution_when_compared_with_feasible_points_then_convex_identity_holds() {
    use ricemath_optim_small::nnls::{nnls, nnls_work_len};
    let a = [1.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
    let b = [2.0, -1.0, 0.0];
    let mut x = [0.0; 2];
    let mut work = vec![0.0; nnls_work_len(3, 2)];
    nnls(&a, 3, 2, &b, &mut x, &mut work).unwrap();
    assert!(x[0] > 0.0 && x[1].abs() < 1e-14);
    assert!(work[0].abs() < 1e-12 && work[1] <= 0.0);
    let cost = |v: [f64; 2]| {
        a.chunks_exact(2)
            .zip(b)
            .map(|(row, bi)| {
                let r = row[0] * v[0] + row[1] * v[1] - bi;
                r * r / 2.0
            })
            .sum::<f64>()
    };
    for z in [[0.0, 0.0], [1.0, 0.0], [0.5, 2.0], [3.0, 1.0]] {
        let d = [z[0] - x[0], z[1] - x[1]];
        let curvature = a
            .chunks_exact(2)
            .map(|row| (row[0] * d[0] + row[1] * d[1]).powi(2) / 2.0)
            .sum::<f64>();
        let predicted = -work[0] * d[0] - work[1] * d[1] + curvature;
        assert!((cost(z) - cost(x) - predicted).abs() < 1e-12);
        assert!(predicted >= -1e-12);
    }
}

#[test]
fn given_rank_one_update_when_factor_is_reconstructed_then_gram_identity_holds() {
    use ricemath_optim_small::linalg::cholesky_rank1_update;
    let original = [2.0_f64, 0.0, 1.0, 3.0];
    // Includes the zero-pivot-update branch as well as two nonzero rotations.
    for update in [[1.0, -2.0], [0.0, 2.0]] {
        let mut l = original;
        let mut v = update;
        cholesky_rank1_update(&mut l, 2, &mut v).unwrap();
        for i in 0..2 {
            for j in 0..2 {
                let actual = (0..2).map(|k| l[2 * i + k] * l[2 * j + k]).sum::<f64>();
                let expected = (0..2)
                    .map(|k| original[2 * i + k] * original[2 * j + k])
                    .sum::<f64>()
                    + update[i] * update[j];
                assert!((actual - expected).abs() < 1e-12);
            }
        }
    }
}
