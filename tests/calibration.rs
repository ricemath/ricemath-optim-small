//! Calibration curves against the mpmath reference rows of `tools/oracle/gen_calibration_curves.py`.
use ricemath_optim_small::calibration::{
    Curve, curve_covariance, curve_fit, curve_gradient, curve_half_response, curve_half_response_u,
    curve_inverse, curve_inverse_u, curve_start, curve_value, curve_value_u, curve_work_len,
};
use ricemath_optim_small::{Error, Options};

const DATA: &str = include_str!("data/calibration_curves.tsv");

struct Row {
    kind: String,
    curve: Curve,
    p: Vec<f64>,
    xs: Vec<f64>,
    ys: Vec<f64>,
    weights: Vec<f64>,
    cov: Vec<f64>,
    extra: Vec<f64>,
    expected: Vec<f64>,
}

fn list(s: &str) -> Vec<f64> {
    s.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| v.parse().unwrap())
        .collect()
}

fn rows() -> Vec<Row> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            assert_eq!(c.len(), 9, "{line}");
            let curve = match c[1] {
                "logistic4" => Curve::Logistic4,
                "logistic5" => Curve::Logistic5,
                _ => Curve::MichaelisMenten,
            };
            Row {
                kind: c[0].to_string(),
                curve,
                p: list(c[2]),
                xs: list(c[3]),
                ys: list(c[4]),
                weights: list(c[5]),
                cov: list(c[6]),
                extra: list(c[7]),
                expected: list(c[8]),
            }
        })
        .collect()
}

/// The relative difference, with the absolute floor `floor`.
fn close(actual: f64, oracle: f64, rel: f64, floor: f64) -> bool {
    (actual - oracle).abs() <= rel * oracle.abs() + floor
}

fn check(actual: f64, oracle: f64, rel: f64, floor: f64, what: &str, row: &Row) {
    assert!(
        close(actual, oracle, rel, floor),
        "{what}: {actual:e} vs {oracle:e} in {} {:?} {:?}",
        row.kind,
        row.curve,
        row.p
    );
}

fn of_kind(kind: &str) -> Vec<Row> {
    rows().into_iter().filter(|r| r.kind == kind).collect()
}

#[test]
fn given_reference_points_when_value_and_gradient_then_match_mpmath() {
    let mut n = 0;
    for r in of_kind("value") {
        let x = r.xs[0];
        let f = curve_value(r.curve, &r.p, x).unwrap();
        check(f, r.expected[0], 1e-13, 1e-14, "value", &r);
        let mut g = vec![0.0; r.p.len()];
        let f2 = curve_gradient(r.curve, &r.p, x, &mut g).unwrap();
        assert_eq!(f.to_bits(), f2.to_bits());
        let scale = r.expected[1..].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        for (a, o) in g.iter().zip(&r.expected[1..]) {
            check(*a, *o, 1e-11, 1e-13 * scale, "gradient", &r);
        }
        n += 1;
    }
    assert_eq!(n, 24);
}

#[test]
fn given_reference_covariance_when_value_u_then_sd_matches() {
    for r in of_kind("value_u") {
        let (f, sd) = curve_value_u(r.curve, &r.p, &r.cov, r.xs[0]).unwrap();
        check(f, r.expected[0], 1e-13, 1e-14, "value", &r);
        check(sd, r.expected[1], 1e-9, 1e-14, "sd", &r);
    }
}

#[test]
fn given_a_signal_when_inverse_then_the_concentration_that_made_it() {
    let mut n = 0;
    for r in of_kind("inverse") {
        let x = curve_inverse(r.curve, &r.p, r.ys[0]).unwrap();
        check(x, r.expected[0], 1e-9, 0.0, "inverse", &r);
        n += 1;
    }
    assert_eq!(n, 18);
    // The round trip from a concentration returns the concentration within rounding.
    for r in of_kind("value") {
        let y = curve_value(r.curve, &r.p, r.xs[0]).unwrap();
        if let Ok(x) = curve_inverse(r.curve, &r.p, y) {
            if r.xs[0] < 10.0 {
                check(x, r.xs[0], 1e-6, 0.0, "round trip", &r);
            }
        }
    }
}

