//! The report entries of the later functions (the first release is in `validation_report.rs`).
//!
//! Each entry replays the reference rows that the test of the function reads, with the tolerance
//! of that test, and counts them like the old entries do: `rows` is every checked reference row
//! (a value or an error), `error_rows` the rows that must give an error, `x_rows` the rows with a
//! cross check value, `eval_rows` the rows with an evaluation count. `worst` is the largest error
//! in units of the tolerance of its row, so a value of 1 or less means that the check passes.
//! A row outside its tolerance stops the test: the tolerance is never made larger here.
#![cfg(test)]

use crate::common::{Report, problems::Problem};
use ricemath_optim_small::bfgs::{
    bfgs, bfgs_fd, bfgs_fd_work_len, bfgs_work_len, lbfgs, lbfgs_work_len,
};
use ricemath_optim_small::calibration::{
    Curve, curve_covariance, curve_fit, curve_gradient, curve_half_response, curve_half_response_u,
    curve_inverse, curve_inverse_u, curve_start, curve_value, curve_value_u, curve_work_len,
};
use ricemath_optim_small::diff::{derivative_richardson, gradient_richardson, hessian_fd};
use ricemath_optim_small::lm::{
    Loss, levenberg_marquardt_robust, levenberg_marquardt_weighted, lm_robust_work_len, lm_work_len,
};
use ricemath_optim_small::nelder_mead::{nelder_mead_bounded, nelder_mead_work_len};
use ricemath_optim_small::nnls::{bounded_least_squares, nnls, nnls_work_len};
use ricemath_optim_small::powell::{powell_bounded, powell_work_len};
use ricemath_optim_small::{Error, Float, Options};

/// One named entry of the report.
pub(crate) type Entry = (&'static str, Report);

const TINY: f64 = f64::MIN_POSITIVE;

fn is64<T: Float>() -> bool {
    T::MANTISSA_DIGITS == 53
}

/// A checked number: `err` must not exceed `bound`; `unit` is the unit of `worst`.
fn put(r: &mut Report, what: &str, err: f64, bound: f64, unit: f64) {
    r.rows += 1;
    assert!(err <= bound, "{what}: error {err:e}, bound {bound:e}");
    r.worst = r.worst.max(err / unit.max(TINY));
}

/// A number with a relative tolerance and an absolute floor.
fn put_rel(r: &mut Report, what: &str, got: f64, o: f64, rel: f64, floor: f64) {
    let bound = rel * o.abs() + floor;
    put(r, what, (got - o).abs(), bound, bound);
}

fn nums(s: &str) -> Vec<f64> {
    s.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| v.parse().expect("a number"))
        .collect()
}

fn list<T: Float>(s: &str) -> Vec<T> {
    nums(s).into_iter().map(T::from_f64).collect()
}

fn table(data: &str) -> Vec<Vec<&str>> {
    data.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect()
}

fn num_of(i: usize) -> f64 {
    f64::from(u32::try_from(i).expect("small"))
}

// ---- bfgs, bfgs_fd, lbfgs: tests/data/bfgs.tsv ----

fn quad<T: Float>(n: usize, v: &[T], g: &mut [T]) -> T {
    let c = T::from_f64;
    let mut value = T::ZERO;
    for (i, gi) in g.iter_mut().enumerate().take(n) {
        let mut ax = T::ZERO;
        for (j, vj) in v.iter().enumerate() {
            let a = if i == j {
                c(10.0 + num_of(i))
            } else {
                c(1.0 / (1.0 + num_of(i.abs_diff(j))))
            };
            ax = ax + a * *vj;
        }
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let b = c(sign * (num_of(i) + 1.0) / 3.0);
        *gi = ax - b;
        value = value + v.get(i).copied().unwrap_or(T::ZERO) * (c(0.5) * ax - b);
    }
    value
}

