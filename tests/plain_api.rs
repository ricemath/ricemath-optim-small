//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

// not here: error_kind: C API only, it turns an error code into a kind number
// not here: error_kind_name: C API only, it gives a text
// not here: version: C API only, it gives a text
// not here: options_default: C API only, the Rust form is Options::default (pinned in every call)
// not here: odr_fit_model: C API only, it picks a built-in model by number for odr_fit

use core::fmt::Debug;
use ricemath_optim_small::calibration::*;
use ricemath_optim_small::covariance::*;
use ricemath_optim_small::diff::*;
use ricemath_optim_small::linalg::*;
use ricemath_optim_small::lm::*;
use ricemath_optim_small::nelder_mead::nelder_mead_bounded;
use ricemath_optim_small::nnls::*;
use ricemath_optim_small::powell::powell_bounded;
use ricemath_optim_small::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// Runs a call that fills two buffers, and returns all three.
fn with2<T: Clone, R>(
    a: &[T],
    b: &[T],
    call: impl FnOnce(&mut [T], &mut [T]) -> R,
) -> (R, Vec<T>, Vec<T>) {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    (call(&mut a, &mut b), a, b)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

type OdrCall<'a> = dyn Fn(&mut [f64], &mut OdrOut<'_, f64>, &mut [f64]) -> Result<OdrOutcome<f64>, Error<f64>>
    + 'a;

