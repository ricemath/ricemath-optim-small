//! Tests of the fits with errors in x and in y: reference minima (mpmath, `tools/oracle/gen_odr.py`)
//! and properties (agreement with weighted least squares, covariance, invalid input).

use ricemath_optim_small::lm::levenberg_marquardt_weighted;
use ricemath_optim_small::{
    Error, OdrData, OdrDataCov, OdrLimits, OdrOut, Options, lm_work_len, odr_fit, odr_fit_cov,
    odr_fit_fd, odr_fit_implicit, odr_fixed, odr_work_len,
};
use std::collections::HashMap;

/// Tight tolerances: the default x tolerance of the type is about 1.5e-8.
fn tight() -> Options<f64> {
    let mut o = Options::default();
    o.xtol_abs = 1e-14;
    o.xtol_rel = 1e-14;
    o.ftol_abs = 0.0;
    o.ftol_rel = 1e-15;
    o
}

const DATA: &str = include_str!("data/odr.tsv");

type Fields = HashMap<String, Vec<f64>>;

/// The fields of a case; fields of the first case `york` fill the gaps of the later ones.
fn case(name: &str) -> Fields {
    let mut out = Fields::new();
    for base in ["york", name] {
        for l in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let c: Vec<&str> = l.split('\t').collect();
            if c[0] == base {
                out.insert(
                    c[1].to_string(),
                    c[2].split(',').map(|v| v.parse().unwrap()).collect(),
                );
            }
        }
    }
    out
}

fn line(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = b[0] + b[1] * x[0];
}

fn line_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    g[0] = 1.0;
    g[1] = x[0];
    xd[0] = b[1];
}

fn close(a: f64, b: f64, rel: f64) {
    assert!(
        (a - b).abs() <= rel * b.abs().max(1e-300),
        "{a} vs {b} (rel {rel})"
    );
}

struct Run {
    beta: Vec<f64>,
    s: f64,
    dof: usize,
    cov: Vec<f64>,
}

fn run_line(f: &Fields, start: &[f64], limits: Option<OdrLimits<'_, f64>>, fd: bool) -> Run {
    let n = f["x"].len();
    let data = OdrData {
        n,
        m: 1,
        q: 1,
        x: &f["x"],
        y: &f["y"],
        sigma_x: &f["sx"],
        sigma_y: &f["sy"],
    };
    let mut beta = start.to_vec();
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; 4]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, 2, 1, 1)];
    let o = tight();
    let r = if fd {
        odr_fit_fd(line, &data, &mut beta, &mut out, &o, &mut work)
    } else if let Some(l) = limits {
        odr_fixed(line, line_d, &data, &l, &mut beta, &mut out, &o, &mut work)
    } else {
        odr_fit(line, line_d, &data, &mut beta, &mut out, &o, &mut work)
    }
    .unwrap();
    Run {
        beta,
        s: r.s,
        dof: r.dof,
        cov: cov.clone(),
    }
}

#[test]
fn given_york_data_when_odr_fit_then_matches_the_independent_minimum_to_8_digits() {
    let f = case("york");
    let r = run_line(&f, &f["start"], None, false);
    close(r.beta[0], f["beta"][0], 1e-9);
    close(r.beta[1], f["beta"][1], 1e-9);
    close(r.s, f["s"][0], 1e-9);
    assert_eq!(r.dof, 10 - 2);
}

#[test]
fn given_york_data_when_finite_differences_then_agrees_with_the_independent_minimum() {
    let f = case("york");
    let r = run_line(&f, &f["start"], None, true);
    close(r.beta[0], f["beta"][0], 1e-6);
    close(r.beta[1], f["beta"][1], 1e-6);
    close(r.s, f["s"][0], 1e-6);
}

#[test]
fn given_york_data_when_full_covariance_blocks_then_same_result_as_sigmas() {
    let f = case("york");
    let n = 10;
    let mut cov = vec![0.0; n * 4];
    for i in 0..n {
        cov[i * 4] = f["sx"][i] * f["sx"][i];
        cov[i * 4 + 3] = f["sy"][i] * f["sy"][i];
    }
    let data = OdrDataCov {
        n,
        m: 1,
        q: 1,
        x: &f["x"],
        y: &f["y"],
        cov: &cov,
    };
    let mut beta = f["start"].clone();
    let (mut delta, mut c) = (vec![0.0; n], vec![0.0; 4]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut c,
    };
    let mut work = vec![0.0; odr_work_len(n, 2, 1, 1)];
    let r = odr_fit_cov(
        line,
        line_d,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut work,
    )
    .unwrap();
    close(beta[1], f["beta"][1], 1e-9);
    close(r.s, f["s"][0], 1e-9);
}

