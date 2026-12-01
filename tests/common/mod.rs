//! The fixture reader, the replay helper and the test problems, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/cases.tsv` (f64) or
//! `cases_f32.tsv` (f32). The checks of the routes O, X and P are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and panics
//! at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves that the
//! helper rejects wrong results.
//!
//! Every test file calls [`replay`], and [`replay`] uses every item of this module (it checks
//! the syntax of each row with the accessors of [`Case`] and evaluates the test problems of
//! the rows), so no item here is unused in a test file.
#![cfg(test)]

pub(crate) mod problems;

use std::fs;
use std::path::PathBuf;

use problems::Problem;
use ricemath_optim_small::{Error, Float, Options};

/// The functions of the plan: both fixture files hold rows of each.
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

/// A number field (`nan`, `inf`, `-inf`, shortest round-trip text); `-` gives NaN.
fn num(field: &str) -> f64 {
    if field == "-" {
        return f64::NAN;
    }
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// A comma list of numbers; `-` or an empty field gives an empty list.
fn list(field: &str) -> Vec<f64> {
    if field == "-" || field.is_empty() {
        return Vec::new();
    }
    field.split(',').map(num).collect()
}

/// One row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// Column `function`.
    pub(crate) function: String,
    /// Column `problem` (a test problem, a matrix name or `matrix`).
    pub(crate) problem: String,
    /// Column `variant` (`f`, `r`, `j` for the problem rows; an input error case; or `-`).
    pub(crate) variant: String,
    a: f64,
    b: f64,
    x0: Vec<f64>,
    xtol: Option<f64>,
    ftol: Option<f64>,
    max_evals: Option<u32>,
    /// Column `extra` (text).
    pub(crate) extra: String,
    /// Column `index`: the component of the result that the row checks.
    pub(crate) index: usize,
    /// Column `error`: `-` or the error that the row must give.
    pub(crate) error: String,
    /// Column `o`: the oracle value (NaN for an error row).
    pub(crate) o: f64,
    unit_eps: bool,
    scale: f64,
    k: f64,
    x: Option<f64>,
    evals: Option<u32>,
}

impl Case {
    /// Column `a` in the type (the interval end or the first start point; NaN for `-`).
    pub(crate) fn a<T: Float>(&self) -> T {
        T::from_f64(self.a)
    }

    /// Column `b` in the type (NaN for `-`).
    pub(crate) fn b<T: Float>(&self) -> T {
        T::from_f64(self.b)
    }

    /// Column `x0` in the type: the start point (empty for `-`).
    pub(crate) fn x0<T: Float>(&self) -> Vec<T> {
        self.x0.iter().map(|v| T::from_f64(*v)).collect()
    }

    /// The options of the row: `xtol_abs = xtol_rel = xtol`, `ftol_abs = ftol_rel = ftol`,
    /// `max_evals`; a `-` keeps the default of the field.
    pub(crate) fn options<T: Float>(&self) -> Options<T> {
        let mut o = Options::default();
        if let Some(v) = self.xtol {
            o.xtol_abs = T::from_f64(v);
            o.xtol_rel = T::from_f64(v);
        }
        if let Some(v) = self.ftol {
            o.ftol_abs = T::from_f64(v);
            o.ftol_rel = T::from_f64(v);
        }
        if let Some(m) = self.max_evals {
            o.max_evals = m;
        }
        o
    }

    /// Column `extra` as the number of residuals `m` (least-squares rows; 0 when not a
    /// number).
    pub(crate) fn m(&self) -> usize {
        self.extra.parse().unwrap_or(0)
    }

    /// Column `extra` of a `cholesky_solve` row (`n;a row by row;b`): `(n, a, b)`;
    /// `(0, [], [])` when it is not of that form.
    pub(crate) fn cholesky<T: Float>(&self) -> (usize, Vec<T>, Vec<T>) {
        let parts: Vec<&str> = self.extra.split(';').collect();
        let parse = |s: &str| -> Vec<T> { list(s).into_iter().map(T::from_f64).collect() };
        match parts.as_slice() {
            [n, a, b] => (n.parse().unwrap_or(0), parse(a), parse(b)),
            _ => (0, Vec::new(), Vec::new()),
        }
    }

