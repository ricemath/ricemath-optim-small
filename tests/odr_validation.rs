//! Validation of the fits with errors in x and in y, and the examples of the guide
//! `docs/pages/move-from-scipy-odr.md`. The reference values come from `tools/oracle/gen_odr.py`:
//! each case has two independent minima in mpmath (the full sum over beta and all corrections, and
//! the reduced sum with the corrections of each point found inside), `beta`/`s` and `beta_red`/`s_red`.

use ricemath_optim_small::lm::levenberg_marquardt_weighted;
use ricemath_optim_small::{
    OdrData, OdrOut, Options, lm_work_len, odr_fit, odr_fit_implicit, odr_work_len,
};
use std::collections::HashMap;

const DATA: &str = include_str!("data/odr.tsv");

type Fields = HashMap<String, Vec<f64>>;

/// The fields of one case of `tests/data/odr.tsv`.
fn case(name: &str) -> Fields {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c[0] == name)
        .map(|c| {
            (
                c[1].to_string(),
                c[2].split(',').map(|v| v.parse().unwrap()).collect(),
            )
        })
        .collect()
}

fn tight() -> Options<f64> {
    let mut o = Options::default();
    o.xtol_abs = 1e-14;
    o.xtol_rel = 1e-14;
    o.ftol_abs = 0.0;
    o.ftol_rel = 1e-15;
    o
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

/// The cases with two independent oracle minima.
const CASES: [&str; 10] = [
    "york",
    "york_fixed",
    "york_bound",
    "expo",
    "rational",
    "sine",
    "two_response",
    "circle",
    "ellipse",
    "york_scaled",
];

#[test]
fn given_the_oracle_when_both_ways_are_compared_then_they_agree_to_1e_15() {
    for name in &CASES[..9] {
        let f = case(name);
        assert!(f.contains_key("beta_red") && f.contains_key("s_red"), "{name}");
        for (a, b) in f["beta"].iter().zip(&f["beta_red"]) {
            assert!((a - b).abs() <= 1e-15 * a.abs().max(1.0), "{name}: {a} {b}");
        }
        assert!(rel(f["s"][0], f["s_red"][0]) < 1e-15, "{name}");
    }
}

fn rational(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = (b[0] + b[1] * x[0]) / (1.0 + b[2] * x[0]);
}

fn rational_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let d = 1.0 + b[2] * x[0];
    let nu = b[0] + b[1] * x[0];
    g.copy_from_slice(&[1.0 / d, x[0] / d, -nu * x[0] / (d * d)]);
    xd[0] = (b[1] * d - nu * b[2]) / (d * d);
}

fn sine(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = b[0] * (b[1] * x[0]).sin();
}

fn sine_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let (s, c) = ((b[1] * x[0]).sin(), (b[1] * x[0]).cos());
    g.copy_from_slice(&[s, b[0] * x[0] * c]);
    xd[0] = b[0] * b[1] * c;
}

type Model = fn(&[f64], &[f64], &mut [f64]);
type Deriv = fn(&[f64], &[f64], &mut [f64], &mut [f64]);

/// Fit a case with one x and one y; return beta and S.
fn fit(name: &str, model: Model, deriv: Deriv) -> (Vec<f64>, f64, Fields) {
    let f = case(name);
    let n = f["x"].len();
    let p = f["start"].len();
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
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; p * p]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, p, 1, 1)];
    let r = odr_fit(model, deriv, &data, &mut beta, &mut out, &tight(), &mut work).unwrap();
    for (d, e) in delta.iter().zip(&f["delta"]) {
        assert!((d - e).abs() < 1e-6, "{name}: {d} {e}");
    }
    (beta, r.s, f)
}

fn check(name: &str, model: Model, deriv: Deriv) {
    let (beta, s, f) = fit(name, model, deriv);
    for k in 0..beta.len() {
        assert!(rel(beta[k], f["beta"][k]) < 1e-7, "{name}: {beta:?}");
        assert!(rel(beta[k], f["beta_red"][k]) < 1e-7, "{name}: {beta:?}");
    }
    assert!(rel(s, f["s"][0]) < 1e-7, "{name}: {s}");
    assert!(rel(s, f["s_red"][0]) < 1e-7, "{name}: {s}");
}

#[test]
fn given_a_rational_function_when_odr_fit_then_matches_both_oracle_minima() {
    check("rational", rational, rational_d);
}

#[test]
fn given_a_sine_when_odr_fit_then_matches_both_oracle_minima() {
    check("sine", sine, sine_d);
}

// ---- the examples of the guide docs/pages/move-from-scipy-odr.md ----