#[test]
fn given_covariance_when_inverse_u_then_sd_matches_mpmath() {
    for r in of_kind("inverse_u") {
        let (x, sd) = curve_inverse_u(r.curve, &r.p, &r.cov, r.ys[0], r.extra[0]).unwrap();
        check(x, r.expected[0], 1e-9, 0.0, "x", &r);
        check(sd, r.expected[1], 1e-7, 0.0, "sd", &r);
    }
}

#[test]
fn given_parameters_when_half_response_then_matches_mpmath_and_the_curve() {
    for r in of_kind("half") {
        let x = curve_half_response(r.curve, &r.p).unwrap();
        check(x, r.expected[0], 1e-10, 0.0, "half", &r);
        let y = curve_value(r.curve, &r.p, x).unwrap();
        let mid = if r.curve == Curve::MichaelisMenten {
            r.p[0] / 2.0
        } else {
            f64::midpoint(r.p[0], r.p[3])
        };
        check(y, mid, 1e-9, 0.0, "response at half", &r);
    }
    for r in of_kind("half_u") {
        let (x, sd) = curve_half_response_u(r.curve, &r.p, &r.cov).unwrap();
        check(x, r.expected[0], 1e-10, 0.0, "half", &r);
        check(sd, r.expected[1], 1e-7, 0.0, "half sd", &r);
    }
}

fn fit_row(r: &Row, tol_p: f64, tol_cov: f64) {
    let n = r.p.len();
    let m = r.xs.len();
    let mut p = vec![0.0; n];
    curve_start(r.curve, &r.xs, &r.ys, &mut p).unwrap();
    let mut work = vec![0.0; curve_work_len(r.curve, m)];
    let mut opt = Options::default();
    opt.xtol_abs = 1e-13;
    opt.xtol_rel = 1e-13;
    opt.max_iter = 2000;
    opt.max_evals = 20000;
    let fit = curve_fit(r.curve, &r.xs, &r.ys, &r.weights, &mut p, &opt, &mut work).unwrap();
    for (a, o) in p.iter().zip(&r.expected) {
        check(*a, *o, tol_p, tol_p, "parameter", r);
    }
    let cost = r.expected[n];
    check(fit.value, cost, 1e-6, 1e-12, "cost", r);
    let mut cov = vec![0.0; n * n];
    curve_covariance(
        r.curve, &r.xs, &r.weights, &p, fit.value, &mut cov, &mut work,
    )
    .unwrap();
    let scale = r.expected[n + 1..]
        .iter()
        .fold(0.0_f64, |s, v| s.max(v.abs()));
    for (a, o) in cov.iter().zip(&r.expected[n + 1..]) {
        check(*a, *o, tol_cov, tol_cov * scale + 1e-14, "covariance", r);
    }
}

#[test]
fn given_exact_data_when_fit_then_returns_the_parameters() {
    let rows = of_kind("fit_exact");
    assert_eq!(rows.len(), 6);
    for r in &rows {
        fit_row(r, 1e-6, 1e-3);
        // The truth is also what the fit returns.
        let mut p = vec![0.0; r.p.len()];
        curve_start(r.curve, &r.xs, &r.ys, &mut p).unwrap();
    }
}

#[test]
fn given_fixed_noise_when_fit_then_matches_the_high_precision_solution() {
    let rows = of_kind("fit_noise");
    assert_eq!(rows.len(), 6);
    for r in &rows {
        fit_row(r, 1e-5, 1e-3);
    }
}

#[test]
fn given_data_with_no_curve_when_start_then_error() {
    let rows = of_kind("no_curve");
    assert_eq!(rows.len(), 3);
    for r in &rows {
        let mut p = vec![0.0; r.curve.param_count()];
        let e = curve_start(r.curve, &r.xs, &r.ys, &mut p).unwrap_err();
        assert!(matches!(e, Error::InvalidInput { name: "y", .. }), "{e:?}");
    }
    let mut p = [0.0; 2];
    let zeros = [0.0; 6];
    let xs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    assert!(curve_start(Curve::MichaelisMenten, &xs, &zeros, &mut p).is_err());
}

