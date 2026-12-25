//! Validation report: replays every function of the plan and compares the report with `docs/validation-report.json`.

mod common;
mod report_extra;

use core::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use common::{Case, Outcome};
use ricemath_optim_small::{
    Error, Float, bracket_min, brent_min, cholesky_factor, cholesky_solve, covariance, golden,
    gradient_fd, jacobian_fd, levenberg_marquardt, levenberg_marquardt_fd, lm_work_len,
    nelder_mead, nelder_mead_work_len, powell, powell_work_len,
};

/// The functions of the plan, in the order of the report.
const PLAN: [&str; 12] = [
    "problem",
    "golden",
    "brent_min",
    "bracket_min",
    "nelder_mead",
    "powell",
    "cholesky_solve",
    "gradient_fd",
    "jacobian_fd",
    "levenberg_marquardt",
    "levenberg_marquardt_fd",
    "covariance",
];

type Row<T> = Result<Outcome<T>, Error<T>>;

macro_rules! plain {
    ($values:expr, $evals:expr) => {
        Ok(Outcome {
            values: $values,
            evals: $evals,
        })
    };
}

/// A method row of a point: `x` then the value.
fn point<T: Float>(mut x: Vec<T>, value: T, evals: u32) -> Outcome<T> {
    x.push(value);
    Outcome {
        values: x,
        evals: Some(evals),
    }
}

/// One row of `function`; the input variant comes from `c.variant`.
fn row<T: Float>(function: &str, c: &Case) -> Row<T> {
    match function {
        "problem" => Ok(problem_row(c)),
        "golden" | "brent_min" | "bracket_min" => line_row(function, c),
        "nelder_mead" | "powell" => simplex_row(function, c),
        "cholesky_solve" => {
            let (n, mut a, mut b) = c.cholesky::<T>();
            cholesky_factor(&mut a, n)?;
            cholesky_solve(&a, n, &mut b)?;
            plain!(b, None)
        }
        "gradient_fd" | "jacobian_fd" => diff_row(function, c),
        "covariance" => {
            let (m, n, jac, cost) = c.covariance::<T>();
            let short = |k: usize, v: &str| k.saturating_sub(usize::from(c.variant == v));
            let mut cov = vec![T::ZERO; short(n * n, "short_cov")];
            let mut work = vec![T::ZERO; short(n * n + n, "short_work")];
            covariance(&jac, m, n, cost, &mut cov, &mut work)?;
            plain!(cov, None)
        }
        _ => fit_row(function == "levenberg_marquardt_fd", c),
    }
}

fn problem_row<T: Float>(c: &Case) -> Outcome<T> {
    let p = c.problem().expect("a problem row names a problem");
    let x = c.x0::<T>();
    let values = match c.variant.as_str() {
        "f" if p.is_scalar() => vec![p.f1(x[0])],
        "f" => vec![p.f(&x)],
        "r" => {
            let mut r = vec![T::ZERO; p.m()];
            p.residual(&x, &mut r);
            r
        }
        _ => {
            let mut j = vec![T::ZERO; p.m() * x.len()];
            p.jacobian(&x, &mut j);
            j
        }
    };
    Outcome {
        values,
        evals: None,
    }
}

fn line_row<T: Float>(function: &str, c: &Case) -> Row<T> {
    let p = c.problem().expect("a line row names a problem");
    let f = |x: T| p.f1(x);
    match function {
        "golden" => {
            let s = golden(f, c.a(), c.b(), &c.options())?;
            plain!(vec![s.x, s.value], Some(s.evaluations))
        }
        "brent_min" => {
            let s = brent_min(f, c.a(), c.b(), &c.options())?;
            plain!(vec![s.x, s.value], Some(s.evaluations))
        }
        _ => {
            let r = bracket_min(f, c.a(), c.b(), &c.options())?;
            plain!(vec![r.a, r.b, r.c, r.fa, r.fb, r.fc], Some(r.evaluations))
        }
    }
}