/// An index as a float.
fn index(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

fn opt() -> Options<f64> {
    Options::default()
}

fn bowl(x: f64) -> f64 {
    (x - 1.3) * (x - 1.3) + 0.7 + 0.1 * x
}

fn rosen(x: &[f64]) -> f64 {
    let (a, b) = (1.0 - x[0], x[1] - x[0] * x[0]);
    a * a + 100.0 * b * b
}

fn rosen_g(x: &[f64], g: &mut [f64]) -> f64 {
    let (a, b) = (1.0 - x[0], x[1] - x[0] * x[0]);
    g[0] = -2.0 * a - 400.0 * x[0] * b;
    g[1] = 200.0 * b;
    a * a + 100.0 * b * b
}

const T: [f64; 4] = [0.31, 0.97, 1.73, 2.59];
const Y: [f64; 4] = [0.52, 1.34, 2.21, 3.78];

fn res(x: &[f64], r: &mut [f64]) {
    for i in 0..4 {
        r[i] = x[0] + x[1] * T[i] - Y[i];
    }
}

fn jac(_x: &[f64], j: &mut [f64]) {
    for i in 0..4 {
        j[2 * i] = 1.0;
        j[2 * i + 1] = T[i];
    }
}

fn jac_matrix() -> Vec<f64> {
    let mut j = vec![0.0; 8];
    jac(&[0.0; 2], &mut j);
    j
}

fn spd() -> Vec<f64> {
    vec![4.1, 1.2, 0.6, 1.2, 3.1, 0.7, 0.6, 0.7, 2.3]
}

fn chol() -> Vec<f64> {
    let mut a = spd();
    cholesky_factor(&mut a, 3).unwrap();
    a
}

fn diag(n: usize) -> Vec<f64> {
    let mut c = vec![0.0; n * n];
    for i in 0..n {
        c[i * n + i] = 0.01 * (index(i) + 1.3);
    }
    c
}

fn curve_p(curve: Curve) -> Vec<f64> {
    match curve {
        Curve::Logistic4 => vec![0.1, 1.3, 0.4, 2.1],
        Curve::Logistic5 => vec![0.1, 1.3, 0.4, 2.1, 0.8],
        _ => vec![3.7, 0.6],
    }
}

fn curve_y(curve: Curve) -> Vec<f64> {
    let p = curve_p(curve);
    CX.iter()
        .enumerate()
        .map(|(i, &x)| curve_value(curve, &p, x).unwrap() * (1.0 + 0.003 * (index(i) - 3.0)))
        .collect()
}

const CX: [f64; 7] = [0.3, 0.9, 1.7, 2.9, 4.1, 6.3, 8.7];

fn libm_cos(x: f64) -> f64 {
    libm::cos(x)
}

fn libm_sin(x: f64) -> f64 {
    libm::sin(x)
}

fn calls_one_dimension() -> Vec<(&'static str, String)> {
    pins! {
        golden(bowl, -2.1, 4.7, &opt());
        brent_min(bowl, -2.1, 4.7, &opt());
        bracket_min(bowl, 2.3, 3.1, &opt());
        derivative_richardson(|x: f64| x * x * x - 0.7 * x, 1.37);
        gradient_fd(rosen, &mut [-1.2, 1.1], &mut [0.0; 2]);
        with2(&[-1.2, 1.1], &[0.0; 2], |x, g| gradient_fd(rosen, x, g));
        with2(&[-1.2, 1.1], &[0.0; 2], |x, g| gradient_richardson(rosen, x, g));
        with2(&[-1.2, 1.1], &[0.0; 4], |x, h| hessian_fd(rosen, x, h));
        with2(&[0.4, 0.9], &[0.0; 8], |x, j| {
            let mut r0 = [0.0; 4];
            res(x, &mut r0);
            let mut work = [0.0; 64];
            (jacobian_fd(res, x, &r0, j, &mut work), r0)
        });
    }
    .to_vec()
}

fn calls_minimizers() -> Vec<(&'static str, String)> {
    pins! {
        with(&[-1.2, 1.1], |x| bfgs(rosen_g, x, &opt(), &mut [0.0; 64]));
        with(&[-1.2, 1.1], |x| bfgs_fd(rosen, x, &opt(), &mut [0.0; 64]));
        with(&[-1.2, 1.1], |x| lbfgs(rosen_g, x, 4, &opt(), &mut [0.0; 128]));
        with(&[-1.2, 1.1], |x| nelder_mead(rosen, x, &opt(), &mut [0.0; 64]));
        with(&[-1.2, 1.1], |x| nelder_mead_bounded(rosen, x, &[-2.0, -2.0], &[0.9, 2.0], &opt(), &mut [0.0; 64]));
        with(&[-1.2, 1.1], |x| powell(rosen, x, &opt(), &mut [0.0; 64]));
        with(&[-1.2, 1.1], |x| powell_bounded(rosen, x, &[-2.0, -2.0], &[0.9, 2.0], &opt(), &mut [0.0; 64]));
        (bfgs_work_len(2), bfgs_fd_work_len(2), lbfgs_work_len(2, 4));
        (nelder_mead_work_len(2), powell_work_len(2), lm_work_len(4, 2), lm_robust_work_len(4, 2));
        (nnls_work_len(4, 2), odr_work_len(4, 2, 1, 1), curve_work_len(Curve::Logistic4, 7));
    }
    .to_vec()
}

fn calls_least_squares() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.3, 0.2], |x| levenberg_marquardt(res, jac, x, 4, &opt(), &mut [0.0; 64]));
        with(&[0.3, 0.2], |x| levenberg_marquardt_fd(res, x, 4, &opt(), &mut [0.0; 64]));
        with(&[0.3, 0.2], |x| levenberg_marquardt_weighted(res, jac, &[1.0, 2.0, 0.5, 1.5], x, 4, &opt(), &mut [0.0; 64]));
        with(&[0.3, 0.2], |x| levenberg_marquardt_robust(res, jac, Loss::Huber, 0.8, x, 4, &opt(), &mut [0.0; 128]));
        with(&[0.3, 0.2], |x| levenberg_marquardt_robust(res, jac, Loss::Cauchy, 0.8, x, 4, &opt(), &mut [0.0; 128]));
        with(&[0.0; 4], |c| covariance(&jac_matrix(), 4, 2, 0.37, c, &mut [0.0; 64]));
        with(&[0.0; 4], |c| covariance_unscaled(&jac_matrix(), 4, 2, c, &mut [0.0; 64]));
        with(&[0.0; 2], |s| standard_errors(&[4.1, 0.3, 0.3, 2.9], 2, s));
        with(&[0.0; 4], |c| correlation(&[4.1, 0.3, 0.3, 2.9], 2, c));
    }
    .to_vec()
}

