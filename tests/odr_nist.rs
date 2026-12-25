//! The NIST `StRD` nonlinear sets (`docs/sources/nist-strd/*.dat`) fitted with `odr_fit` and an x error of 0.
//! The certified values are read from the files; no value is typed here. The fit with `sigma_x` 0 and
//! `sigma_y` 1 is an ordinary least squares fit, so it must give the certified parameters, the certified
//! residual sum of squares and the certified standard deviations (the scaled covariance).

use core::fmt::Write as _;
use ricemath_optim_small::{OdrData, OdrOut, Options, odr_fit, odr_work_len};

type Model = fn(&[f64], &[f64], &mut [f64]);
type Deriv = fn(&[f64], &[f64], &mut [f64], &mut [f64]);

struct Nist {
    start: Vec<f64>,
    cert: Vec<f64>,
    sd: Vec<f64>,
    s: f64,
    x: Vec<f64>,
    y: Vec<f64>,
}

fn nums(l: &str) -> Vec<f64> {
    l.split_whitespace()
        .filter_map(|t| t.parse().ok())
        .collect()
}

fn parse(text: &str, start_col: usize) -> Nist {
    let mut n = Nist {
        start: vec![],
        cert: vec![],
        sd: vec![],
        s: f64::NAN,
        x: vec![],
        y: vec![],
    };
    let mut in_data = false;
    for l in text.lines() {
        let t = l.trim_start();
        if in_data {
            let v = nums(t);
            if v.len() == 2 {
                n.y.push(v[0]);
                n.x.push(v[1]);
            }
        } else if t.starts_with("Data:") && t.split_whitespace().skip(1).eq(["y", "x"]) {
            in_data = true;
        } else if t.starts_with('b') && t.contains('=') {
            let v = nums(t.split('=').nth(1).unwrap());
            if v.len() == 4 {
                n.start.push(v[start_col]);
                n.cert.push(v[2]);
                n.sd.push(v[3]);
            }
        } else if t.starts_with("Residual Sum of Squares:") {
            n.s = nums(t.split(':').nth(1).unwrap())[0];
        }
    }
    n
}

fn misra(x: &[f64], b: &[f64], o: &mut [f64]) {
    o[0] = b[0] * (1.0 - (-b[1] * x[0]).exp());
}
fn misra_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let e = (-b[1] * x[0]).exp();
    g[0] = 1.0 - e;
    g[1] = b[0] * x[0] * e;
    xd[0] = b[0] * b[1] * e;
}
fn mgh09(x: &[f64], b: &[f64], o: &mut [f64]) {
    let x = x[0];
    o[0] = b[0] * (x * x + x * b[1]) / (x * x + x * b[2] + b[3]);
}
fn mgh09_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let x = x[0];
    let (u, d) = (x * x + x * b[1], x * x + x * b[2] + b[3]);
    g[0] = u / d;
    g[1] = b[0] * x / d;
    g[2] = -b[0] * u * x / (d * d);
    g[3] = -b[0] * u / (d * d);
    xd[0] = b[0] * ((2.0 * x + b[1]) * d - u * (2.0 * x + b[2])) / (d * d);
}
fn cubic(x: &[f64], b: &[f64], o: &mut [f64]) {
    let x = x[0];
    o[0] = (b[0] + x * (b[1] + x * (b[2] + x * b[3]))) / (1.0 + x * (b[4] + x * (b[5] + x * b[6])));
}
fn cubic_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let x = x[0];
    let u = b[0] + x * (b[1] + x * (b[2] + x * b[3]));
    let d = 1.0 + x * (b[4] + x * (b[5] + x * b[6]));
    let du = b[1] + x * (2.0 * b[2] + 3.0 * x * b[3]);
    let dd = b[4] + x * (2.0 * b[5] + 3.0 * x * b[6]);
    let mut p = 1.0 / d;
    for gi in g.iter_mut().take(4) {
        *gi = p;
        p *= x;
    }
    let mut p = -u / (d * d) * x;
    for gi in g.iter_mut().skip(4) {
        *gi = p;
        p *= x;
    }
    xd[0] = (du * d - u * dd) / (d * d);
}
fn eckerle(x: &[f64], b: &[f64], o: &mut [f64]) {
    let z = (x[0] - b[2]) / b[1];
    o[0] = b[0] / b[1] * (-0.5 * z * z).exp();
}
fn eckerle_d(x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]) {
    let z = (x[0] - b[2]) / b[1];
    let e = (-0.5 * z * z).exp();
    g[0] = e / b[1];
    g[1] = b[0] / (b[1] * b[1]) * e * (z * z - 1.0);
    g[2] = b[0] / (b[1] * b[1]) * e * z;
    xd[0] = -b[0] / (b[1] * b[1]) * e * z;
}

const FILES: [(&str, &str); 5] = [
    (
        "Misra1a",
        include_str!("../docs/sources/nist-strd/Misra1a.dat"),
    ),
    ("MGH09", include_str!("../docs/sources/nist-strd/MGH09.dat")),
    (
        "Thurber",
        include_str!("../docs/sources/nist-strd/Thurber.dat"),
    ),
    (
        "Eckerle4",
        include_str!("../docs/sources/nist-strd/Eckerle4.dat"),
    ),
    ("Hahn1", include_str!("../docs/sources/nist-strd/Hahn1.dat")),
];

