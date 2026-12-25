//! Validation of the fits with errors in x and in y, and the examples of the guide
//! `docs/pages/move-from-scipy-odr.md`. The reference values come from `tools/oracle/gen_odr.py`:
//! each case has two independent minima in mpmath (the full sum over beta and all corrections, and
//! the reduced sum with the corrections of each point found inside), `beta`/`s` and `beta_red`/`s_red`.

use core::fmt::Write as _;
use ricemath_optim_small::lm::levenberg_marquardt_weighted;
use ricemath_optim_small::{
    OdrData, OdrOut, Options, lm_work_len, odr_fit, odr_fit_implicit, odr_work_len,
};
use std::collections::HashMap;

const DATA: &str = include_str!("data/odr.tsv");

type Fields = HashMap<String, Vec<f64>>;

/// The fields of one case of `tests/data/odr.tsv`; the fields of `york` fill the gaps of its variants.
fn case(name: &str) -> Fields {
    let mut out = Fields::new();
    for base in ["york", name] {
        for c in DATA
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .filter(|c| c[0] == base && (name.starts_with("york") || base == name))
        {
            out.insert(
                c[1].to_string(),
                c[2].split(',').map(|v| v.parse().unwrap()).collect(),
            );
        }
    }
    out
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
        assert!(
            f.contains_key("beta_red") && f.contains_key("s_red"),
            "{name}"
        );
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
    let wx = [
        1000.0, 1000.0, 500.0, 800.0, 200.0, 80.0, 60.0, 20.0, 1.8, 1.0,
    ];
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
    let deriv = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g.copy_from_slice(&[1.0, x[0]]);
        xd[0] = b[1];
    };
    let mut beta = [5.0, -0.5];
    let (mut delta, mut cov) = ([0.0; 10], [0.0; 4]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(10, 2, 1, 1)];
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

// ---- the validation table: docs/pages/validation-odr.md ----

use ricemath_optim_small::{OdrDataCov, OdrLimits, odr_fit_cov, odr_fixed};

fn line(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = b[0] + b[1] * x[0];
}

fn line_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    g.copy_from_slice(&[1.0, x[0]]);
    xd[0] = b[1];
}

fn expo(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = b[0] * (b[1] * x[0]).exp();
}

fn expo_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let e = (b[1] * x[0]).exp();
    g.copy_from_slice(&[e, b[0] * x[0] * e]);
    xd[0] = b[0] * b[1] * e;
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

fn two_f(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = b[0] + b[1] * x[0];
    o[1] = b[0] + b[2] * x[0] * x[0];
}

fn two_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    g.copy_from_slice(&[1.0, x[0], 0.0, 1.0, 0.0, x[0] * x[0]]);
    xd[0] = b[1];
    xd[1] = 2.0 * b[2] * x[0];
}

/// One row of the table: the fit of a case against both oracle minima.
struct Row {
    name: &'static str,
    kind: &'static str,
    n: usize,
    beta: Vec<f64>,
    sd: Vec<f64>,
    s: f64,
    diff: f64,
}

fn finish(
    name: &'static str,
    kind: &'static str,
    n: usize,
    f: &Fields,
    beta: Vec<f64>,
    cov: &[f64],
    s: f64,
) -> Row {
    let p = beta.len();
    let mut diff = 0.0_f64;
    for key in ["beta", "beta_red"] {
        if let Some(o) = f.get(key) {
            for k in 0..p {
                let scale = o[k].abs().max(1e-300);
                diff = diff.max((beta[k] - o[k]).abs() / scale);
            }
        }
    }
    for key in ["s", "s_red"] {
        if let Some(o) = f.get(key) {
            diff = diff.max(rel(s, o[0]));
        }
    }
    let sd = (0..p).map(|k| cov[k * p + k].sqrt()).collect();
    Row {
        name,
        kind,
        n,
        beta,
        sd,
        s,
        diff,
    }
}

fn explicit_row(
    name: &'static str,
    kind: &'static str,
    model: Model,
    deriv: Deriv,
    limits: &OdrLimits<'_, f64>,
) -> Row {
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
    let r = odr_fixed(
        model,
        deriv,
        &data,
        limits,
        &mut beta,
        &mut out,
        &tight(),
        &mut work,
    )
    .unwrap();
    finish(name, kind, n, &f, beta, &cov, r.s)
}

fn implicit_row(name: &'static str, p: usize, model: Model, deriv: Deriv) -> Row {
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
    finish(name, "implicit", n, &f, beta, &cov, r.s)
}