fn simplex_row<T: Float>(function: &str, c: &Case) -> Row<T> {
    let p = c.problem().expect("a simplex row names a problem");
    let mut x = if c.variant == "empty_x" {
        Vec::new()
    } else {
        c.x0::<T>()
    };
    let mut len = if function == "powell" {
        powell_work_len(x.len())
    } else {
        nelder_mead_work_len(x.len())
    };
    if c.variant == "short_work" {
        len = len.saturating_sub(1);
    }
    let mut work = vec![T::ZERO; len];
    let f = |v: &[T]| p.f(v);
    let m = if function == "powell" {
        powell(f, &mut x, &c.options(), &mut work)?
    } else {
        nelder_mead(f, &mut x, &c.options(), &mut work)?
    };
    Ok(point(x, m.value, m.evaluations))
}

fn diff_row<T: Float>(function: &str, c: &Case) -> Row<T> {
    let p = c.problem().expect("a derivative row names a problem");
    let mut x = c.x0::<T>();
    if function == "gradient_fd" {
        if c.variant == "empty_x" {
            x.clear();
        }
        let n = x.len();
        let mut g = vec![T::ZERO; n - usize::from(c.variant == "short_g")];
        let e = gradient_fd(|v: &[T]| p.f(v), &mut x, &mut g)?;
        return plain!(g, Some(e));
    }
    let (n, m) = (x.len(), p.m());
    let mut r0 = vec![T::ZERO; m];
    p.residual(&x, &mut r0);
    if c.variant == "empty_r0" {
        r0.clear();
    }
    let mut jac = vec![T::ZERO; m * n - usize::from(c.variant == "short_jac")];
    let mut work = vec![T::ZERO; m - usize::from(c.variant == "short_work")];
    let e = jacobian_fd(
        |v: &[T], r: &mut [T]| p.residual(v, r),
        &mut x,
        &r0,
        &mut jac,
        &mut work,
    )?;
    plain!(jac, Some(e))
}

fn fit_row<T: Float>(finite_difference: bool, c: &Case) -> Row<T> {
    let p = c.problem().expect("a least-squares row names a problem");
    let mut x = c.x0::<T>();
    x.truncate(if c.variant == "empty_x" { 0 } else { x.len() });
    let (n, m) = (x.len(), c.m());
    let short = usize::from(c.variant == "short_work");
    let mut work = vec![T::ZERO; lm_work_len(m, n).saturating_sub(short)];
    let options = c.options::<T>();
    let r = |v: &[T], r: &mut [T]| p.residual(v, r);
    let fit = if finite_difference {
        levenberg_marquardt_fd(r, &mut x, m, &options, &mut work)?
    } else {
        let j = |v: &[T], j: &mut [T]| p.jacobian(v, j);
        levenberg_marquardt(r, j, &mut x, m, &options, &mut work)?
    };
    Ok(point(x, fit.value, fit.evaluations))
}

/// The report of one type: one JSON line per function.
fn lines<T: Float>(name: &str, out: &mut String) {
    for function in PLAN {
        let r = common::replay::<T, _>(function, |c| row::<T>(function, c));
        writeln!(
            out,
            "{{\"function\":\"{function}\",\"type\":\"{name}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"eval_rows\":{},\"worst\":{:.3e}}}",
            r.rows, r.error_rows, r.x_rows, r.eval_rows, r.worst
        )
        .expect("write to a string");
    }
    for (function, r) in report_extra::entries::<T>() {
        writeln!(
            out,
            "{{\"function\":\"{function}\",\"type\":\"{name}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"eval_rows\":{},\"worst\":{:.3e}}}",
            r.rows, r.error_rows, r.x_rows, r.eval_rows, r.worst
        )
        .expect("write to a string");
    }
}

#[test]
fn report_equals_the_committed_file() {
    let mut report = String::new();
    lines::<f64>("f64", &mut report);
    lines::<f32>("f32", &mut report);
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "docs", "validation-report.json"]
        .iter()
        .collect();
    if std::env::var("OPTIM_WRITE_REPORT").is_ok_and(|v| v == "1") {
        fs::write(&path, &report).expect("write the report");
        return;
    }
    let committed = fs::read_to_string(&path).expect("read docs/validation-report.json");
    assert_eq!(
        report, committed,
        "report differs from docs/validation-report.json"
    );
}