#[test]
fn given_errors_of_0_in_x_when_odr_fit_then_agrees_with_weighted_least_squares() {
    let f = case("york");
    let n = 10;
    let sx0 = vec![0.0; n];
    let data = OdrData {
        n,
        m: 1,
        q: 1,
        x: &f["x"],
        y: &f["y"],
        sigma_x: &sx0,
        sigma_y: &f["sy"],
    };
    let mut beta = vec![4.0, -0.2];
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; 4]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, 2, 1, 1)];
    let r = odr_fit(
        line,
        line_d,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut work,
    )
    .unwrap();
    assert!(delta.iter().all(|d| *d == 0.0));
    let w: Vec<f64> = f["sy"].iter().map(|s| 1.0 / (s * s)).collect();
    let xs = f["x"].clone();
    let ys = f["y"].clone();
    let mut p = vec![4.0, -0.2];
    let mut lw = vec![0.0; lm_work_len(n, 2)];
    let res = |p: &[f64], r: &mut [f64]| {
        for (k, rk) in r.iter_mut().enumerate() {
            *rk = p[0] + p[1] * xs[k] - ys[k];
        }
    };
    let jac = |_: &[f64], j: &mut [f64]| {
        for (k, row) in j.chunks_exact_mut(2).enumerate() {
            row[0] = 1.0;
            row[1] = xs[k];
        }
    };
    let m = levenberg_marquardt_weighted(res, jac, &w, &mut p, n, &tight(), &mut lw).unwrap();
    close(beta[0], p[0], 1e-8);
    close(beta[1], p[1], 1e-8);
    close(r.s, 2.0 * m.value, 1e-8);
    // the covariance is the inverse of sum w [1 x; x x^2]
    let (s0, s1, s2) = (0..n).fold((0.0, 0.0, 0.0), |a, k| {
        (
            a.0 + w[k],
            a.1 + w[k] * f["x"][k],
            a.2 + w[k] * f["x"][k] * f["x"][k],
        )
    });
    let det = s0 * s2 - s1 * s1;
    close(cov[0], s2 / det, 1e-8);
    close(cov[1], -s1 / det, 1e-8);
    close(cov[3], s0 / det, 1e-8);
    close(r.scale, r.s / 8.0, 1e-15);
}

#[test]
fn given_a_fixed_parameter_when_odr_fixed_then_it_stays_and_the_rest_matches() {
    let f = case("york_fixed");
    let fixed = [true, false];
    let l = OdrLimits {
        fixed: Some(&fixed),
        lower: None,
        upper: None,
    };
    let r = run_line(&f, &f["start"], Some(l), false);
    assert_eq!(r.beta[0], 5.5);
    close(r.beta[1], f["beta"][1], 1e-8);
    close(r.s, f["s"][0], 1e-8);
    assert_eq!(r.dof, 9);
    assert!(r.cov[0] == 0.0 && r.cov[1] == 0.0 && r.cov[2] == 0.0 && r.cov[3] > 0.0);
}

#[test]
fn given_an_active_bound_when_odr_fixed_then_the_parameter_is_on_the_bound() {
    let f = case("york_bound");
    let upper = f["upper"].clone();
    let l = OdrLimits {
        fixed: None,
        lower: None,
        upper: Some(&upper),
    };
    let r = run_line(&f, &f["start"], Some(l), false);
    assert_eq!(r.beta[1], -0.5);
    close(r.beta[0], f["beta"][0], 1e-7);
    close(r.s, f["s"][0], 1e-7);
}

#[test]
fn given_x_scaled_by_1e6_when_odr_fit_then_matches_the_scaled_minimum() {
    let f = case("york_scaled");
    let r = run_line(&f, &f["start"], None, false);
    close(r.beta[0], f["beta"][0], 1e-7);
    close(r.beta[1], f["beta"][1], 1e-7);
    close(r.s, f["s"][0], 1e-7);
}

