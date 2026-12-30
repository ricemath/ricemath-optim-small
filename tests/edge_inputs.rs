//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

// not here: error_kind: C API only, it turns an error code into a kind number
// not here: error_kind_name: C API only, it gives a text
// not here: version: C API only, it gives a text
// not here: options_default: C API only, the Rust form is Options::default (pinned in every call)
// not here: odr_fit_model: C API only, it picks a built-in model by number for odr_fit

use core::cell::RefCell;
use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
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
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

// The first fault of each function: a test names all of them at its end.
thread_local! {
    static FAULTS: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
}

fn fault(name: &str, message: String) {
    FAULTS.with(|f| {
        f.borrow_mut().entry(name.to_string()).or_insert(message);
    });
}

/// Fails with one line for each function that had a fault.
fn done() {
    let all: Vec<String> = FAULTS.with(|f| f.take().into_values().collect());
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    run_with(false, name, a, call);
}

fn run_with<R: Debug, E: Debug>(
    nan_is_allowed: bool,
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
) {
    let Ok(result) = catch_unwind(AssertUnwindSafe(call)) else {
        return fault(name, format!("panic in {name}{a:?}"));
    };
    if let Ok(value) = result {
        if nan_is_allowed {
            return;
        }
        if a.iter().any(|x| x.is_nan()) {
            return fault(name, format!("{name}{a:?}: NaN was accepted"));
        }
        let text = format!("{value:?}");
        if text.contains("NaN") {
            fault(name, format!("{name}{a:?} gave {text}"));
        }
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(false, name, good, call);
}

fn sweep_with<const N: usize, R: Debug, E: Debug>(
    nan_is_allowed: bool,
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run_with(nan_is_allowed, name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// An index as a float.
fn index(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

fn opt() -> Options<f64> {
    Options::default()
}

fn rosen(c: f64) -> impl Fn(&[f64]) -> f64 {
    move |x| {
        let (a, b) = (1.0 - x[0], x[1] - x[0] * x[0]);
        c * (a * a + 100.0 * b * b)
    }
}

fn rosen_g(c: f64) -> impl Fn(&[f64], &mut [f64]) -> f64 {
    move |x, g| {
        let (a, b) = (1.0 - x[0], x[1] - x[0] * x[0]);
        g[0] = c * (-2.0 * a - 400.0 * x[0] * b);
        g[1] = c * 200.0 * b;
        c * (a * a + 100.0 * b * b)
    }
}

const T: [f64; 4] = [0.31, 0.97, 1.73, 2.59];
const Y: [f64; 4] = [0.52, 1.34, 2.21, 3.78];

fn res(s: f64) -> impl Fn(&[f64], &mut [f64]) {
    move |x, r| {
        for ((r, t), y) in r.iter_mut().zip(T).zip(Y) {
            *r = s * (x[0] + x[1] * t - y);
        }
    }
}

fn jac(s: f64) -> impl Fn(&[f64], &mut [f64]) {
    move |_, j| {
        for i in 0..4 {
            j[2 * i] = s;
            j[2 * i + 1] = s * T[i];
        }
    }
}

fn matrix(first: f64, second: f64) -> Vec<f64> {
    vec![first, second, 1.0, 1.1, 1.0, 2.4, 1.0, 3.2]
}

fn spd(a: f64, b: f64, c: f64) -> Vec<f64> {
    vec![a, b, 0.6, b, c, 0.7, 0.6, 0.7, 2.3]
}

fn factor(a: f64, b: f64, c: f64) -> Vec<f64> {
    let mut l = spd(a, b, c);
    cholesky_factor(&mut l, 3).unwrap();
    l
}

fn curve_p(curve: Curve, a: f64, ln_c: f64) -> Vec<f64> {
    match curve {
        Curve::Logistic4 => vec![a, 1.3, ln_c, 2.1],
        Curve::Logistic5 => vec![a, 1.3, ln_c, 2.1, 0.8],
        _ => vec![a, ln_c],
    }
}

fn diag(n: usize, first: f64) -> Vec<f64> {
    let mut c = vec![0.0; n * n];
    for i in 0..n {
        c[i * n + i] = 0.01 * (index(i) + 1.3);
    }
    c[0] = first;
    c
}

const CX: [f64; 7] = [0.3, 0.9, 1.7, 2.9, 4.1, 6.3, 8.7];

fn curve_y(curve: Curve) -> Vec<f64> {
    let p = curve_p(curve, 0.1, 0.4);
    CX.iter()
        .enumerate()
        .map(|(i, &x)| curve_value(curve, &p, x).unwrap() * (1.0 + 0.003 * (index(i) - 3.0)))
        .collect()
}

#[test]
fn one_dimension_and_differences() {
    sweeps! {
        golden(a = -2.1, b = 4.7, c = 1.0) => golden(|x| c * (x - 1.3) * (x - 1.3), a, b, &opt());
        brent_min(a = -2.1, b = 4.7, c = 1.0) => brent_min(|x| c * (x - 1.3) * (x - 1.3), a, b, &opt());
        bracket_min(a = 2.3, b = 3.1, c = 1.0) => bracket_min(|x| c * (x - 1.3) * (x - 1.3), a, b, &opt());
        derivative_richardson(x = 1.37, c = 1.0) => derivative_richardson(|x| c * x * x * x, x);
        gradient_fd(x = -1.2, y = 1.1, c = 1.0) => {
            let mut g = [0.0; 2];
            gradient_fd(|v| rosen(c)(v), &mut [x, y], &mut g).map(|n| (n, g))
        };
        gradient_richardson(x = -1.2, y = 1.1, c = 1.0) => {
            let mut g = [0.0; 2];
            gradient_richardson(|v| rosen(c)(v), &mut [x, y], &mut g).map(|n| (n, g))
        };
        hessian_fd(x = -1.2, y = 1.1, c = 1.0) => {
            let mut h = [0.0; 4];
            hessian_fd(|v| rosen(c)(v), &mut [x, y], &mut h).map(|n| (n, h))
        };
        jacobian_fd(x = 0.4, y = 0.9, s = 1.0) => {
            let mut r0 = [0.0; 4];
            let mut j = [0.0; 8];
            let mut x = [x, y];
            res(s)(&x, &mut r0);
            jacobian_fd(res(s), &mut x, &r0, &mut j, &mut [0.0; 64]).map(|n| (n, j))
        };
    }
    done();
}

#[test]
fn minimizers() {
    sweeps! {
        bfgs(x = -1.2, y = 1.1, c = 1.0) => {
            let mut p = [x, y];
            bfgs(rosen_g(c), &mut p, &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        bfgs_fd(x = -1.2, y = 1.1, c = 1.0) => {
            let mut p = [x, y];
            bfgs_fd(rosen(c), &mut p, &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        lbfgs(x = -1.2, y = 1.1, c = 1.0) => {
            let mut p = [x, y];
            lbfgs(rosen_g(c), &mut p, 4, &opt(), &mut [0.0; 128]).map(|m| (m, p))
        };
        nelder_mead(x = -1.2, y = 1.1, c = 1.0) => {
            let mut p = [x, y];
            nelder_mead(rosen(c), &mut p, &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        nelder_mead_bounded(x = -1.2, lo = -2.0, hi = 0.9) => {
            let mut p = [x, 1.1];
            nelder_mead_bounded(rosen(1.0), &mut p, &[lo, -2.0], &[hi, 2.0], &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        powell(x = -1.2, y = 1.1, c = 1.0) => {
            let mut p = [x, y];
            powell(rosen(c), &mut p, &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        powell_bounded(x = -1.2, lo = -2.0, hi = 0.9) => {
            let mut p = [x, 1.1];
            powell_bounded(rosen(1.0), &mut p, &[lo, -2.0], &[hi, 2.0], &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
    }
    done();
}

#[test]
fn least_squares_and_covariance() {
    sweeps! {
        levenberg_marquardt(x = 0.3, y = 0.2, s = 1.0) => {
            let mut p = [x, y];
            levenberg_marquardt(res(s), jac(s), &mut p, 4, &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        levenberg_marquardt_fd(x = 0.3, y = 0.2, s = 1.0) => {
            let mut p = [x, y];
            levenberg_marquardt_fd(res(s), &mut p, 4, &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        levenberg_marquardt_weighted(x = 0.3, w = 1.0, s = 1.0) => {
            let mut p = [x, 0.2];
            levenberg_marquardt_weighted(res(s), jac(s), &[w, 2.0, 0.5, 1.5], &mut p, 4, &opt(), &mut [0.0; 64]).map(|m| (m, p))
        };
        levenberg_marquardt_robust(x = 0.3, f = 0.8, s = 1.0) => {
            let mut p = [x, 0.2];
            levenberg_marquardt_robust(res(s), jac(s), Loss::Huber, f, &mut p, 4, &opt(), &mut [0.0; 128]).map(|m| (m, p))
        };
        covariance(j0 = 1.0, j1 = 0.3, cost = 0.37) => {
            let mut c = [0.0; 4];
            covariance(&matrix(j0, j1), 4, 2, cost, &mut c, &mut [0.0; 64]).map(|()| c)
        };
        covariance_unscaled(j0 = 1.0, j1 = 0.3) => {
            let mut c = [0.0; 4];
            covariance_unscaled(&matrix(j0, j1), 4, 2, &mut c, &mut [0.0; 64]).map(|()| c)
        };
        standard_errors(a = 4.1, b = 0.3, c = 2.9) => {
            let mut s = [0.0; 2];
            standard_errors(&[a, b, b, c], 2, &mut s).map(|()| s)
        };
        correlation(a = 4.1, b = 0.3, c = 2.9) => {
            let mut s = [0.0; 4];
            correlation(&[a, b, b, c], 2, &mut s).map(|()| s)
        };
    }
    done();
}

#[test]
fn linear_algebra_and_nnls() {
    sweeps! {
        cholesky_factor(a = 4.1, b = 1.2, c = 3.1) => {
            let mut m = spd(a, b, c);
            cholesky_factor(&mut m, 3).map(|()| m)
        };
        cholesky_solve(a = 4.1, b = 1.2, c = 3.1) => {
            let mut v = [1.1, -0.4, 2.3];
            let mut l = factor(4.1, 1.2, 3.1);
            (l[0], l[3], l[4]) = (a, b, c);
            cholesky_solve(&l, 3, &mut v).map(|()| v)
        };
        cholesky_logdet(a = 4.1, b = 1.2, c = 3.1) => {
            let mut l = factor(4.1, 1.2, 3.1);
            (l[0], l[3], l[4]) = (a, b, c);
            cholesky_logdet(&l, 3)
        };
        cholesky_inverse(a = 4.1, b = 1.2, c = 3.1) => {
            let mut l = factor(4.1, 1.2, 3.1);
            (l[0], l[3], l[4]) = (a, b, c);
            let mut o = [0.0; 9];
            cholesky_inverse(&l, 3, &mut o).map(|()| o)
        };
        cholesky_rank1_update(a = 4.1, v0 = 0.5, v1 = 0.2) => {
            let mut l = factor(4.1, 1.2, 3.1);
            l[0] = a;
            let mut v = [v0, v1, 0.1];
            cholesky_rank1_update(&mut l, 3, &mut v).map(|()| (l, v))
        };
        nnls(a = 1.0, b = 0.3, y = 0.52) => {
            let mut x = [0.0; 2];
            let mut m = matrix(a, b);
            m[1] = b;
            let mut rhs = Y;
            rhs[0] = y;
            nnls(&m, 4, 2, &rhs, &mut x, &mut [0.0; 64]).map(|o| (o, x))
        };
        nnls_weighted(a = 1.0, s = 1.0, y = 0.52) => {
            let mut x = [0.0; 2];
            let mut rhs = Y;
            rhs[0] = y;
            nnls_weighted(&matrix(a, 0.3), 4, 2, &rhs, &[s, 2.0, 0.5, 1.5], &mut x, &mut [0.0; 64]).map(|o| (o, x))
        };
        bounded_least_squares(a = 1.0, lo = 0.0, hi = 0.4) => {
            let mut x = [0.0; 2];
            bounded_least_squares(&matrix(a, 0.3), 4, 2, &Y, &[lo, 0.1], &[hi, 2.0], &mut x, &mut [0.0; 64]).map(|o| (o, x))
        };
        nnls_covariance(a = 1.0, x0 = 0.4, norm = 0.37) => {
            let mut c = [0.0; 4];
            nnls_covariance(&matrix(a, 0.3), 4, 2, &[x0, 1.1], norm, &mut c, &mut [0.0; 64]).map(|()| c)
        };
        nnls_with_sum_constraint(a = 1.0, y = 0.52, total = 1.7) => {
            let mut x = [0.0; 2];
            let mut rhs = Y;
            rhs[0] = y;
            nnls_with_sum_constraint(&matrix(a, 0.3), 4, 2, &rhs, total, &mut x, &mut [0.0; 64]).map(|o| (o, x))
        };
    }
    done();
}

#[test]
fn curves() {
    let (l4, l5, mm) = (Curve::Logistic4, Curve::Logistic5, Curve::MichaelisMenten);
    for (k, curve) in [l4, l5, mm].into_iter().enumerate() {
        let n = curve.param_count();
        let (a0, c0) = if k == 2 { (3.7, 0.6) } else { (0.1, 0.4) };
        sweep("curve_value", [a0, c0, 1.37], |[a, c, x]| {
            curve_value(curve, &curve_p(curve, a, c), x)
        });
        sweep("curve_value_u", [a0, 0.01, 1.37], |[a, v, x]| {
            curve_value_u(curve, &curve_p(curve, a, c0), &diag(n, v), x)
        });
        sweep("curve_gradient", [a0, c0, 1.37], |[a, c, x]| {
            let mut g = vec![0.0; n];
            curve_gradient(curve, &curve_p(curve, a, c), x, &mut g).map(|v| (v, g))
        });
        sweep("curve_inverse", [a0, c0, 1.9], |[a, c, y]| {
            curve_inverse(curve, &curve_p(curve, a, c), y)
        });
        sweep("curve_inverse_u", [a0, 1.9, 0.05], |[a, y, s]| {
            curve_inverse_u(curve, &curve_p(curve, a, c0), &diag(n, 0.01), y, s)
        });
        sweep("curve_half_response", [a0, c0], |[a, c]| {
            curve_half_response(curve, &curve_p(curve, a, c))
        });
        sweep("curve_half_response_u", [a0, 0.01], |[a, v]| {
            curve_half_response_u(curve, &curve_p(curve, a, c0), &diag(n, v))
        });
        let y = curve_y(curve);
        sweep("curve_start", [0.3, y[0], y[6]], |[x0, y0, y6]| {
            let (mut x, mut yy, mut p) = (CX, y.clone(), vec![0.0; n]);
            x[0] = x0;
            yy[0] = y0;
            yy[6] = y6;
            curve_start(curve, &x, &yy, &mut p).map(|()| p)
        });
        sweep("curve_fit", [0.3, y[0], 1.0], |[x0, y0, w]| {
            let (mut x, mut yy, mut ww) = (CX, y.clone(), [1.0; 7]);
            x[0] = x0;
            yy[0] = y0;
            ww[0] = w;
            let mut p = if k == 2 {
                vec![3.0, 0.2]
            } else {
                curve_p(curve, 0.2, 0.0)
            };
            let work = &mut vec![0.0; curve_work_len(curve, 7)];
            curve_fit(curve, &x, &yy, &ww, &mut p, &opt(), work).map(|m| (m, p))
        });
        sweep("curve_covariance", [0.3, 1.0, 0.01], |[x0, w, cost]| {
            let (mut x, mut ww, mut c) = (CX, [1.0; 7], vec![0.0; n * n]);
            x[0] = x0;
            ww[0] = w;
            let work = &mut vec![0.0; curve_work_len(curve, 7)];
            curve_covariance(curve, &x, &ww, &curve_p(curve, a0, c0), cost, &mut c, work)
                .map(|()| c)
        });
    }
    done();
}

#[test]
fn options() {
    sweeps! {
        validate(xtol_abs = 1e-8, ftol_abs = 1e-8, gtol = 1e-8) => {
            let mut o = opt();
            (o.xtol_abs, o.ftol_abs, o.gtol) = (xtol_abs, ftol_abs, gtol);
            o.validate()
        };
    }
    sweep_with(
        true,
        "x_tolerance",
        [2.7, 1e-8, 1e-8],
        |[scale, xtol_abs, xtol_rel]| {
            let mut o = opt();
            (o.xtol_abs, o.xtol_rel) = (xtol_abs, xtol_rel);
            Ok::<_, ()>(o.x_tolerance(scale))
        },
    );
    sweep_with(
        true,
        "f_tolerance",
        [-13.9, 1e-8, 1e-8],
        |[f, ftol_abs, ftol_rel]| {
            let mut o = opt();
            (o.ftol_abs, o.ftol_rel) = (ftol_abs, ftol_rel);
            Ok::<_, ()>(o.f_tolerance(f))
        },
    );
    for curve in [Curve::Logistic4, Curve::Logistic5, Curve::MichaelisMenten] {
        assert!(curve.param_count() >= 2, "param_count");
    }
    done();
}

#[test]
fn errors_in_both_variables() {
    let x = [0.0, 0.9, 1.8, 2.6, 3.3, 4.4, 5.2, 6.1, 6.5, 7.4];
    let y = [5.9, 5.4, 4.4, 4.6, 3.5, 3.7, 2.8, 2.8, 2.4, 1.5];
    let line = |x: &[f64], b: &[f64], o: &mut [f64]| o[0] = b[0] + b[1] * x[0];
    let line_d = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g[0] = 1.0;
        g[1] = x[0];
        xd[0] = b[1];
    };
    let fit = |which: u8, [x0, y0, s0, b0]: [f64; 4]| {
        let (mut xs, mut ys, mut sx) = (x, y, [1.0; 10]);
        (xs[0], ys[0], sx[0]) = (x0, y0, s0);
        let sy = [1.0; 10];
        let data = OdrData {
            n: 10,
            m: 1,
            q: 1,
            x: &xs,
            y: &ys,
            sigma_x: &sx,
            sigma_y: &sy,
        };
        let (mut beta, mut delta, mut cov) = ([b0, -0.5], [0.0; 10], [0.0; 4]);
        let mut out = OdrOut {
            delta: &mut delta,
            cov: &mut cov,
        };
        let w = &mut [0.0; 512];
        let r = match which {
            0 => odr_fit(line, line_d, &data, &mut beta, &mut out, &opt(), w),
            1 => odr_fit_fd(line, &data, &mut beta, &mut out, &opt(), w),
            _ => {
                let limits = OdrLimits {
                    fixed: Some(&[false, false]),
                    lower: None,
                    upper: None,
                };
                odr_fixed(line, line_d, &data, &limits, &mut beta, &mut out, &opt(), w)
            }
        };
        r.map(|o| (o, beta, delta, cov))
    };
    sweep("odr_fit", [0.0, 5.9, 1.0, 5.0], |a| fit(0, a));
    sweep("odr_fit_fd", [0.0, 5.9, 1.0, 5.0], |a| fit(1, a));
    sweep("odr_fixed", [0.0, 5.9, 1.0, 5.0], |a| fit(2, a));
    sweep("odr_fit_cov", [0.0, 5.9, 1.0, 5.0], |[x0, y0, s0, b0]| {
        let (mut xs, mut ys, mut cv) = (x, y, [0.0; 40]);
        for i in 0..10 {
            cv[i * 4] = 1.0;
            cv[i * 4 + 3] = 1.0;
        }
        (xs[0], ys[0], cv[0]) = (x0, y0, s0);
        let data = OdrDataCov {
            n: 10,
            m: 1,
            q: 1,
            x: &xs,
            y: &ys,
            cov: &cv,
        };
        let (mut beta, mut delta, mut cov) = ([b0, -0.5], [0.0; 10], [0.0; 4]);
        let mut out = OdrOut {
            delta: &mut delta,
            cov: &mut cov,
        };
        odr_fit_cov(
            line,
            line_d,
            &data,
            &mut beta,
            &mut out,
            &opt(),
            &mut [0.0; 512],
        )
        .map(|o| (o, beta, delta, cov))
    });
    done();
}

#[test]
fn errors_in_both_variables_implicit() {
    let circle = |x: &[f64], b: &[f64], o: &mut [f64]| {
        o[0] = (x[0] - b[0]).powi(2) + (x[1] - b[1]).powi(2) - b[2] * b[2];
    };
    let circle_d = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
        g.copy_from_slice(&[-2.0 * (x[0] - b[0]), -2.0 * (x[1] - b[1]), -2.0 * b[2]]);
        xd.copy_from_slice(&[2.0 * (x[0] - b[0]), 2.0 * (x[1] - b[1])]);
    };
    let ring: Vec<f64> = (0..8)
        .flat_map(|i| {
            let (a, r) = (0.8 * f64::from(i) + 0.2, 2.0 + 0.01 * (f64::from(i) - 3.5));
            [1.0 + r * libm::cos(a), -0.5 + r * libm::sin(a)]
        })
        .collect();
    sweep(
        "odr_fit_implicit",
        [ring[0], ring[1], 0.05, 0.8],
        |[x0, x1, s, b0]| {
            let mut xs = ring.clone();
            (xs[0], xs[1]) = (x0, x1);
            let sig = [s; 16];
            let data = OdrData {
                n: 8,
                m: 2,
                q: 1,
                x: &xs,
                y: &[],
                sigma_x: &sig,
                sigma_y: &[],
            };
            let (mut beta, mut delta, mut cov) = ([b0, -0.3, 1.7], [0.0; 16], [0.0; 9]);
            let mut out = OdrOut {
                delta: &mut delta,
                cov: &mut cov,
            };
            odr_fit_implicit(
                circle,
                circle_d,
                &data,
                &mut beta,
                &mut out,
                &opt(),
                &mut [0.0; 1024],
            )
            .map(|o| (o, beta, delta, cov))
        },
    );
    done();
}

/// Whole numbers: 0, 1 and the largest value. The helpers that give a length must not panic.
#[test]
fn whole_numbers_and_empty_or_short_lists() {
    const WHOLE: [usize; 5] = [0, 1, 2, usize::MAX / 2, usize::MAX];
    for n in WHOLE {
        for m in WHOLE {
            let name = format!("work_len({n}, {m})");
            let _ = catch_unwind(|| {
                let _ = (
                    lm_work_len(m, n),
                    lm_robust_work_len(m, n),
                    nnls_work_len(m, n),
                );
                let _ = (
                    odr_work_len(n, m, 1, 1),
                    curve_work_len(Curve::Logistic4, m),
                );
                let _ = (bfgs_work_len(n), bfgs_fd_work_len(n), lbfgs_work_len(n, m));
                let _ = (nelder_mead_work_len(n), powell_work_len(n));
            })
            .map_err(|_| fault("work_len", format!("panic in {name}")));
        }
        // A size that does not match the slices: an error or a value, never a panic.
        let result = catch_unwind(AssertUnwindSafe(|| {
            let mut a = [4.0, 1.0, 1.0, 3.0];
            let mut b = [1.0, 2.0];
            let _ = cholesky_factor(&mut a, n);
            let _ = cholesky_solve(&a, n, &mut b);
            let _ = cholesky_logdet(&a, n);
            let _ = cholesky_inverse(&a, n, &mut [0.0; 4]);
            let _ = cholesky_rank1_update(&mut a, n, &mut b);
            let _ = covariance(&a, n, n, 1.0, &mut [0.0; 4], &mut [0.0; 32]);
            let _ = covariance_unscaled(&a, n, n, &mut [0.0; 4], &mut [0.0; 32]);
            let _ = standard_errors(&a, n, &mut b);
            let _ = correlation(&a, n, &mut [0.0; 4]);
            let _ = nnls(&a, n, n, &b, &mut b.clone(), &mut [0.0; 32]);
            let mut p = [0.3, 0.2];
            let _ = levenberg_marquardt_fd(res(1.0), &mut p, n, &opt(), &mut [0.0; 64]);
            let _ = curve_work_len(Curve::MichaelisMenten, n);
        }));
        if result.is_err() {
            fault("size", format!("panic with the size {n}"));
        }
    }
    // The options with the smallest and the largest counts.
    for count in [0, 1, u32::MAX] {
        let mut o = opt();
        (o.max_iter, o.max_evals) = (count, count);
        let mut x = [-1.2, 1.1];
        run("nelder_mead", &[], || {
            nelder_mead(rosen(1.0), &mut x, &o, &mut [0.0; 64]).map(|m| (m, x))
        });
    }
    done();
}

/// Empty lists and lists of a wrong length.
#[test]
fn empty_lists_and_lists_of_a_wrong_length() {
    let mut e: [f64; 0] = [];
    let work = &mut [0.0; 64];
    let o = opt();
    run("bfgs", &[], || bfgs(rosen_g(1.0), &mut e, &o, work));
    run("nelder_mead", &[], || {
        nelder_mead(rosen(1.0), &mut e, &o, work)
    });
    run("powell", &[], || powell(rosen(1.0), &mut e, &o, work));
    run("gradient_fd", &[], || {
        gradient_fd(rosen(1.0), &mut e, &mut [])
    });
    run("hessian_fd", &[], || {
        hessian_fd(rosen(1.0), &mut e, &mut [])
    });
    run("cholesky_factor", &[], || cholesky_factor(&mut e, 0));
    run("cholesky_factor", &[], || {
        cholesky_factor(&mut [1.0, 2.0], 2)
    });
    run("cholesky_solve", &[], || {
        cholesky_solve(&[1.0], 2, &mut [1.0])
    });
    run("cholesky_logdet", &[], || cholesky_logdet(&[1.0], 2));
    run("cholesky_inverse", &[], || {
        cholesky_inverse(&[1.0; 4], 2, &mut [0.0])
    });
    run("cholesky_rank1_update", &[], || {
        cholesky_rank1_update(&mut [1.0; 4], 2, &mut [0.0])
    });
    run("standard_errors", &[], || {
        standard_errors(&[1.0], 2, &mut [0.0; 2])
    });
    run("correlation", &[], || correlation(&[1.0], 2, &mut [0.0; 4]));
    run("covariance", &[], || {
        covariance(&[1.0], 4, 2, 1.0, &mut [0.0; 4], work)
    });
    run("covariance_unscaled", &[], || {
        covariance_unscaled(&[1.0], 4, 2, &mut [0.0; 4], work)
    });
    done();
}

/// Empty lists and wrong lengths in the least squares functions.
#[test]
fn wrong_lengths_in_least_squares_and_curves() {
    let mut e: [f64; 0] = [];
    let work = &mut [0.0; 64];
    let o = opt();
    run("nnls", &[], || {
        nnls(&[1.0], 4, 2, &[1.0], &mut [0.0; 2], work)
    });
    run("nnls_weighted", &[], || {
        nnls_weighted(&[1.0], 4, 2, &[1.0], &[1.0], &mut [0.0; 2], work)
    });
    run("bounded_least_squares", &[], || {
        bounded_least_squares(&[1.0], 4, 2, &[1.0], &[0.0], &[1.0], &mut [0.0; 2], work)
    });
    run("nnls_covariance", &[], || {
        nnls_covariance(&[1.0], 4, 2, &[1.0], 1.0, &mut [0.0; 4], work)
    });
    run("nnls_with_sum_constraint", &[], || {
        nnls_with_sum_constraint(&[1.0], 4, 2, &[1.0], 1.0, &mut [0.0; 2], work)
    });
    run("levenberg_marquardt", &[], || {
        levenberg_marquardt(res(1.0), jac(1.0), &mut e, 4, &o, work)
    });
    run("levenberg_marquardt_weighted", &[], || {
        levenberg_marquardt_weighted(res(1.0), jac(1.0), &[1.0], &mut [0.3, 0.2], 4, &o, work)
    });
    run("levenberg_marquardt_robust", &[], || {
        levenberg_marquardt_robust(res(1.0), jac(1.0), Loss::Huber, 1.0, &mut e, 4, &o, work)
    });
    run("jacobian_fd", &[], || {
        jacobian_fd(res(1.0), &mut [0.3, 0.2], &[1.0], &mut [0.0; 8], work)
    });
    run("bfgs_short_work", &[], || {
        bfgs(rosen_g(1.0), &mut [0.3, 0.2], &o, &mut [])
    });
    run("lbfgs", &[], || {
        lbfgs(rosen_g(1.0), &mut [0.3, 0.2], 0, &o, work)
    });
    run("curve_value", &[], || {
        curve_value(Curve::Logistic4, &[1.0], 1.0)
    });
    run("curve_gradient", &[], || {
        curve_gradient(Curve::Logistic4, &[1.0; 4], 1.0, &mut [])
    });
    run("curve_start", &[], || {
        curve_start(Curve::Logistic4, &[], &[], &mut [0.0; 4])
    });
    run("curve_start", &[], || {
        curve_start(Curve::Logistic4, &[1.0], &[1.0, 2.0], &mut [0.0; 4])
    });
    run("curve_fit", &[], || {
        curve_fit(
            Curve::MichaelisMenten,
            &[],
            &[],
            &[],
            &mut [1.0, 1.0],
            &o,
            work,
        )
    });
    run("curve_covariance", &[], || {
        curve_covariance(
            Curve::MichaelisMenten,
            &[1.0],
            &[],
            &[1.0, 1.0],
            1.0,
            &mut [0.0; 4],
            work,
        )
    });
    run("curve_inverse_u", &[], || {
        curve_inverse_u(Curve::Logistic4, &[0.1, 1.3, 0.4, 2.1], &[0.0], 1.0, 0.1)
    });
    run("curve_value_u", &[], || {
        curve_value_u(Curve::Logistic4, &[0.1, 1.3, 0.4, 2.1], &[], 1.0)
    });
    run("curve_half_response_u", &[], || {
        curve_half_response_u(Curve::Logistic4, &[0.1, 1.3, 0.4, 2.1], &[])
    });
    done();
}

/// Empty lists in the ODR functions, and in the line search functions.
#[test]
fn empty_lists_in_odr_and_line_search() {
    let work = &mut [0.0; 64];
    let o = opt();
    let data = OdrData {
        n: 3,
        m: 1,
        q: 1,
        x: &[],
        y: &[],
        sigma_x: &[],
        sigma_y: &[],
    };
    let (mut delta, mut cov) = ([0.0; 1], [0.0; 1]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let m = |_: &[f64], _: &[f64], o: &mut [f64]| o[0] = 0.0;
    let d = |_: &[f64], _: &[f64], _: &mut [f64], _: &mut [f64]| {};
    run("odr_fit", &[], || {
        odr_fit(m, d, &data, &mut [1.0, 1.0], &mut out, &o, work)
    });
    run("odr_fit_fd", &[], || {
        odr_fit_fd(m, &data, &mut [1.0, 1.0], &mut out, &o, work)
    });
    run("odr_fixed", &[], || {
        let l = OdrLimits {
            fixed: Some(&[true]),
            lower: Some(&[]),
            upper: None,
        };
        odr_fixed(m, d, &data, &l, &mut [1.0, 1.0], &mut out, &o, work)
    });
    let cdata = OdrDataCov {
        n: 3,
        m: 1,
        q: 1,
        x: &[],
        y: &[],
        cov: &[],
    };
    run("odr_fit_cov", &[], || {
        odr_fit_cov(m, d, &cdata, &mut [1.0, 1.0], &mut out, &o, work)
    });
    run("odr_fit_implicit", &[], || {
        odr_fit_implicit(m, d, &data, &mut [1.0, 1.0], &mut out, &o, work)
    });
    run("golden", &[], || golden(|x: f64| x, 1.0, 1.0, &o));
    run("brent_min", &[], || brent_min(|x: f64| x, 1.0, 1.0, &o));
    run("bracket_min", &[], || bracket_min(|x: f64| x, 1.0, 1.0, &o));
    done();
}