    /// Column `extra` of a `covariance` row (`m;n;jac row by row;cost`): `(m, n, jac,
    /// cost)`; `(0, 0, [], NaN)` when it is not of that form.
    pub(crate) fn covariance<T: Float>(&self) -> (usize, usize, Vec<T>, T) {
        let parts: Vec<&str> = self.extra.split(';').collect();
        match parts.as_slice() {
            [m, n, j, c] => (
                m.parse().unwrap_or(0),
                n.parse().unwrap_or(0),
                list(j).into_iter().map(T::from_f64).collect(),
                T::from_f64(num(c)),
            ),
            _ => (0, 0, Vec::new(), T::NAN),
        }
    }

    /// The test problem of the row (`None` for a matrix name).
    pub(crate) fn problem(&self) -> Option<Problem> {
        Problem::parse(&self.problem)
    }
}

/// What a function gave for a row: the whole result vector (the row checks `values[index]`)
/// and the evaluation count of a method.
#[derive(Clone, Debug)]
pub(crate) struct Outcome<T> {
    /// The result values (a method: the components of `x`, then the value).
    pub(crate) values: Vec<T>,
    /// The function evaluations of a method (none for the other functions).
    pub(crate) evals: Option<u32>,
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The rows with an evaluation count check (route P).
    pub(crate) eval_rows: usize,
    /// The largest route O error, in units of `u * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// The column names in the order of the reader.
const COLUMNS: [&str; 19] = [
    "function",
    "problem",
    "variant",
    "a",
    "b",
    "x0",
    "xtol",
    "ftol",
    "max_evals",
    "extra",
    "index",
    "error",
    "o",
    "o_dec",
    "unit",
    "scale",
    "k",
    "x",
    "evals",
];

/// Reads `tests/fixtures/cases.tsv` (f64) or `cases_f32.tsv` (f32), with the file checks.
fn read<T: Float>() -> (String, Vec<Case>) {
    let name = if T::MANTISSA_DIGITS == 53 {
        "cases.tsv"
    } else {
        "cases_f32.tsv"
    };
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().expect("no column line").split('\t').collect();
    assert_eq!(columns, COLUMNS, "{name}: columns");
    let cases: Vec<Case> = lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), COLUMNS.len(), "{name}: bad row {l:?}");
            Case {
                function: f[0].to_string(),
                problem: f[1].to_string(),
                variant: f[2].to_string(),
                a: num(f[3]),
                b: num(f[4]),
                x0: list(f[5]),
                xtol: (f[6] != "-").then(|| num(f[6])),
                ftol: (f[7] != "-").then(|| num(f[7])),
                max_evals: f[8].parse().ok(),
                extra: f[9].to_string(),
                index: f[10].parse().expect("index"),
                error: f[11].to_string(),
                o: num(f[12]),
                unit_eps: f[14] == "eps",
                scale: num(f[15]),
                k: num(f[16]),
                x: (f[17] != "-").then(|| num(f[17])),
                evals: f[18].parse().ok(),
            }
        })
        .collect();
    check_file(name, &cases);
    (name.to_string(), cases)
}

/// The file checks: every function of the plan has rows; value rows have a bound (`k` at
/// least 16 for unit eps and at least 2 for unit abs, `scale` greater than 0); error rows have
/// none; the accessors of [`Case`] parse every row; each named test problem exists and is
/// finite at the start point of its rows.
fn check_file(name: &str, cases: &[Case]) {
    for function in PLAN {
        assert!(
            cases.iter().any(|c| c.function == function),
            "{name}: no rows of {function}"
        );
    }
    for c in cases {
        if c.error == "-" {
            let floor = if c.unit_eps { 16.0 } else { 2.0 };
            assert!(
                c.k >= floor && c.scale > 0.0 && c.o.is_finite(),
                "{name}: {c:?}"
            );
        } else {
            assert!(
                c.o.is_nan() && c.k.is_nan() && c.x.is_none(),
                "{name}: {c:?}"
            );
        }
        let o = c.options::<f64>();
        let _ = (c.a::<f64>(), c.b::<f64>(), o.max_evals, c.m(), &c.variant);
        let _ = (c.cholesky::<f64>().0, c.covariance::<f64>().0, c.evals);
        let named = c.function != "cholesky_solve" && c.problem != "matrix";
        let p = c.problem();
        assert!(!named || p.is_some(), "{name}: unknown problem {c:?}");
        if let Some(p) = p {
            check_problem(name, p, c);
        }
    }
}