fn calls_linear_algebra() -> Vec<(&'static str, String)> {
    pins! {
        with(&spd(), |a| cholesky_factor(a, 3));
        with(&[1.1, -0.4, 2.3], |b| cholesky_solve(&chol(), 3, b));
        cholesky_logdet(&chol(), 3);
        with(&[0.0; 9], |o| cholesky_inverse(&chol(), 3, o));
        with2(&chol(), &[0.5, 0.2, 0.1], |l, v| cholesky_rank1_update(l, 3, v));
        with(&[0.0; 2], |x| nnls(&[1.0, 0.3, 1.0, 1.1, 1.0, 2.4, 1.0, 3.2], 4, 2, &Y, x, &mut [0.0; 64]));
        with(&[0.0; 2], |x| nnls_weighted(&[1.0, 0.3, 1.0, 1.1, 1.0, 2.4, 1.0, 3.2], 4, 2, &Y, &[1.0, 2.0, 0.5, 1.5], x, &mut [0.0; 64]));
        with(&[0.0; 2], |x| bounded_least_squares(&[1.0, 0.3, 1.0, 1.1, 1.0, 2.4, 1.0, 3.2], 4, 2, &Y, &[0.0, 0.1], &[0.4, 2.0], x, &mut [0.0; 64]));
        with(&[0.0; 4], |c| nnls_covariance(&[1.0, 0.3, 1.0, 1.1, 1.0, 2.4, 1.0, 3.2], 4, 2, &[0.4, 1.1], 0.37, c, &mut [0.0; 64]));
        with(&[0.0; 2], |x| nnls_with_sum_constraint(&[1.0, 0.3, 1.0, 1.1, 1.0, 2.4, 1.0, 3.2], 4, 2, &Y, 1.7, x, &mut [0.0; 64]));
    }
    .to_vec()
}

fn calls_curves() -> Vec<(&'static str, String)> {
    let (l4, l5, mm) = (Curve::Logistic4, Curve::Logistic5, Curve::MichaelisMenten);
    pins! {
        curve_value(l4, &curve_p(l4), 1.37);
        curve_value(l5, &curve_p(l5), 1.37);
        curve_value(mm, &curve_p(mm), 1.37);
        curve_value_u(l4, &curve_p(l4), &diag(4), 1.37);
        with(&[0.0; 4], |g| curve_gradient(l4, &curve_p(l4), 1.37, g));
        with(&[0.0; 5], |g| curve_gradient(l5, &curve_p(l5), 1.37, g));
        with(&[0.0; 2], |g| curve_gradient(mm, &curve_p(mm), 1.37, g));
        curve_inverse(l4, &curve_p(l4), 1.1);
        curve_inverse(mm, &curve_p(mm), 1.9);
        curve_inverse_u(l4, &curve_p(l4), &diag(4), 1.1, 0.05);
        curve_half_response(l4, &curve_p(l4));
        curve_half_response_u(l4, &curve_p(l4), &diag(4));
        with(&[0.0; 4], |p| curve_start(l4, &CX, &curve_y(l4), p));
        with(&[0.0; 2], |p| curve_start(mm, &CX, &curve_y(mm), p));
        with(&[0.2, 1.0, 0.0, 1.8], |p| curve_fit(l4, &CX, &curve_y(l4), &[1.0; 7], p, &opt(), &mut [0.0; 256]));
        with(&[3.0, 0.2], |p| curve_fit(mm, &CX, &curve_y(mm), &[1.0; 7], p, &opt(), &mut [0.0; 256]));
        with(&[0.0; 4], |c| curve_covariance(mm, &CX, &[1.0; 7], &curve_p(mm), 0.01, c, &mut [0.0; 256]));
    }
    .to_vec()
}

fn calls_options() -> Vec<(&'static str, String)> {
    pins! {
        Curve::Logistic4.param_count();
        Curve::Logistic5.param_count();
        Curve::MichaelisMenten.param_count();
        opt().x_tolerance(2.7);
        opt().f_tolerance(-13.9);
        opt().validate();
        opt();
    }
    .to_vec()
}