#[test]
fn given_an_exponential_when_odr_fit_then_matches_the_independent_minimum() {
    let f = case("expo");
    let n = 8;
    let data = OdrData {
        n,
        m: 1,
        q: 1,
        x: &f["x"],
        y: &f["y"],
        sigma_x: &f["sx"],
        sigma_y: &f["sy"],
    };
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; 4]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, 2, 1, 1)];
    let model = |x: &[f64], b: &[f64], o: &mut [f64]| o[0] = b[0] * (b[1] * x[0]).exp();
    let deriv = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        let e = (b[1] * x[0]).exp();
        g[0] = e;
        g[1] = b[0] * x[0] * e;
        xd[0] = b[0] * b[1] * e;
    };
    let r = odr_fit(
        model,
        deriv,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut work,
    )
    .unwrap();
    close(beta[0], f["beta"][0], 1e-7);
    close(beta[1], f["beta"][1], 1e-7);
    close(r.s, f["s"][0], 1e-7);
    for (d, e) in delta.iter().zip(&f["delta"]) {
        assert!((d - e).abs() < 1e-7, "{d} {e}");
    }
}

#[test]
fn given_two_responses_with_correlated_errors_when_odr_fit_cov_then_matches_the_minimum() {
    let f = case("two_response");
    let n = 6;
    let data = OdrDataCov {
        n,
        m: 1,
        q: 2,
        x: &f["x"],
        y: &f["y"],
        cov: &f["cov"],
    };
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; 9]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, 3, 1, 2)];
    let model = |x: &[f64], b: &[f64], o: &mut [f64]| {
        o[0] = b[0] + b[1] * x[0];
        o[1] = b[0] + b[2] * x[0] * x[0];
    };
    let deriv = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g.copy_from_slice(&[1.0, x[0], 0.0, 1.0, 0.0, x[0] * x[0]]);
        xd[0] = b[1];
        xd[1] = 2.0 * b[2] * x[0];
    };
    let r = odr_fit_cov(
        model,
        deriv,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut work,
    )
    .unwrap();
    for k in 0..3 {
        close(beta[k], f["beta"][k], 1e-7);
    }
    close(r.s, f["s"][0], 1e-7);
    assert_eq!(r.dof, 12 - 3);
}

type ModelFn = fn(&[f64], &[f64], &mut [f64]);
type DerivFn = fn(&[f64], &[f64], &mut [f64], &mut [f64]);

fn conic(name: &str, p: usize, model: ModelFn, deriv: DerivFn) {
    let f = case(name);
    let n = f["x"].len() / 2;
    let data = OdrData {
        n,
        m: 2,
        q: 1,
        x: &f["x"],
        y: &[],
        sigma_x: &f["sx"],
        sigma_y: &[],
    };
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; 2 * n], vec![0.0; p * p]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, p, 2, 1)];
    let r = odr_fit_implicit(
        model,
        deriv,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut work,
    )
    .unwrap();
    for k in 0..p {
        assert!(
            (beta[k] - f["beta"][k]).abs() < 1e-6 * f["beta"][k].abs().max(1.0),
            "{beta:?}"
        );
    }
    close(r.s, f["s"][0], 1e-6);
    assert_eq!(r.dof, n - p);
}

fn circle_f(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = (x[0] - b[0]).powi(2) + (x[1] - b[1]).powi(2) - b[2] * b[2];
}

fn circle_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    g.copy_from_slice(&[-2.0 * (x[0] - b[0]), -2.0 * (x[1] - b[1]), -2.0 * b[2]]);
    xd.copy_from_slice(&[2.0 * (x[0] - b[0]), 2.0 * (x[1] - b[1])]);
}

fn ellipse_f(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = ((x[0] - b[0]) / b[2]).powi(2) + ((x[1] - b[1]) / b[3]).powi(2) - 1.0;
}

fn ellipse_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let (u, v) = ((x[0] - b[0]) / b[2], (x[1] - b[1]) / b[3]);
    g.copy_from_slice(&[
        -2.0 * u / b[2],
        -2.0 * v / b[3],
        -2.0 * u * u / b[2],
        -2.0 * v * v / b[3],
    ]);
    xd.copy_from_slice(&[2.0 * u / b[2], 2.0 * v / b[3]]);
}

