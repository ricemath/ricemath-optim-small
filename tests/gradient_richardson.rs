//! Richardson gradient and scalar derivative behavior.
mod common;

use ricemath_optim_small::diff::{derivative_richardson, gradient_richardson};
use ricemath_optim_small::{Error, Float};

fn bits<T: Float>(x: &[T]) -> Vec<u64> {
    x.iter().map(|v| v.to_f64().to_bits()).collect()
}

#[test]
fn cubic_gradient_count_and_restore() {
    let mut x = [0.0_f64, 2.0];
    let before = bits(&x);
    let mut g = [0.0; 2];
    let mut calls = 0;
    let n = gradient_richardson(
        |v| {
            calls += 1;
            v[0] * v[0] * v[0] + v[1] * v[1] * v[1]
        },
        &mut x,
        &mut g,
    )
    .unwrap();
    assert_eq!((n, calls, bits(&x)), (8, 8, before));
    assert!((g[0]).abs() < 1e-6);
    assert!((g[1] - 12.0).abs() < 1e-6);
}

#[test]
fn scalar_derivative_and_nonfinite_sample() {
    let (d, n) = derivative_richardson(|v: f64| v * v * v, 2.0).unwrap();
    assert_eq!(n, 4);
    assert!((d - 12.0).abs() < 1e-6);
    let e = derivative_richardson(|_| f64::NAN, 1.0).unwrap_err();
    assert!(matches!(e, Error::NonFiniteValue { evaluations: 2 }));
}

#[test]
fn invalid_inputs_are_rejected_before_calls() {
    let mut calls = 0;
    let mut empty: [f64; 0] = [];
    let mut out = [];
    assert!(matches!(
        gradient_richardson(
            |_| {
                calls += 1;
                0.0
            },
            &mut empty,
            &mut out
        ),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert_eq!(calls, 0);
}

fn replay<T: Float>(data: &str) {
    // Given generated references, when replayed, then metadata and both estimates agree.
    assert!(data.contains("mpmath 1.3.0; calculation 70 digits; output 60 significant digits"));
    assert!(data.contains("cross: complex-step at 1e-30"));
    let mut rows = 0;
    for line in data.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] == "error" {
            error_row::<T>(fields[1]);
            continue;
        }
        if fields[0] == "evaluations" {
            let mut x = fields[2]
                .split(',')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect::<Vec<_>>();
            let mut g = vec![T::ZERO; x.len()];
            assert_eq!(
                gradient_richardson(|v| problem(fields[1], v), &mut x, &mut g).unwrap(),
                fields[4].parse::<u32>().unwrap()
            );
            continue;
        }
        let point: Vec<T> = fields[2]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let indices: Vec<usize> = fields[3].split(',').map(|v| v.parse().unwrap()).collect();
        let expected: Vec<f64> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let bounds: Vec<f64> = fields[5].split(',').map(|v| v.parse().unwrap()).collect();
        let scale: Vec<f64> = fields[6].split(',').map(|v| v.parse().unwrap()).collect();
        let cross: Vec<f64> = fields[7].split(',').map(|v| v.parse().unwrap()).collect();
        for (oracle, check) in expected.iter().zip(&cross) {
            assert!((oracle - check).abs() <= 1e-14 * (1.0 + oracle.abs()));
        }
        let mut x = point.clone();
        let original = bits(&x);
        let mut got = vec![T::NAN; x.len()];
        let mut calls = 0;
        let eval = gradient_richardson(
            |v| {
                calls += 1;
                problem(fields[1], v)
            },
            &mut x,
            &mut got,
        )
        .unwrap();
        assert_eq!(
            (eval, calls, bits(&x)),
            (u32::try_from(4 * x.len()).unwrap(), 4 * x.len(), original)
        );
        for (j, value) in got.iter().enumerate() {
            let p = indices.iter().position(|i| *i == j).unwrap();
            let (scalar, evaluations) = derivative_richardson(
                |coordinate| {
                    let mut sample = point.clone();
                    sample[j] = coordinate;
                    problem(fields[1], &sample)
                },
                point[j],
            )
            .unwrap();
            assert_eq!(evaluations, 4);
            assert_eq!(scalar.to_f64().to_bits(), value.to_f64().to_bits());
            assert!(
                (value.to_f64() - expected[p]).abs() <= bounds[p] * T::EPSILON.to_f64() * scale[p],
                "{line}"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 6);
}

fn error_row<T: Float>(name: &str) {
    let mut x = match name {
        "empty_x" => vec![],
        "nan_x" => vec![T::NAN],
        "inf_x" => vec![T::INFINITY],
        _ => vec![T::ONE],
    };
    let before = bits(&x);
    let mut g = vec![T::ZERO; if name == "short_g" { 0 } else { x.len() }];
    let mut calls = 0;
    let result = gradient_richardson(
        |_| {
            calls += 1;
            if name == "inf_f" { T::INFINITY } else { T::NAN }
        },
        &mut x,
        &mut g,
    );
    assert_eq!(bits(&x), before);
    match result.unwrap_err() {
        Error::InvalidInput { name: arg, .. } => {
            assert_eq!(arg, if name == "short_g" { "g" } else { "x" });
            assert_eq!(calls, 0);
        }
        Error::NonFiniteValue { evaluations } => assert_eq!((evaluations, calls), (2, 2)),
        other => panic!("unexpected error {other}"),
    }
}
fn problem<T: Float>(name: &str, x: &[T]) -> T {
    let c = T::from_f64;
    match name {
        "sphere3" => x.iter().fold(T::ZERO, |a, v| a + *v * *v),
        "rosenbrock" => {
            c(100.0) * (x[1] - x[0] * x[0]) * (x[1] - x[0] * x[0])
                + (c(1.0) - x[0]) * (c(1.0) - x[0])
        }
        "beale" => {
            (c(1.5) - x[0] + x[0] * x[1]) * (c(1.5) - x[0] + x[0] * x[1])
                + (c(2.25) - x[0] + x[0] * x[1] * x[1]) * (c(2.25) - x[0] + x[0] * x[1] * x[1])
                + (c(2.625) - x[0] + x[0] * x[1] * x[1] * x[1])
                    * (c(2.625) - x[0] + x[0] * x[1] * x[1] * x[1])
        }
        _ => T::NAN,
    }
}
#[test]
fn replay_oracle_tables() {
    replay::<f64>(include_str!("data/gradient_richardson.tsv"));
    replay::<f32>(include_str!("data/gradient_richardson_f32.tsv"));
}

#[test]
fn common_reference_problems_replay() {
    common::replay::<f64, _>("gradient_fd", |case| {
        let problem = case.problem().unwrap();
        let mut x = case.x0();
        if case.variant == "empty_x" {
            x.clear();
        }
        let mut g = vec![0.0; x.len() - usize::from(case.variant == "short_g")];
        let evaluations = ricemath_optim_small::gradient_fd(|v| problem.f(v), &mut x, &mut g)?;
        Ok(common::Outcome {
            values: g,
            evals: Some(evaluations),
        })
    });
}