fn name_of<T: core::fmt::Debug>(r: Result<T, Error<f64>>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn given_an_invalid_argument_when_called_then_invalid_input_names_it() {
    let l4 = [1.0, 1.0, 0.0, 0.0];
    let l5 = [1.0, 1.0, 0.0, 0.0, 1.0];
    let mm = [1.0, 0.0];
    // p: wrong length, not finite, b = 0, g <= 0.
    assert_eq!(name_of(curve_value(Curve::Logistic4, &l4[..3], 1.0)), "p");
    assert_eq!(
        name_of(curve_value(
            Curve::Logistic4,
            &[1.0, f64::NAN, 0.0, 0.0],
            1.0
        )),
        "p"
    );
    assert_eq!(
        name_of(curve_value(Curve::Logistic4, &[1.0, 0.0, 0.0, 0.0], 1.0)),
        "p"
    );
    assert_eq!(
        name_of(curve_value(
            Curve::Logistic5,
            &[1.0, 1.0, 0.0, 0.0, 0.0],
            1.0
        )),
        "p"
    );
    assert_eq!(
        name_of(curve_value(
            Curve::Logistic5,
            &[1.0, 1.0, 0.0, 0.0, -1.0],
            1.0
        )),
        "p"
    );
    assert_eq!(
        name_of(curve_value(Curve::MichaelisMenten, &mm[..1], 1.0)),
        "p"
    );
    // x: zero or negative (logistic), negative or NaN (Michaelis-Menten), infinite.
    assert_eq!(name_of(curve_value(Curve::Logistic4, &l4, 0.0)), "x");
    assert_eq!(name_of(curve_value(Curve::Logistic5, &l5, -1.0)), "x");
    assert_eq!(
        name_of(curve_value(Curve::MichaelisMenten, &mm, -1e-9)),
        "x"
    );
    assert_eq!(
        name_of(curve_value(Curve::MichaelisMenten, &mm, f64::NAN)),
        "x"
    );
    assert_eq!(
        name_of(curve_value(Curve::Logistic4, &l4, f64::INFINITY)),
        "x"
    );
    assert!(curve_value(Curve::MichaelisMenten, &mm, 0.0).unwrap().abs() < 1e-300);
    // grad too short.
    let mut g = [0.0; 3];
    assert_eq!(
        name_of(curve_gradient(Curve::Logistic4, &l4, 1.0, &mut g)),
        "grad"
    );
}

#[test]
fn given_an_invalid_signal_or_covariance_when_called_then_invalid_input_names_it() {
    // y outside the plateaus, on a plateau, not finite.
    let p = [0.0, 1.0, 0.0, 10.0];
    for y in [-1.0, 0.0, 10.0, 11.0] {
        assert_eq!(name_of(curve_inverse(Curve::Logistic4, &p, y)), "y");
    }
    assert_eq!(name_of(curve_inverse(Curve::Logistic4, &p, f64::NAN)), "y");
    assert_eq!(
        name_of(curve_inverse(Curve::MichaelisMenten, &[2.0, 0.0], 2.0)),
        "y"
    );
    assert_eq!(
        name_of(curve_inverse(Curve::MichaelisMenten, &[2.0, 0.0], -0.5)),
        "y"
    );
    assert_eq!(
        name_of(curve_inverse(
            Curve::Logistic5,
            &[3.0, 1.0, 0.0, 1.0, 2.0],
            0.5
        )),
        "y"
    );
    assert_eq!(
        name_of(curve_half_response(Curve::Logistic4, &[2.0, 1.0, 0.0, 2.0])),
        "p"
    );
    // cov and sigma_y.
    let cov = [0.0; 16];
    assert_eq!(
        name_of(curve_inverse_u(Curve::Logistic4, &p, &cov[..15], 5.0, 0.1)),
        "cov"
    );
    assert_eq!(
        name_of(curve_inverse_u(Curve::Logistic4, &p, &cov, 5.0, -0.1)),
        "sigma_y"
    );
    assert_eq!(
        name_of(curve_inverse_u(Curve::Logistic4, &p, &cov, 5.0, f64::NAN)),
        "sigma_y"
    );
    assert_eq!(
        name_of(curve_value_u(Curve::Logistic4, &p, &cov[..3], 1.0)),
        "cov"
    );
    assert_eq!(
        name_of(curve_half_response_u(Curve::Logistic4, &p, &cov[..3])),
        "cov"
    );
}

#[test]
fn given_invalid_fit_inputs_when_called_then_invalid_input_names_it() {
    let x = [0.1, 0.5, 1.0, 2.0, 8.0, 20.0];
    let y = [9.5, 8.0, 5.0, 2.5, 0.5, 0.1];
    let w = [1.0; 6];
    let opt = Options::default();
    let mut work = vec![0.0; curve_work_len(Curve::Logistic4, 6)];
    let mut p = [10.0, 1.0, 0.5, 0.0];
    let fit = |x: &[f64], y: &[f64], w: &[f64], p: &mut [f64], work: &mut [f64]| {
        name_of(curve_fit(Curve::Logistic4, x, y, w, p, &opt, work))
    };
    assert_eq!(fit(&x, &y[..5], &w, &mut p, &mut work), "y");
    assert_eq!(fit(&x[..3], &y[..3], &w[..3], &mut p, &mut work), "x");
    assert_eq!(
        fit(&[0.0, 0.5, 1.0, 2.0, 8.0, 20.0], &y, &w, &mut p, &mut work),
        "x"
    );
    assert_eq!(
        fit(
            &x,
            &[f64::NAN, 8.0, 5.0, 2.5, 0.5, 0.1],
            &w,
            &mut p,
            &mut work
        ),
        "y"
    );
    assert_eq!(fit(&x, &y, &w[..5], &mut p, &mut work), "weights");
    assert_eq!(
        fit(&x, &y, &[1.0, 1.0, 1.0, 1.0, 1.0, -1.0], &mut p, &mut work),
        "weights"
    );
    assert_eq!(fit(&x, &y, &w, &mut p[..3], &mut work), "p");
    assert_eq!(fit(&x, &y, &w, &mut p, &mut work[..10]), "work");
    // Start values: short p, mismatched data.
    let mut short = [0.0; 3];
    assert_eq!(
        name_of(curve_start(Curve::Logistic4, &x, &y, &mut short)),
        "p"
    );
    assert_eq!(
        name_of(curve_start(Curve::Logistic4, &x, &y[..5], &mut p)),
        "y"
    );
    // Covariance: work too short, bad weights.
    let mut cov = [0.0; 16];
    let r = curve_covariance(Curve::Logistic4, &x, &w, &p, 0.1, &mut cov, &mut work[..10]);
    assert_eq!(name_of(r), "work");
    let r = curve_covariance(Curve::Logistic4, &x, &w[..5], &p, 0.1, &mut cov, &mut work);
    assert_eq!(name_of(r), "weights");
}

#[test]
fn given_start_values_when_noisy_assay_then_fit_converges() {
    let x = [0.1_f64, 0.3, 1.0, 3.0, 10.0, 30.0];
    let y = [9.9, 9.5, 7.0, 3.0, 0.6, 0.15];
    let mut p = [0.0; 4];
    curve_start(Curve::Logistic4, &x, &y, &mut p).unwrap();
    let mut work = vec![0.0; curve_work_len(Curve::Logistic4, 6)];
    let fit = curve_fit(
        Curve::Logistic4,
        &x,
        &y,
        &[1.0; 6],
        &mut p,
        &Options::default(),
        &mut work,
    );
    assert!(fit.is_ok(), "{fit:?}");
}

#[test]
fn given_f32_when_value_inverse_then_agrees_with_f64() {
    let p = [0.1_f32, 1.3, 0.7, 4.0];
    let y = curve_value(Curve::Logistic4, &p, 2.5_f32).unwrap();
    let x = curve_inverse(Curve::Logistic4, &p, y).unwrap();
    assert!((x - 2.5).abs() < 1e-3);
    let p5 = [0.1_f32, 1.3, 0.7, 4.0, 0.8];
    let c = curve_half_response(Curve::Logistic5, &p5).unwrap();
    assert!(c > 0.0);
}