fn calls_odr() -> Vec<(&'static str, String)> {
    let x = [0.0, 0.9, 1.8, 2.6, 3.3, 4.4, 5.2, 6.1, 6.5, 7.4];
    let y = [5.9, 5.4, 4.4, 4.6, 3.5, 3.7, 2.8, 2.8, 2.4, 1.5];
    let (sx, sy) = (
        [0.03, 0.04, 0.5, 0.8, 1.0, 1.0, 1.2, 1.5, 1.7, 2.0],
        [1.0; 10],
    );
    let data = OdrData {
        n: 10,
        m: 1,
        q: 1,
        x: &x,
        y: &y,
        sigma_x: &sx,
        sigma_y: &sy,
    };
    let line = |x: &[f64], b: &[f64], o: &mut [f64]| o[0] = b[0] + b[1] * x[0];
    let line_d = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g[0] = 1.0;
        g[1] = x[0];
        xd[0] = b[1];
    };
    let run = |call: &OdrCall<'_>| {
        let (mut beta, mut delta, mut cov) = ([5.0, -0.5], [0.0; 10], [0.0; 4]);
        let mut out = OdrOut {
            delta: &mut delta,
            cov: &mut cov,
        };
        let r = call(&mut beta, &mut out, &mut [0.0; 512]);
        (r, beta, delta, cov)
    };
    let mut covs = [0.0; 40];
    for i in 0..10 {
        covs[i * 4] = sx[i] * sx[i];
        covs[i * 4 + 3] = sy[i] * sy[i];
    }
    let data_cov = OdrDataCov {
        n: 10,
        m: 1,
        q: 1,
        x: &x,
        y: &y,
        cov: &covs,
    };
    let run_cov = |call: &OdrCall<'_>| {
        let (mut beta, mut delta, mut cov) = ([5.0, -0.5], [0.0; 10], [0.0; 4]);
        let mut out = OdrOut {
            delta: &mut delta,
            cov: &mut cov,
        };
        let r = call(&mut beta, &mut out, &mut [0.0; 512]);
        (r, beta, delta, cov)
    };
    let free = OdrLimits {
        fixed: Some(&[false, false]),
        lower: None,
        upper: None,
    };
    pins! {
        run(&|b, o, w| odr_fit(line, line_d, &data, b, o, &opt(), w));
        run_cov(&|b, o, w| odr_fit_cov(line, line_d, &data_cov, b, o, &opt(), w));
        run(&|b, o, w| odr_fit_fd(line, &data, b, o, &opt(), w));
        run(&|b, o, w| odr_fixed(line, line_d, &data, &free, b, o, &opt(), w));
    }
    .to_vec()
}

fn calls_odr_ring() -> Vec<(&'static str, String)> {
    let angles = [0.2, 0.9, 1.7, 2.4, 3.3, 4.1, 5.0, 5.8];
    let ring: Vec<f64> = angles
        .iter()
        .enumerate()
        .flat_map(|(i, a)| {
            let r = 2.0 + 0.01 * (index(i) - 3.5);
            [1.0 + r * libm_cos(*a), -0.5 + r * libm_sin(*a)]
        })
        .collect();
    let sig = [0.05; 16];
    let data_ring = OdrData {
        n: 8,
        m: 2,
        q: 1,
        x: &ring,
        y: &[],
        sigma_x: &sig,
        sigma_y: &[],
    };
    let run_ring = |call: &OdrCall<'_>| {
        let (mut beta, mut delta, mut cov) = ([0.8, -0.3, 1.7], [0.0; 16], [0.0; 9]);
        let mut out = OdrOut {
            delta: &mut delta,
            cov: &mut cov,
        };
        let r = call(&mut beta, &mut out, &mut [0.0; 1024]);
        (r, beta, delta, cov)
    };
    let circle = |x: &[f64], b: &[f64], o: &mut [f64]| {
        o[0] = (x[0] - b[0]).powi(2) + (x[1] - b[1]).powi(2) - b[2] * b[2];
    };
    let circle_d = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g.copy_from_slice(&[-2.0 * (x[0] - b[0]), -2.0 * (x[1] - b[1]), -2.0 * b[2]]);
        xd.copy_from_slice(&[2.0 * (x[0] - b[0]), 2.0 * (x[1] - b[1])]);
    };
    pins! {
        run_ring(&|b, o, w| odr_fit_implicit(circle, circle_d, &data_ring, b, o, &opt(), w));
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        calls_one_dimension(),
        calls_minimizers(),
        calls_least_squares(),
        calls_linear_algebra(),
        calls_curves(),
        calls_odr(),
        calls_odr_ring(),
        calls_options(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