/// The test problem against the row: the start point of a value row gives a finite value.
fn check_problem(name: &str, p: Problem, c: &Case) {
    if c.error != "-" || p == Problem::NanFn {
        return;
    }
    let x = c.x0::<f64>();
    let m = p.m();
    if m > 0 {
        let (mut r, mut j) = (vec![0.0; m], vec![0.0; m * 3]);
        if x.len() >= 2 {
            p.residual(&x, &mut r);
            p.jacobian(&x, &mut j[..m * x.len()]);
        }
        assert!(r.iter().chain(&j).all(|v| v.is_finite()), "{name}: {c:?}");
    } else if p.is_scalar() {
        let v = if x.is_empty() { c.a::<f64>() } else { x[0] };
        assert!(p.f1(v).is_finite(), "{name}: {c:?}");
    } else {
        assert!(p.f(&x).is_finite(), "{name}: {c:?}");
    }
}

/// True when `got` is the error that the column `error` names (`InvalidInput:<name>`,
/// `NonFiniteValue`, `IterationLimit`, `NotPositiveDefinite`).
fn error_matches<T>(want: &str, got: &Error<T>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => matches!(
            (want, got),
            ("NonFiniteValue", Error::NonFiniteValue { .. })
                | ("IterationLimit", Error::IterationLimit { .. })
                | ("NotPositiveDefinite", Error::NotPositiveDefinite { .. })
        ),
    }
}

/// Replays every row of `function` through `f(case)`.
///
/// - Column `error` not `-`: `f` must return that error.
/// - Route O: `|y - o| <= k * u * scale` with `y = values[index]`, `u = EPSILON` of `T` for
///   unit `eps` and `u = 1` for unit `abs`.
/// - Route X, where the row has an `x`: `|y - x| <= k * u * scale + |x - o|`.
/// - Route P, where the row and the outcome have an evaluation count `e` and `got`:
///   `got <= max(2 e, e + 30)`.
pub(crate) fn replay<T, F>(function: &str, mut f: F) -> Report
where
    T: Float,
    F: FnMut(&Case) -> Result<Outcome<T>, Error<T>>,
{
    let (name, cases) = read::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for c in cases.iter().filter(|c| c.function == function) {
        report.rows += 1;
        let at = format!(
            "{name} {function} {} {} a={} b={} x0={:?} xtol={:?} ftol={:?} extra={} index={}",
            c.problem, c.variant, c.a, c.b, c.x0, c.xtol, c.ftol, c.extra, c.index
        );
        let got = f(c);
        if c.error != "-" {
            report.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_matches(&c.error, e)) {
                failures.push(format!("{at}: expected {}, got {got:?}", c.error));
            }
            continue;
        }
        let out = match got {
            Ok(out) => out,
            Err(e) => {
                failures.push(format!("{at}: expected {:e}, got the error {e:?}", c.o));
                continue;
            }
        };
        let Some(y) = out.values.get(c.index).map(|v| v.to_f64()) else {
            failures.push(format!("{at}: no value {}", c.index));
            continue;
        };
        let u = if c.unit_eps { T::EPSILON.to_f64() } else { 1.0 };
        let bound = c.k * u * c.scale;
        report.worst = report.worst.max((y - c.o).abs() / (u * c.scale));
        if (y - c.o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                c.o,
                (y - c.o).abs()
            ));
        }
        if let Some(x) = c.x {
            report.x_rows += 1;
            if (y - x).abs() > bound + (x - c.o).abs() {
                failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
            }
        }
        if let (Some(want), Some(got)) = (c.evals, out.evals) {
            report.eval_rows += 1;
            if got > (want * 2).max(want + 30) {
                failures.push(format!(
                    "{at}: route P: {got} evaluations, the mirror made {want}"
                ));
            }
        }
    }
    assert!(report.rows > 0, "{name}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    eprintln!(
        "{name} {function}: rows {} error rows {} x rows {} eval rows {} worst {:.3}",
        report.rows, report.error_rows, report.x_rows, report.eval_rows, report.worst
    );
    report
}