/// Guide example 1, explicit fit: a line with errors in x and in y (the York data).
#[test]
fn given_the_guide_explicit_example_when_run_then_the_york_values_come_out() {
    let x = [0.0, 0.9, 1.8, 2.6, 3.3, 4.4, 5.2, 6.1, 6.5, 7.4];
    let y = [5.9, 5.4, 4.4, 4.6, 3.5, 3.7, 2.8, 2.8, 2.4, 1.5];
    let wx = [1000.0, 1000.0, 500.0, 800.0, 200.0, 80.0, 60.0, 20.0, 1.8, 1.0];
    let wy = [1.0, 1.8, 4.0, 8.0, 20.0, 20.0, 70.0, 70.0, 100.0, 500.0];
    // weight = 1 / standard deviation^2, so the standard deviation is 1 / sqrt(weight)
    let sx: Vec<f64> = wx.iter().map(|w| 1.0 / f64::sqrt(*w)).collect();
    let sy: Vec<f64> = wy.iter().map(|w| 1.0 / f64::sqrt(*w)).collect();
    let data = OdrData {
        n: 10,
        m: 1,
        q: 1,
        x: &x,
        y: &y,
        sigma_x: &sx,
        sigma_y: &sy,
    };
    let model = |x: &[f64], b: &[f64], o: &mut [f64]| o[0] = b[0] + b[1] * x[0];
    let deriv = |x: &[f64], _b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g.copy_from_slice(&[1.0, x[0]]);
        xd[0] = _b[1];
    };
    let mut beta = [5.0, -0.5];
    let (mut delta, mut cov) = ([0.0; 10], [0.0; 4]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(10, 2, 1, 1)];
    let r = odr_fit(model, deriv, &data, &mut beta, &mut out, &tight(), &mut work).unwrap();
    let f = case("york");
    assert!(rel(beta[0], f["beta"][0]) < 1e-9 && rel(beta[1], f["beta"][1]) < 1e-9);
    // the covariance from the given errors, and the scaled one (what a program that scales gives)
    let scaled = cov[0] * r.scale;
    assert!(cov[0] > 0.0 && rel(scaled, cov[0] * r.s / 8.0) < 1e-14);
}

/// Guide example 2, implicit fit: a circle through points with errors in x and in y.
#[test]
fn given_the_guide_implicit_example_when_run_then_the_circle_values_come_out() {
    let f = case("circle");
    let n = 8;
    // the implicit model is F(x, beta) = 0; there is no y, so q = 1 and `y` is empty
    let data = OdrData {
        n,
        m: 2,
        q: 1,
        x: &f["x"],
        y: &[],
        sigma_x: &f["sx"],
        sigma_y: &[],
    };
    let model = |x: &[f64], b: &[f64], o: &mut [f64]| {
        o[0] = (x[0] - b[0]).powi(2) + (x[1] - b[1]).powi(2) - b[2] * b[2];
    };
    let deriv = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g.copy_from_slice(&[-2.0 * (x[0] - b[0]), -2.0 * (x[1] - b[1]), -2.0 * b[2]]);
        xd.copy_from_slice(&[2.0 * (x[0] - b[0]), 2.0 * (x[1] - b[1])]);
    };
    let mut beta = [0.2, -0.1, 1.1];
    let (mut delta, mut cov) = ([0.0; 16], [0.0; 9]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, 3, 2, 1)];
    let r = odr_fit_implicit(model, deriv, &data, &mut beta, &mut out, &tight(), &mut work)
        .unwrap();
    for k in 0..3 {
        assert!((beta[k] - f["beta"][k]).abs() < 1e-6, "{beta:?}");
        assert!((beta[k] - f["beta_red"][k]).abs() < 1e-6, "{beta:?}");
    }
    assert!(rel(r.s, f["s"][0]) < 1e-6);
}

/// Guide example 3, ordinary fit: no error in x (`sigma_x` 0) gives weighted least squares.
#[test]
fn given_the_guide_ordinary_example_when_run_then_it_equals_weighted_least_squares() {
    let f = case("york");
    let n = 10;
    let zero = vec![0.0; n];
    let data = OdrData {
        n,
        m: 1,
        q: 1,
        x: &f["x"],
        y: &f["y"],
        sigma_x: &zero,
        sigma_y: &f["sy"],
    };
    let model = |x: &[f64], b: &[f64], o: &mut [f64]| o[0] = b[0] + b[1] * x[0];
    let deriv = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g.copy_from_slice(&[1.0, x[0]]);
        xd[0] = b[1];
    };
    let mut beta = [4.0, -0.2];
    let (mut delta, mut cov) = ([0.0; 10], [0.0; 4]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, 2, 1, 1)];
    let r = odr_fit(model, deriv, &data, &mut beta, &mut out, &tight(), &mut work).unwrap();
    let w: Vec<f64> = f["sy"].iter().map(|s| 1.0 / (s * s)).collect();
    let (xs, ys) = (f["x"].clone(), f["y"].clone());
    let mut p = [4.0, -0.2];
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
    assert!(rel(beta[0], p[0]) < 1e-8 && rel(beta[1], p[1]) < 1e-8);
    assert!(rel(r.s, 2.0 * m.value) < 1e-8);
}