fn run(name: &str, model: Model, deriv: Deriv, start_col: usize) -> (f64, f64) {
    let text = FILES.iter().find(|f| f.0 == name).unwrap().1;
    let nd = parse(text, start_col);
    let (n, p) = (nd.x.len(), nd.cert.len());
    assert!(
        n > 10 && nd.y.len() == n && nd.s.is_finite(),
        "{name}: parse"
    );
    let (zero, one) = (vec![0.0; n], vec![1.0; n]);
    let data = OdrData {
        n,
        m: 1,
        q: 1,
        x: &nd.x,
        y: &nd.y,
        sigma_x: &zero,
        sigma_y: &one,
    };
    let mut beta = nd.start.clone();
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; p * p]);
    let mut out = OdrOut {
        delta: &mut delta,
        cov: &mut cov,
    };
    let mut work = vec![0.0; odr_work_len(n, p, 1, 1)];
    let mut o = Options::default();
    o.xtol_abs = 1e-15;
    o.xtol_rel = 1e-15;
    o.ftol_abs = 0.0;
    o.ftol_rel = 1e-16;
    o.max_iter = 5000;
    let r = odr_fit(model, deriv, &data, &mut beta, &mut out, &o, &mut work).unwrap();
    let rel = |a: f64, b: f64| ((a - b) / b).abs();
    let mut worst = rel(r.s, nd.s);
    for i in 0..p {
        worst = worst.max(rel(beta[i], nd.cert[i]));
    }
    // The certified standard deviations come from the scaled covariance: cov * S / dof.
    let mut worst_sd: f64 = 0.0;
    for i in 0..p {
        worst_sd = worst_sd.max(rel((cov[i * p + i] * r.scale).sqrt(), nd.sd[i]));
    }
    println!(
        "{name}: iterations {} param/S {worst:e} sd {worst_sd:e}",
        r.iterations
    );
    (worst, worst_sd)
}

#[test]
fn given_nist_misra1a_when_odr_fit_with_sigma_x_zero_then_it_matches_the_certified_values() {
    let (a, b) = run("Misra1a", misra, misra_d, 0);
    assert!(a < 1e-8 && b < 1e-6, "{a} {b}");
}

#[test]
fn given_nist_mgh09_when_odr_fit_with_sigma_x_zero_then_it_matches_the_certified_values() {
    let (a, b) = run("MGH09", mgh09, mgh09_d, 1);
    assert!(a < 1e-6 && b < 1e-5, "{a} {b}");
}

#[test]
fn given_nist_thurber_when_odr_fit_with_sigma_x_zero_then_it_matches_the_certified_values() {
    let (a, b) = run("Thurber", cubic, cubic_d, 1);
    assert!(a < 1e-6 && b < 1e-5, "{a} {b}");
}

#[test]
fn given_nist_eckerle4_when_odr_fit_with_sigma_x_zero_then_it_matches_the_certified_values() {
    let (a, b) = run("Eckerle4", eckerle, eckerle_d, 1);
    assert!(a < 1e-6 && b < 1e-5, "{a} {b}");
}

#[test]
fn given_nist_hahn1_when_odr_fit_with_sigma_x_zero_then_it_matches_the_certified_values() {
    let (a, b) = run("Hahn1", cubic, cubic_d, 1);
    assert!(a < 1e-6 && b < 1e-5, "{a} {b}");
}

fn bound(d: f64) -> &'static str {
    ["1e-10", "1e-9", "1e-8", "1e-7", "1e-6", "1e-5"]
        .into_iter()
        .zip([1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5])
        .find(|(_, v)| d < *v)
        .map_or("1e-5 or more", |(t, _)| t)
}

/// The table page `docs/pages/validation-odr-nist.md`; `OPTIM_WRITE_REPORT=1` writes it.
#[test]
fn given_the_nist_sets_when_fitted_then_the_table_page_matches() {
    let rows: [(&str, Model, Deriv, usize); 5] = [
        ("Misra1a", misra, misra_d, 0),
        ("MGH09", mgh09, mgh09_d, 1),
        ("Thurber", cubic, cubic_d, 1),
        ("Eckerle4", eckerle, eckerle_d, 1),
        ("Hahn1", cubic, cubic_d, 1),
    ];
    let mut t = String::from(
        "# Validation of the fits against the NIST StRD nonlinear sets\n\n\
The test `tests/odr_nist.rs` reads the data and the certified values from `docs/sources/nist-strd/*.dat` \
(no value is typed in the test) and fits each set with `odr_fit`, `sigma_x` 0 and `sigma_y` 1, so the fit is an \
ordinary least squares fit. The columns give the largest relative difference to the certified parameters and to \
the certified residual sum of squares, and to the certified standard deviations (the covariance of the fit times `S / dof`). \
The start is Start 1 for Misra1a and Start 2 for the other sets.\n\n\
| Set | Points | Parameters | Parameters and S differ by less than | Standard deviations differ by less than |\n\
|---|---|---|---|---|\n",
    );
    for (name, m, d, col) in rows {
        let text = FILES.iter().find(|f| f.0 == name).unwrap().1;
        let nd = parse(text, col);
        let (a, b) = run(name, m, d, col);
        writeln!(
            t,
            "| {name} | {} | {} | {} | {} |\n",
            nd.x.len(),
            nd.cert.len(),
            bound(a),
            bound(b)
        )
        .unwrap();
    }
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/pages/validation-odr-nist.md"
    );
    if std::env::var("OPTIM_WRITE_REPORT").is_ok_and(|v| v == "1") {
        std::fs::write(path, t).unwrap();
        return;
    }
    assert_eq!(
        t,
        std::fs::read_to_string(path).unwrap(),
        "run with OPTIM_WRITE_REPORT=1"
    );
}
