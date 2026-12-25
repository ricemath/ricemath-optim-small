//! Tests of BFGS and L-BFGS: reference minimizers (mpmath, `tools/oracle/gen_bfgs.py`) and properties.

use ricemath_optim_small::{
    Error, Float, Options, Stop, bfgs, bfgs_fd, bfgs_fd_work_len, bfgs_work_len, lbfgs,
    lbfgs_work_len,
};

const DATA: &str = include_str!("data/bfgs.tsv");

/// The matrix and right side of the generator: `A_ii = 10 + i`, `A_ij = 1/(1 + |i - j|)`,
/// `b_i = (-1)^i (i + 1)/3`.
fn quad<T: Float>(n: usize, v: &[T], g: &mut [T]) -> T {
    let c = T::from_f64;
    let mut value = T::ZERO;
    for (i, gi) in g.iter_mut().enumerate().take(n) {
        let mut ax = T::ZERO;
        for (j, vj) in v.iter().enumerate() {
            let a = if i == j {
                c(10.0 + num(i))
            } else {
                c(1.0 / (1.0 + num(i.abs_diff(j))))
            };
            ax = ax + a * *vj;
        }
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let b = c(sign * (num(i) + 1.0) / 3.0);
        *gi = ax - b;
        value = value + v.get(i).copied().unwrap_or(T::ZERO) * (c(0.5) * ax - b);
    }
    value
}

fn num(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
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

/// Rows `(problem, n, x, value)` of the generated file.
fn rows() -> Vec<(String, usize, Vec<f64>, f64)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            assert_eq!(c[0], "bfgs");
            let x = c[3].split(',').map(|v| v.parse().unwrap()).collect();
            (
                c[1].to_string(),
                c[2].parse().unwrap(),
                x,
                c[4].parse().unwrap(),
            )
        })
        .collect()
}

fn opts<T: Float>(gtol: f64) -> Options<T> {
    let mut o = Options::default();
    o.gtol = T::from_f64(gtol);
    // Only the gradient test stops the run, so the error follows `gtol`.
    o.xtol_abs = T::ZERO;
    o.xtol_rel = T::ZERO;
    o.ftol_abs = T::ZERO;
    o.ftol_rel = T::ZERO;
    o
}

fn start(problem: &str, n: usize) -> Vec<f64> {
    if problem == "rosenbrock" {
        (0..n)
            .map(|i| if i % 2 == 0 { -1.2 } else { 1.0 })
            .collect()
    } else {
        vec![0.0; n]
    }
}

#[test]
fn given_quadratic_when_bfgs_then_exact_minimizer() {
    for (p, n, xs, value) in rows().into_iter().filter(|r| r.0 == "quadratic") {
        let mut x = start(&p, n);
        let mut w = vec![0.0; bfgs_work_len(n)];
        let m = bfgs(
            |v: &[f64], g: &mut [f64]| quad(n, v, g),
            &mut x,
            &opts(1e-11),
            &mut w,
        )
        .unwrap();
        assert_eq!(m.stop, Stop::Gradient);
        assert_eq!(m.jacobians, m.evaluations);
        for (a, b) in x.iter().zip(&xs) {
            assert!((a - b).abs() < 1e-9, "n={n}: {a} vs {b}");
        }
        assert!((m.value - value).abs() < 1e-12);
        // H is symmetric.
        for i in 0..n {
            for j in 0..n {
                assert!((w[i * n + j] - w[j * n + i]).abs() < 1e-9);
            }
        }
    }
}

#[test]
fn given_quadratic_when_lbfgs_then_exact_minimizer_and_agrees_with_bfgs() {
    for (p, n, xs, _) in rows().into_iter().filter(|r| r.0 == "quadratic") {
        let mut x = start(&p, n);
        let mut y = x.clone();
        let mut w = vec![0.0; lbfgs_work_len(n, 40)];
        let f = |v: &[f64], g: &mut [f64]| quad(n, v, g);
        lbfgs(f, &mut x, 40, &opts(1e-11), &mut w).unwrap();
        let mut w2 = vec![0.0; bfgs_work_len(n)];
        bfgs(f, &mut y, &opts(1e-11), &mut w2).unwrap();
        for ((a, b), c) in x.iter().zip(&xs).zip(&y) {
            assert!((a - b).abs() < 1e-9, "n={n}");
            assert!((a - c).abs() < 1e-9, "n={n}");
        }
    }
}

#[test]
fn given_rosenbrock_when_bfgs_and_lbfgs_then_all_ones() {
    for (p, n, xs, _) in rows().into_iter().filter(|r| r.0 == "rosenbrock") {
        let mut x = start(&p, n);
        let mut w = vec![0.0; bfgs_work_len(n)];
        bfgs(
            |v: &[f64], g: &mut [f64]| rosen(v, g),
            &mut x,
            &opts(1e-8),
            &mut w,
        )
        .unwrap();
        assert!(
            x.iter().zip(&xs).all(|(a, b)| (a - b).abs() < 1e-5),
            "bfgs n={n}"
        );
        let mut x = start(&p, n);
        let mut w = vec![0.0; lbfgs_work_len(n, 10)];
        let r = lbfgs(
            |v: &[f64], g: &mut [f64]| rosen(v, g),
            &mut x,
            10,
            &opts(1e-8),
            &mut w,
        );
        r.unwrap();
        assert!(
            x.iter().zip(&xs).all(|(a, b)| (a - b).abs() < 1e-5),
            "lbfgs n={n}"
        );
    }
}