#[test]
fn given_points_near_a_circle_when_odr_fit_implicit_then_matches_the_minimum() {
    conic("circle", 3, circle_f, circle_d);
}

#[test]
fn given_points_near_an_ellipse_when_odr_fit_implicit_then_matches_the_minimum() {
    conic("ellipse", 4, ellipse_f, ellipse_d);
}

fn err_of(r: Result<ricemath_optim_small::OdrOutcome<f64>, Error<f64>>) -> Error<f64> {
    r.unwrap_err()
}

fn name_of(e: Error<f64>) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } => name,
        Error::NonFiniteValue { .. } => "nonfinite",
        Error::NotPositiveDefinite { .. } => "notpd",
        _ => "other",
    }
}

fn try_line(
    n: usize,
    m: usize,
    q: usize,
    x: &[f64],
    sx: &[f64],
    sy: &[f64],
    beta: &mut [f64],
    work: usize,
) -> Error<f64> {
    let y = vec![1.0; n * q];
    let data = OdrData {
        n,
        m,
        q,
        x,
        y: &y,
        sigma_x: sx,
        sigma_y: sy,
    };
    let (mut delta, mut cov) = (vec![0.0; n * m + 8], vec![0.0; 33 * 33]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut w = vec![0.0; work];
    err_of(odr_fit(
        line,
        line_d,
        &data,
        beta,
        &mut out,
        &tight(),
        &mut w,
    ))
}

#[test]
fn given_invalid_inputs_when_odr_fit_then_each_limited_argument_gives_an_error() {
    let x = [0.0, 1.0, 2.0];
    let ok = [0.1; 3];
    let big = 1000;
    let b = || vec![0.0, 1.0];
    assert_eq!(
        name_of(try_line(3, 1, 1, &x, &ok, &ok, &mut vec![0.0; 33], big)),
        "beta"
    );
    assert_eq!(
        name_of(try_line(3, 1, 1, &x, &ok, &ok, &mut [], big)),
        "beta"
    );
    assert_eq!(name_of(try_line(3, 9, 1, &x, &ok, &ok, &mut b(), big)), "m");
    assert_eq!(name_of(try_line(3, 1, 9, &x, &ok, &ok, &mut b(), big)), "q");
    assert_eq!(
        name_of(try_line(
            1,
            1,
            1,
            &x[..1],
            &ok[..1],
            &ok[..1],
            &mut b(),
            big
        )),
        "n"
    );
    assert_eq!(
        name_of(try_line(0, 1, 1, &[], &[], &[], &mut b(), big)),
        "n"
    );
    assert_eq!(
        name_of(try_line(3, 1, 1, &x, &ok, &ok, &mut b(), 3)),
        "work"
    );
    assert_eq!(
        name_of(try_line(
            3,
            1,
            1,
            &[0.0, f64::NAN, 2.0],
            &ok,
            &ok,
            &mut b(),
            big
        )),
        "x"
    );
    assert_eq!(
        name_of(try_line(3, 1, 1, &x, &[0.1, -0.1, 0.1], &ok, &mut b(), big)),
        "sigma_x"
    );
    assert_eq!(
        name_of(try_line(
            3,
            1,
            1,
            &x,
            &ok,
            &[0.1, f64::INFINITY, 0.1],
            &mut b(),
            big
        )),
        "sigma_y"
    );
    assert_eq!(
        name_of(try_line(3, 1, 1, &x, &ok, &ok, &mut [0.0, f64::NAN], big)),
        "beta"
    );
}

#[test]
fn given_a_singular_omega_when_odr_fit_then_the_error_names_the_point() {
    let x = [0.0, 1.0, 2.0];
    let sx = [0.0, 0.0, 0.0];
    let sy = [0.1, 0.0, 0.1];
    match try_line(3, 1, 1, &x, &sx, &sy, &mut [0.0, 1.0], 1000) {
        Error::NotPositiveDefinite { column } => assert_eq!(column, 1),
        e => panic!("{e:?}"),
    }
}

#[test]
fn given_a_model_that_gives_nan_when_odr_fit_then_non_finite_value() {
    let x = [0.0, 1.0, 2.0];
    let s = [0.1; 3];
    let data = OdrData {
        n: 3,
        m: 1,
        q: 1,
        x: &x,
        y: &x,
        sigma_x: &s,
        sigma_y: &s,
    };
    let (mut delta, mut cov, mut beta) = ([0.0; 3], [0.0; 4], [0.0, 1.0]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let e = odr_fit(
        |_: &[f64], _: &[f64], o: &mut [f64]| o[0] = f64::NAN,
        line_d,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut [0.0; 100],
    );
    assert_eq!(name_of(err_of(e)), "nonfinite");
}

#[test]
fn given_bad_limits_when_odr_fixed_then_invalid_input() {
    let f = case("york");
    let n = 10;
    let data = OdrData {
        n,
        m: 1,
        q: 1,
        x: &f["x"],
        y: &f["y"],
        sigma_x: &f["sx"],
        sigma_y: &f["sy"],
    };
    let run = |l: OdrLimits<'_, f64>| {
        let (mut delta, mut cov, mut beta) = (vec![0.0; n], vec![0.0; 4], vec![5.0, -0.5]);
        let mut out = OdrOut {
            delta: &mut delta,
            cov: &mut cov,
        };
        let mut w = vec![0.0; odr_work_len(n, 2, 1, 1)];
        name_of(err_of(odr_fixed(
            line,
            line_d,
            &data,
            &l,
            &mut beta,
            &mut out,
            &tight(),
            &mut w,
        )))
    };
    assert_eq!(
        run(OdrLimits {
            fixed: Some(&[true]),
            lower: None,
            upper: None
        }),
        "fixed"
    );
    assert_eq!(
        run(OdrLimits {
            fixed: None,
            lower: Some(&[0.0]),
            upper: None
        }),
        "lower"
    );
    assert_eq!(
        run(OdrLimits {
            fixed: None,
            lower: None,
            upper: Some(&[0.0, f64::NAN])
        }),
        "upper"
    );
    assert_eq!(
        run(OdrLimits {
            fixed: None,
            lower: Some(&[1.0, 1.0]),
            upper: Some(&[0.0, 2.0])
        }),
        "lower"
    );
}

#[test]
fn given_a_bad_covariance_list_when_odr_fit_cov_then_invalid_input() {
    let x = [0.0, 1.0, 2.0];
    let cov = [0.1, 0.0, 0.0, -0.1, 0.1, 0.0, 0.0, 0.1, 0.1, 0.0, 0.0, 0.1];
    let data = OdrDataCov {
        n: 3,
        m: 1,
        q: 1,
        x: &x,
        y: &x,
        cov: &cov,
    };
    let (mut delta, mut c, mut beta) = ([0.0; 3], [0.0; 4], [0.0, 1.0]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut c,
    };
    let e = odr_fit_cov(
        line,
        line_d,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut [0.0; 100],
    );
    assert_eq!(name_of(err_of(e)), "cov");
}

#[test]
fn given_n_p_m_q_when_odr_work_len_then_the_formula_holds() {
    assert_eq!(odr_work_len(10, 2, 1, 1), 41);
    assert_eq!(odr_work_len(usize::MAX, 2, 1, 1), usize::MAX);
}

#[test]
fn given_f32_data_when_odr_fit_then_a_line_is_found() {
    let x = [0.0_f32, 1.0, 2.0, 3.0];
    let y = [1.0_f32, 3.1, 4.9, 7.0];
    let s = [0.1_f32; 4];
    let data = OdrData {
        n: 4,
        m: 1,
        q: 1,
        x: &x,
        y: &y,
        sigma_x: &s,
        sigma_y: &s,
    };
    let (mut delta, mut cov, mut beta) = ([0.0_f32; 4], [0.0_f32; 4], [0.0_f32, 1.0]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let r = odr_fit(
        |x: &[f32], b: &[f32], o: &mut [f32]| o[0] = b[0] + b[1] * x[0],
        |x: &[f32], b: &[f32], g: &mut [f32], xd: &mut [f32]| {
            g[0] = 1.0;
            g[1] = x[0];
            xd[0] = b[1];
        },
        &data,
        &mut beta,
        &mut out,
        &Options::default(),
        &mut [0.0; 100],
    )
    .unwrap();
    assert!((beta[1] - 2.0).abs() < 0.1 && r.dof == 2);
}