fn two_row() -> Row {
    let f = case("two_response");
    let data = OdrDataCov {
        n: 6,
        m: 1,
        q: 2,
        x: &f["x"],
        y: &f["y"],
        cov: &f["cov"],
    };
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; 6], vec![0.0; 9]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(6, 3, 1, 2)];
    let r = odr_fit_cov(
        two_f,
        two_d,
        &data,
        &mut beta,
        &mut out,
        &tight(),
        &mut work,
    )
    .unwrap();
    finish(
        "two_response",
        "explicit, two responses",
        6,
        &f,
        beta,
        &cov,
        r.s,
    )
}

fn none() -> OdrLimits<'static, f64> {
    OdrLimits {
        fixed: None,
        lower: None,
        upper: None,
    }
}

/// The rows of the table, in the order of the generator.
fn table_rows() -> Vec<Row> {
    let fixed = [true, false];
    let f_fixed = OdrLimits {
        fixed: Some(&fixed),
        lower: None,
        upper: None,
    };
    let upper = [1e30, -0.5];
    let f_bound = OdrLimits {
        fixed: None,
        lower: None,
        upper: Some(&upper),
    };
    vec![
        explicit_row("york", "explicit, line", line, line_d, &none()),
        explicit_row(
            "york_fixed",
            "explicit, parameter 1 fixed",
            line,
            line_d,
            &f_fixed,
        ),
        explicit_row(
            "york_bound",
            "explicit, active bound",
            line,
            line_d,
            &f_bound,
        ),
        explicit_row("expo", "explicit, exponential", expo, expo_d, &none()),
        explicit_row(
            "rational",
            "explicit, rational",
            rational,
            rational_d,
            &none(),
        ),
        explicit_row("sine", "explicit, sine", sine, sine_d, &none()),
        two_row(),
        implicit_row("circle", 3, circle_f, circle_d),
        implicit_row("ellipse", 4, ellipse_f, ellipse_d),
    ]
}

/// The first of the classes 1e-14 .. 1e-6 that lies above `d`, as text.
fn bound_text(d: f64) -> String {
    let class = [1e-14, 1e-12, 1e-10, 1e-8, 1e-6]
        .into_iter()
        .find(|c| d < *c)
        .expect("a difference below 1e-6");
    format!("{class:e}")
}

fn page() -> String {
    let mut t = String::from(
        "# Validation of the fits with errors in x and in y\n\n\
The table is made by the test `tests/odr_validation.rs` from `tests/data/odr.tsv`. Each reference has two independent \
ways to the minimum, both in mpmath at 80 digits (`tools/oracle/gen_odr.py`): the full sum over the \
parameters and all corrections of x (or all curve parameters), and the reduced sum, where each point is \
minimized first. The two ways agree to 1e-15 before the test starts. The last column is the largest relative \
difference of the parameters and of S between this crate and both references (the first of 1e-14, 1e-12, 1e-10, 1e-8 and 1e-6 above it). \
The standard deviations are the square roots of the diagonal of `out.cov` (from the given errors, not scaled).\n\n\
| Problem | Kind | Points | Parameters | Standard deviations | S | Largest difference below |\n\
|---|---|---|---|---|---|---|\n",
    );
    for r in table_rows() {
        let join = |v: &[f64]| {
            v.iter()
                .map(|x| format!("{x:.8e}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        writeln!(
            t,
            "| {} | {} | {} | {} | {} | {:.9e} | {} |",
            r.name,
            r.kind,
            r.n,
            join(&r.beta),
            join(&r.sd),
            r.s,
            bound_text(r.diff)
        )
        .unwrap();
    }
    t + "\nThe NIST StRD sets Misra1a, Hahn1, MGH09, Thurber and Eckerle4 (x error 0) are in the page `validation-odr-nist.md`.\n"
}

#[test]
fn given_the_oracle_cases_when_fitted_then_the_table_page_matches_and_each_difference_is_small() {
    let rows = table_rows();
    assert!(rows.len() >= 8);
    for r in &rows {
        assert!(r.diff < 1e-6, "{}: {}", r.name, r.diff);
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/pages/validation-odr.md");
    if std::env::var("OPTIM_WRITE_REPORT").is_ok_and(|v| v == "1") {
        std::fs::write(path, page()).unwrap();
        return;
    }
    assert_eq!(
        page(),
        std::fs::read_to_string(path).unwrap(),
        "run with OPTIM_WRITE_REPORT=1"
    );
}