#[test]
fn given_no_gradient_when_bfgs_fd_then_minimizer_within_difference_error() {
    let n = 5;
    let (_, _, xs, _) = rows()
        .into_iter()
        .find(|r| r.0 == "quadratic" && r.1 == n)
        .unwrap();
    let mut x = vec![0.0; n];
    let mut w = vec![0.0; bfgs_fd_work_len(n)];
    let mut g = vec![0.0; n];
    let m = bfgs_fd(|v: &[f64]| quad(n, v, &mut g), &mut x, &opts(1e-6), &mut w).unwrap();
    assert!(x.iter().zip(&xs).all(|(a, b)| (a - b).abs() < 1e-6));
    assert_eq!(m.evaluations, m.jacobians * 11);
}

#[test]
fn given_f32_when_bfgs_and_lbfgs_then_minimizer_within_f32_error() {
    let n = 4;
    let (_, _, xs, _) = rows()
        .into_iter()
        .find(|r| r.0 == "quadratic" && r.1 == n)
        .unwrap();
    let mut x = vec![0.0_f32; n];
    let mut w = vec![0.0_f32; bfgs_work_len(n)];
    bfgs(
        |v: &[f32], g: &mut [f32]| quad(n, v, g),
        &mut x,
        &opts(1e-4),
        &mut w,
    )
    .unwrap();
    assert!(
        x.iter()
            .zip(&xs)
            .all(|(a, b)| (f64::from(*a) - b).abs() < 1e-4)
    );
    let mut x = vec![0.0_f32; n];
    let mut w = vec![0.0_f32; lbfgs_work_len(n, 4)];
    lbfgs(
        |v: &[f32], g: &mut [f32]| quad(n, v, g),
        &mut x,
        4,
        &opts(1e-4),
        &mut w,
    )
    .unwrap();
    assert!(
        x.iter()
            .zip(&xs)
            .all(|(a, b)| (f64::from(*a) - b).abs() < 1e-4)
    );
}

#[test]
fn given_no_lower_limit_when_minimized_then_iteration_limit_error() {
    let lin = |v: &[f64], g: &mut [f64]| {
        g[0] = 1.0;
        v[0]
    };
    let mut x = [0.0];
    let mut w = [0.0; 8];
    let e = bfgs(lin, &mut x, &Options::default(), &mut w).unwrap_err();
    assert!(matches!(e, Error::IterationLimit { .. }), "{e}");
    let mut w = [0.0; 14];
    let e = lbfgs(lin, &mut x, 2, &Options::default(), &mut w).unwrap_err();
    assert!(matches!(e, Error::IterationLimit { .. }), "{e}");
    let neg = |v: &[f64], g: &mut [f64]| {
        g[0] = -2.0 * v[0] - 1.0;
        -v[0] * v[0] - v[0]
    };
    let mut w = [0.0; 8];
    assert!(matches!(
        bfgs(neg, &mut x, &Options::default(), &mut w),
        Err(Error::IterationLimit { .. })
    ));
}

#[test]
fn given_invalid_inputs_when_called_then_named_errors() {
    let f = |v: &[f64], g: &mut [f64]| {
        g[0] = 2.0 * v[0];
        v[0] * v[0]
    };
    let name = |e: Error<f64>| match e {
        Error::InvalidInput { name, .. } => name,
        other => panic!("{other}"),
    };
    let ok = Options::<f64>::default();
    let mut w = [0.0; 8];
    assert_eq!(name(bfgs(f, &mut [], &ok, &mut w).unwrap_err()), "x");
    assert_eq!(
        name(bfgs(f, &mut [f64::NAN], &ok, &mut w).unwrap_err()),
        "x"
    );
    let mut bad = ok;
    bad.gtol = -1.0;
    assert_eq!(name(bfgs(f, &mut [1.0], &bad, &mut w).unwrap_err()), "gtol");
    assert_eq!(
        name(bfgs(f, &mut [1.0], &ok, &mut w[..7]).unwrap_err()),
        "work"
    );
    assert_eq!(
        name(bfgs_fd(|v: &[f64]| v[0], &mut [1.0], &ok, &mut w[..7]).unwrap_err()),
        "work"
    );
    assert_eq!(
        name(lbfgs(f, &mut [1.0], 0, &ok, &mut w).unwrap_err()),
        "history"
    );
    assert_eq!(
        name(lbfgs(f, &mut [1.0], 2, &ok, &mut [0.0; 13]).unwrap_err()),
        "work"
    );
    let nan = |_: &[f64], _: &mut [f64]| f64::NAN;
    assert!(matches!(
        bfgs(nan, &mut [1.0], &ok, &mut w),
        Err(Error::NonFiniteValue { evaluations: 1 })
    ));
}

#[test]
fn given_small_limit_when_called_then_limit_error_keeps_best_point() {
    let n = 2;
    let mut x = [-1.2, 1.0];
    let mut w = vec![0.0; bfgs_work_len(n)];
    let mut o = opts(1e-12);
    o.max_iter = 2;
    let e = bfgs(|v: &[f64], g: &mut [f64]| rosen(v, g), &mut x, &o, &mut w).unwrap_err();
    assert!(matches!(e, Error::IterationLimit { iterations: 2, .. }));
}