fn rosen<T: Float>(v: &[T], g: &mut [T]) -> T {
    let c = T::from_f64;
    for x in g.iter_mut() {
        *x = T::ZERO;
    }
    let mut value = T::ZERO;
    for i in 0..v.len() - 1 {
        let (a, b) = (v[i], v[i + 1]);
        let t = b - a * a;
        value = value + c(100.0) * t * t + (c(1.0) - a) * (c(1.0) - a);
        g[i] = g[i] - c(400.0) * a * t - c(2.0) * (c(1.0) - a);
        g[i + 1] = g[i + 1] + c(200.0) * t;
    }
    value
}

fn gopts<T: Float>(gtol: f64) -> Options<T> {
    let mut o = Options::default();
    o.gtol = T::from_f64(gtol);
    o.xtol_abs = T::ZERO;
    o.xtol_rel = T::ZERO;
    o.ftol_abs = T::ZERO;
    o.ftol_rel = T::ZERO;
    o
}

type BfgsRow = (String, usize, Vec<f64>, f64);

fn bfgs_rows() -> Vec<BfgsRow> {
    table(include_str!("../data/bfgs.tsv"))
        .into_iter()
        .map(|c| {
            (
                c[1].to_string(),
                c[2].parse().expect("n"),
                nums(c[3]),
                c[4].parse().expect("v"),
            )
        })
        .collect()
}

fn start<T: Float>(problem: &str, n: usize) -> Vec<T> {
    (0..n)
        .map(|i| {
            if problem == "rosenbrock" {
                T::from_f64(if i % 2 == 0 { -1.2 } else { 1.0 })
            } else {
                T::ZERO
            }
        })
        .collect()
}

fn xs_close<T: Float>(r: &mut Report, what: &str, x: &[T], want: &[f64], tol: f64) {
    for (a, b) in x.iter().zip(want) {
        put(r, what, (a.to_f64() - b).abs(), tol, tol);
    }
}

fn bfgs_entries<T: Float>() -> [Entry; 3] {
    let (mut b, mut l, mut fd) = (Report::default(), Report::default(), Report::default());
    for (p, n, xs, value) in bfgs_rows() {
        let quadratic = p == "quadratic";
        if !is64::<T>() && !(quadratic && n == 4) {
            continue;
        }
        let (tol, gtol, hist) = match (is64::<T>(), quadratic) {
            (false, _) => (1e-4, 1e-4, 4),
            (true, true) => (1e-9, 1e-11, 40),
            (true, false) => (1e-5, 1e-8, 10),
        };
        let f = |v: &[T], g: &mut [T]| {
            if quadratic {
                quad(n, v, g)
            } else {
                rosen(v, g)
            }
        };
        let mut x = start::<T>(&p, n);
        let mut w = vec![T::ZERO; bfgs_work_len(n)];
        let m = bfgs(f, &mut x, &gopts(gtol), &mut w).expect("bfgs");
        xs_close(&mut b, "bfgs x", &x, &xs, tol);
        if quadratic && is64::<T>() {
            put(
                &mut b,
                "bfgs value",
                (m.value.to_f64() - value).abs(),
                1e-12,
                1e-12,
            );
        }
        let mut x = start::<T>(&p, n);
        let mut w = vec![T::ZERO; lbfgs_work_len(n, hist)];
        lbfgs(f, &mut x, hist, &gopts(gtol), &mut w).expect("lbfgs");
        xs_close(&mut l, "lbfgs x", &x, &xs, tol);
        if is64::<T>() && quadratic && n == 5 {
            let mut x = vec![T::ZERO; n];
            let mut w = vec![T::ZERO; bfgs_fd_work_len(n)];
            let mut g = vec![T::ZERO; n];
            bfgs_fd(|v: &[T]| quad(n, v, &mut g), &mut x, &gopts(1e-6), &mut w).expect("bfgs_fd");
            xs_close(&mut fd, "bfgs_fd x", &x, &xs, 1e-6);
        }
    }
    [("bfgs", b), ("bfgs_fd", fd), ("lbfgs", l)]
}

// ---- calibration: tests/data/calibration_curves.tsv (f64 only) ----

struct Cal {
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

fn cal_rows(kind: &str) -> Vec<Cal> {
    table(include_str!("../data/calibration_curves.tsv"))
        .into_iter()
        .filter(|c| c[0] == kind)
        .map(|c| Cal {
            kind: c[0].to_string(),
            curve: match c[1] {
                "logistic4" => Curve::Logistic4,
                "logistic5" => Curve::Logistic5,
                _ => Curve::MichaelisMenten,
            },
            p: nums(c[2]),
            xs: nums(c[3]),
            ys: nums(c[4]),
            weights: nums(c[5]),
            cov: nums(c[6]),
            extra: nums(c[7]),
            expected: nums(c[8]),
        })
        .collect()
}

fn fit_rows(value: &mut Report, cov: &mut Report) {
    for (kind, tol_p) in [("fit_exact", 1e-6), ("fit_noise", 1e-5)] {
        for r in cal_rows(kind) {
            let n = r.p.len();
            let mut p = vec![0.0; n];
            curve_start(r.curve, &r.xs, &r.ys, &mut p).expect("start");
            let mut work = vec![0.0; curve_work_len(r.curve, r.xs.len())];
            let mut opt = Options::default();
            opt.xtol_abs = 1e-13;
            opt.xtol_rel = 1e-13;
            opt.max_iter = 2000;
            opt.max_evals = 20000;
            let fit = curve_fit(r.curve, &r.xs, &r.ys, &r.weights, &mut p, &opt, &mut work)
                .expect("curve_fit");
            for (a, o) in p.iter().zip(&r.expected) {
                put_rel(value, &r.kind, *a, *o, tol_p, tol_p);
            }
            put_rel(value, "cost", fit.value, r.expected[n], 1e-6, 1e-12);
            let mut c = vec![0.0; n * n];
            curve_covariance(r.curve, &r.xs, &r.weights, &p, fit.value, &mut c, &mut work)
                .expect("curve_covariance");
            let scale = r.expected[n + 1..]
                .iter()
                .fold(0.0_f64, |s, v| s.max(v.abs()));
            for (a, o) in c.iter().zip(&r.expected[n + 1..]) {
                put_rel(cov, "covariance", *a, *o, 1e-3, 1e-3 * scale + 1e-14);
            }
        }
    }
}

fn calibration_entries() -> Vec<Entry> {
    let (mut value, mut grad, mut inv, mut half) = (
        Report::default(),
        Report::default(),
        Report::default(),
        Report::default(),
    );
    for r in cal_rows("value") {
        let f = curve_value(r.curve, &r.p, r.xs[0]).expect("value");
        put_rel(&mut value, "value", f, r.expected[0], 1e-13, 1e-14);
        let mut g = vec![0.0; r.p.len()];
        curve_gradient(r.curve, &r.p, r.xs[0], &mut g).expect("gradient");
        let scale = r.expected[1..].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        for (a, o) in g.iter().zip(&r.expected[1..]) {
            put_rel(&mut grad, "gradient", *a, *o, 1e-11, 1e-13 * scale);
        }
    }
    for r in cal_rows("inverse") {
        let x = curve_inverse(r.curve, &r.p, r.ys[0]).expect("inverse");
        put_rel(&mut inv, "inverse", x, r.expected[0], 1e-9, 0.0);
    }
    for r in cal_rows("half") {
        let x = curve_half_response(r.curve, &r.p).expect("half");
        put_rel(&mut half, "half", x, r.expected[0], 1e-10, 0.0);
    }
    let (mut value_u, mut inv_u, mut half_u) =
        (Report::default(), Report::default(), Report::default());
    for r in cal_rows("value_u") {
        let (f, sd) = curve_value_u(r.curve, &r.p, &r.cov, r.xs[0]).expect("value_u");
        put_rel(&mut value_u, "value_u", f, r.expected[0], 1e-13, 1e-14);
        put_rel(&mut value_u, "value_u sd", sd, r.expected[1], 1e-9, 1e-14);
    }
    for r in cal_rows("inverse_u") {
        let (x, sd) =
            curve_inverse_u(r.curve, &r.p, &r.cov, r.ys[0], r.extra[0]).expect("inverse_u");
        put_rel(&mut inv_u, "inverse_u", x, r.expected[0], 1e-9, 0.0);
        put_rel(&mut inv_u, "inverse_u sd", sd, r.expected[1], 1e-7, 0.0);
    }
    for r in cal_rows("half_u") {
        let (x, sd) = curve_half_response_u(r.curve, &r.p, &r.cov).expect("half_u");
        put_rel(&mut half_u, "half_u", x, r.expected[0], 1e-10, 0.0);
        put_rel(&mut half_u, "half_u sd", sd, r.expected[1], 1e-7, 0.0);
    }
    let (mut fit, mut cov) = (Report::default(), Report::default());
    fit_rows(&mut fit, &mut cov);
    vec![
        ("curve_covariance", cov),
        ("curve_fit", fit),
        ("curve_gradient", grad),
        ("curve_half_response", half),
        ("curve_half_response_u", half_u),
        ("curve_inverse", inv),
        ("curve_inverse_u", inv_u),
        ("curve_value", value),
        ("curve_value_u", value_u),
    ]
}

// ---- gradient_richardson, derivative_richardson, hessian_fd ----

fn richardson_problem<T: Float>(name: &str, x: &[T]) -> T {
    let c = T::from_f64;
    match name {
        "sphere3" => x.iter().fold(T::ZERO, |a, v| a + *v * *v),
        "rosenbrock" => {
            c(100.0) * (x[1] - x[0] * x[0]) * (x[1] - x[0] * x[0])
                + (c(1.0) - x[0]) * (c(1.0) - x[0])
        }
        "beale" => {
            let (a, b) = (x[0], x[1]);
            let t1 = c(1.5) - a + a * b;
            let t2 = c(2.25) - a + a * b * b;
            let t3 = c(2.625) - a + a * b * b * b;
            t1 * t1 + t2 * t2 + t3 * t3
        }
        _ => T::NAN,
    }
}

fn gradient_error<T: Float>(name: &str) -> bool {
    let mut x = match name {
        "empty_x" => vec![],
        "nan_x" => vec![T::NAN],
        "inf_x" => vec![T::INFINITY],
        _ => vec![T::ONE],
    };
    let mut g = vec![T::ZERO; if name == "short_g" { 0 } else { x.len() }];
    let bad = if name == "inf_f" { T::INFINITY } else { T::NAN };
    gradient_richardson(|_| bad, &mut x, &mut g).is_err()
}

fn richardson_entries<T: Float>() -> [Entry; 2] {
    let data = if is64::<T>() {
        include_str!("../data/gradient_richardson.tsv")
    } else {
        include_str!("../data/gradient_richardson_f32.tsv")
    };
    let (mut grad, mut der) = (Report::default(), Report::default());
    let eps = T::EPSILON.to_f64();
    for f in table(data) {
        if f[0] == "error" {
            grad.rows += 1;
            grad.error_rows += 1;
            assert!(gradient_error::<T>(f[1]), "error row {}", f[1]);
            continue;
        }
        let mut x: Vec<T> = list(f[2]);
        if f[0] == "evaluations" {
            let mut g = vec![T::ZERO; x.len()];
            let e = gradient_richardson(|v| richardson_problem(f[1], v), &mut x, &mut g)
                .expect("evaluations row");
            grad.rows += 1;
            grad.eval_rows += 1;
            assert_eq!(e, f[4].parse::<u32>().expect("count"), "{}", f[1]);
            continue;
        }
        let point = x.clone();
        let (idx, o, k, scale) = (nums(f[3]), nums(f[4]), nums(f[5]), nums(f[6]));
        let mut got = vec![T::NAN; x.len()];
        gradient_richardson(|v| richardson_problem(f[1], v), &mut x, &mut got).expect("gradient");
        for (j, g) in got.iter().enumerate() {
            let p = idx
                .iter()
                .position(|i| (*i - num_of(j)).abs() < 0.5)
                .expect("index");
            let bound = k[p] * eps * scale[p];
            put(
                &mut grad,
                "gradient_richardson",
                (g.to_f64() - o[p]).abs(),
                bound,
                eps * scale[p],
            );
            let (d, _) = derivative_richardson(
                |c| {
                    let mut s = point.clone();
                    s[j] = c;
                    richardson_problem(f[1], &s)
                },
                point[j],
            )
            .expect("derivative");
            put(
                &mut der,
                "derivative_richardson",
                (d.to_f64() - o[p]).abs(),
                bound,
                eps * scale[p],
            );
            der.x_rows += 1;
            grad.x_rows += 1;
        }
    }
    [
        ("derivative_richardson", der),
        ("gradient_richardson", grad),
    ]
}

fn hessian_error<T: Float>(name: &str) -> bool {
    let mut x = match name {
        "empty_x" => vec![],
        "nan_x" => vec![T::NAN],
        "inf_x" => vec![T::INFINITY],
        _ => vec![-T::ZERO, T::ONE],
    };
    let mut h = vec![T::ZERO; if name == "short_hess" { 3 } else { 4 }];
    let mut calls = 0;
    let f = |_: &[T]| {
        calls += 1;
        match name {
            "nan_f" => T::NAN,
            "inf_f" => T::INFINITY,
            "trial_nan" if calls == 1 => T::NAN,
            _ => T::ZERO,
        }
    };
    hessian_fd(f, &mut x, &mut h).is_err()
}

fn hessian_entry<T: Float>() -> Entry {
    let data = if is64::<T>() {
        include_str!("../data/hessian_fd.tsv")
    } else {
        include_str!("../data/hessian_fd_f32.tsv")
    };
    let mut rep = Report::default();
    let root = T::EPSILON.sqrt().to_f64();
    for row in table(data) {
        if row[0] == "error" {
            rep.rows += 1;
            rep.error_rows += 1;
            assert!(hessian_error::<T>(row[1]), "error row {}", row[1]);
            continue;
        }
        let p = Problem::parse(row[1]).expect("problem");
        let mut x: Vec<T> = list(row[2]);
        let dim = x.len();
        let mut h = vec![T::NAN; dim * dim + 1];
        let e = hessian_fd(|v: &[T]| p.f(v), &mut x, &mut h).expect("hessian");
        if row[0] == "evaluations" {
            rep.rows += 1;
            rep.eval_rows += 1;
            let o: f64 = row[5].parse().expect("count");
            assert!((f64::from(e) - o).abs() < 0.5, "{} evaluations", row[1]);
            continue;
        }
        let cols: Vec<Vec<f64>> = row[3..].iter().map(|c| nums(c)).collect();
        for (entry, got) in h.iter().take(dim * dim).enumerate() {
            let [o, k, scale, cross] = core::array::from_fn(|i| cols[i + 2][entry]);
            put(
                &mut rep,
                "hessian_fd",
                (got.to_f64() - o).abs(),
                k * root * scale,
                root * scale,
            );
            assert!(
                (cross - o).abs() <= 1e-6 * o.abs().max(1.0),
                "cross check of the row"
            );
            rep.x_rows += 1;
        }
    }
    ("hessian_fd", rep)
}

// ---- bounded Nelder-Mead and Powell: nm_bounded*.tsv, powell_bounded*.tsv ----

fn bounded_entry<T: Float>(is_powell: bool) -> Entry {
    let data = match (is_powell, is64::<T>()) {
        (false, true) => include_str!("../data/nm_bounded.tsv"),
        (false, false) => include_str!("../data/nm_bounded_f32.tsv"),
        (true, true) => include_str!("../data/powell_bounded.tsv"),
        (true, false) => include_str!("../data/powell_bounded_f32.tsv"),
    };
    let mut rep = Report::default();
    for r in table(data) {
        let p = Problem::parse(r[1]).expect("problem");
        let (mut x, lower, upper) = (list::<T>(r[5]), list::<T>(r[19]), list::<T>(r[20]));
        let mut options = Options::default();
        if r[6] != "-" {
            options.xtol_abs = T::from_f64(r[6].parse().expect("xtol"));
            options.xtol_rel = options.xtol_abs;
            options.ftol_abs = T::from_f64(r[7].parse().expect("ftol"));
            options.ftol_rel = options.ftol_abs;
        }
        let len = if is_powell {
            powell_work_len(x.len())
        } else {
            nelder_mead_work_len(x.len())
        };
        let mut work = vec![T::ZERO; len];
        let mut calls = 0_u32;
        let f = |v: &[T]| {
            calls += 1;
            p.f(v)
        };
        let result = if is_powell {
            powell_bounded(f, &mut x, &lower, &upper, &options, &mut work)
        } else {
            nelder_mead_bounded(f, &mut x, &lower, &upper, &options, &mut work)
        };
        rep.rows += 1;
        if r[11] != "-" {
            rep.error_rows += 1;
            let Err(Error::InvalidInput { name, .. }) = result else {
                panic!("{}: expected an error", r.join(" "));
            };
            assert_eq!(format!("InvalidInput:{name}"), r[11]);
            continue;
        }
        let m = result.expect("bounded fit");
        rep.eval_rows += 1;
        assert_eq!(
            m.evaluations,
            r[18].parse::<u32>().expect("evals"),
            "{}",
            r.join(" ")
        );
        let y = match (r[2], is_powell) {
            ("f", _) => m.value.to_f64(),
            ("evaluations", _) => f64::from(m.evaluations),
            _ => x[r[10].parse::<usize>().expect("index")].to_f64(),
        };
        let number = |i: usize| r[i].parse::<f64>().expect("number");
        let (oracle, scale, cross) = (number(12), number(15), number(17));
        let bound = scale * number(16);
        put(&mut rep, "bounded", (y - oracle).abs(), bound, scale);
        assert!(
            (y - cross).abs() <= bound + (cross - oracle).abs(),
            "cross check"
        );
        rep.x_rows += 1;
    }
    (
        if is_powell {
            "powell_bounded"
        } else {
            "nelder_mead_bounded"
        },
        rep,
    )
}

// ---- levenberg_marquardt_robust and levenberg_marquardt_weighted ----

fn robust_entry<T: Float>() -> Entry {
    let data = if is64::<T>() {
        include_str!("../data/lm_robust.tsv")
    } else {
        include_str!("../data/lm_robust_f32.tsv")
    };
    let mut rep = Report::default();
    let num = |s: &str| s.parse::<f64>().expect("number");
    for c in table(data) {
        let loss = match c[1] {
            "linear" => Loss::Linear,
            "soft_l1" => Loss::SoftL1,
            "huber" => Loss::Huber,
            "cauchy" => Loss::Cauchy,
            _ => Loss::Arctan,
        };
        let p = Problem::parse(c[2]).expect("problem");
        let mut x: Vec<T> = match c[2] {
            "exp_fit" => vec![T::ONE, T::from_f64(-0.1)],
            "quad_fit" => vec![T::ONE, T::HALF, T::from_f64(0.25)],
            _ => vec![T::ZERO, T::ZERO, T::ONE],
        };
        let r = |x: &[T], r: &mut [T]| {
            p.residual(x, r);
            if c[3] == "2" {
                r[1] = r[1] - T::TWO;
                let k = r.len() - 2;
                r[k] = r[k] + T::TWO;
            }
        };
        let j = |x: &[T], j: &mut [T]| p.jacobian(x, j);
        let mut o = Options::default();
        o.xtol_rel = T::from_f64(if is64::<T>() { 1e-9 } else { 1e-4 });
        (o.xtol_abs, o.ftol_rel) = (o.xtol_rel, o.xtol_rel);
        let mut work = vec![T::ZERO; lm_robust_work_len(p.m(), x.len())];
        let scale = T::from_f64(num(c[4]));
        let result = levenberg_marquardt_robust(r, j, loss, scale, &mut x, p.m(), &o, &mut work);
        rep.rows += 1;
        if c[11] != "-" {
            rep.error_rows += 1;
            assert!(
                matches!(
                    result,
                    Err(Error::InvalidInput {
                        name: "f_scale",
                        ..
                    })
                ),
                "{c:?}"
            );
            continue;
        }
        let fit = result.expect("robust fit");
        let i: usize = c[5].parse().expect("index");
        let actual = if i == x.len() { fit.value } else { x[i] }.to_f64();
        let (oracle, bscale) = (num(c[6]), num(c[8]));
        put(
            &mut rep,
            "robust",
            (actual - oracle).abs(),
            num(c[7]) * bscale,
            bscale,
        );
        let cross = num(c[9]);
        assert!((actual - cross).abs() <= num(c[7]) * bscale + (cross - oracle).abs());
        rep.x_rows += 1;
        let ev: u32 = c[10].parse().expect("evals");
        assert!(fit.evaluations <= (2 * ev).max(ev + 30), "{c:?}");
        rep.eval_rows += 1;
    }
    ("levenberg_marquardt_robust", rep)
}

fn weighted_model<T: Float>(name: &str, x: &[T], t: T) -> T {
    match name {
        "line" => x[0] + x[1] * t,
        "decay" => x[0] * (x[1] * t).exp(),
        _ => {
            let d = t - x[1];
            x[0] * (-d * d).exp()
        }
    }
}

fn weighted_entry<T: Float>() -> Entry {
    let data = if is64::<T>() {
        include_str!("../data/lm_weighted.tsv")
    } else {
        include_str!("../data/lm_weighted_f32.tsv")
    };
    let mut rep = Report::default();
    for c in table(data) {
        let name = c[1];
        let residual = |x: &[T], r: &mut [T]| {
            let truth = match name {
                "line" => [T::ONE, T::TWO],
                "decay" => [T::TWO, -T::HALF],
                _ => [T::TWO, T::ONE],
            };
            for (i, v) in r.iter_mut().enumerate() {
                let t = T::from_len(i) * T::HALF;
                let noise = (T::from_len(i % 3) - T::ONE) / T::from_f64(16.0);
                *v = weighted_model(name, x, t) - (weighted_model(name, &truth, t) + noise);
            }
        };
        let jacobian = |x: &[T], j: &mut [T]| {
            for (i, row) in j.chunks_exact_mut(2).enumerate() {
                let t = T::from_len(i) * T::HALF;
                let (a, b) = match name {
                    "line" => (T::ONE, t),
                    "decay" => {
                        let e = (x[1] * t).exp();
                        (e, x[0] * t * e)
                    }
                    _ => {
                        let d = t - x[1];
                        let e = (-d * d).exp();
                        (e, T::TWO * x[0] * d * e)
                    }
                };
                row.copy_from_slice(&[a, b]);
            }
        };
        let mut x = list::<T>(c[5]);
        let weights = list::<T>(c[19]);
        let mut options = Options::default();
        options.xtol_abs = T::from_f64(c[6].parse().expect("xtol"));
        options.xtol_rel = options.xtol_abs;
        let mut work = vec![T::ZERO; lm_work_len(6, 2)];
        let result = levenberg_marquardt_weighted(
            residual, jacobian, &weights, &mut x, 6, &options, &mut work,
        );
        rep.rows += 1;
        if c[11] != "-" {
            rep.error_rows += 1;
            assert!(
                matches!(
                    result,
                    Err(Error::InvalidInput {
                        name: "weights",
                        ..
                    })
                ),
                "{c:?}"
            );
            continue;
        }
        let fit = result.expect("weighted fit");
        let evals: u32 = c[18].parse().expect("evals");
        assert!(fit.evaluations <= (2 * evals).max(evals + 30), "{c:?}");
        rep.eval_rows += 1;
        if c[2] == "evaluations" {
            continue;
        }
        let index: usize = c[10].parse().expect("index");
        let actual = if index == 2 { fit.value } else { x[index] }.to_f64();
        let (oracle, scale) = (
            c[12].parse::<f64>().expect("o"),
            c[15].parse::<f64>().expect("s"),
        );
        let bound = scale * c[16].parse::<f64>().expect("k");
        put(&mut rep, "weighted", (actual - oracle).abs(), bound, scale);
        let cross: f64 = c[17].parse().expect("cross");
        assert!(
            (actual - cross).abs() <= bound + (cross - oracle).abs(),
            "cross check"
        );
        rep.x_rows += 1;
    }
    ("levenberg_marquardt_weighted", rep)
}

// ---- nnls and bounded_least_squares: tests/data/nnls.tsv (f64 only) ----

fn nnls_entries() -> Vec<Entry> {
    let (mut plain, mut boxed) = (Report::default(), Report::default());
    let data = include_str!("../data/nnls.tsv");
    for line in data
        .lines()
        .filter(|l| l.starts_with("nnls\t") || l.starts_with("bounded\t"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (m, k): (usize, usize) = (f[2].parse().expect("m"), f[3].parse().expect("n"));
        let (a, b, want_x) = (nums(f[4]), nums(f[5]), nums(f[7]));
        let want_r: f64 = f[9].parse().expect("residual");
        let mut x = vec![0.0; k];
        let mut work = vec![0.0; nnls_work_len(m, k)];
        if f[0] == "nnls" {
            let out = nnls(&a, m, k, &b, &mut x, &mut work).expect("nnls");
            let top = want_x.iter().fold(1.0, |s: f64, v| s.max(v.abs()));
            for j in 0..k {
                put_rel(&mut plain, f[1], x[j], want_x[j], 1e-10, 1e-20 * top);
            }
            let col = (0..k)
                .map(|j| (0..m).map(|i| a[i * k + j].abs()).sum::<f64>())
                .fold(0.0, f64::max);
            let sc = col * b.iter().fold(0.0_f64, |s, v| s.max(v.abs())).max(1.0);
            put_rel(
                &mut plain,
                f[1],
                out.residual_norm,
                want_r,
                1e-10,
                1e-13 * sc,
            );
        } else {
            let (lo, hi) = f[6].split_once(';').expect("bounds");
            let (lo, hi) = (nums(lo), nums(hi));
            let out =
                bounded_least_squares(&a, m, k, &b, &lo, &hi, &mut x, &mut work).expect("bounded");
            for j in 0..k {
                put_rel(&mut boxed, f[1], x[j], want_x[j], 1e-9, 1e-9);
            }
            put_rel(&mut boxed, f[1], out.residual_norm, want_r, 1e-9, 1e-21);
        }
    }
    vec![("bounded_least_squares", boxed), ("nnls", plain)]
}

/// The new entries of one type, in the order of the report.
pub(crate) fn entries<T: Float>() -> Vec<Entry> {
    let mut out = Vec::new();
    out.extend(bfgs_entries::<T>());
    if is64::<T>() {
        out.extend(calibration_entries());
    }
    out.extend(richardson_entries::<T>());
    out.push(hessian_entry::<T>());
    out.push(robust_entry::<T>());
    out.push(weighted_entry::<T>());
    out.push(bounded_entry::<T>(false));
    out.push(bounded_entry::<T>(true));
    if is64::<T>() {
        out.extend(nnls_entries());
    }
    out.retain(|(_, r)| r.rows > 0);
    out
}
