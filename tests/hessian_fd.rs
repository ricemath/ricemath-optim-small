//! Oracle replay and properties for the central-difference Hessian.
use ricemath_optim_small::diff::hessian_fd;
use ricemath_optim_small::{Error, Float};
fn bits<T: Float>(x: &[T]) -> Vec<u64> {
    x.iter().map(|v| v.to_f64().to_bits()).collect()
}
fn quadratic<T: Float>() {
    let mut x = [T::ONE, -T::ZERO];
    let before = bits(&x);
    let mut h = [T::NAN; 5];
    let count = hessian_fd(
        |v| v[0] * v[0] + T::TWO * v[0] * v[1] + T::from_f64(3.0) * v[1] * v[1],
        &mut x,
        &mut h,
    )
    .unwrap();
    assert_eq!(count, 9);
    assert_eq!(bits(&x), before);
    for (got, want) in h.iter().zip([2.0, 2.0, 2.0, 6.0]) {
        assert!((got.to_f64() - want).abs() <= 16.0 * T::EPSILON.sqrt().to_f64());
    }
    assert_eq!(h[1].to_f64().to_bits(), h[2].to_f64().to_bits());
    assert!(h[4].is_nan());
}
#[test]
fn quadratic_matrix_symmetry_and_restoration() {
    quadratic::<f64>();
    quadratic::<f32>();
}
fn problem<T: Float>(name: &str, x: &[T]) -> T {
    let c = T::from_f64;
    match name {
        "sphere3" => {
            (x[0] - c(1.0)) * (x[0] - c(1.0))
                + (x[1] + c(2.0)) * (x[1] + c(2.0))
                + (x[2] - c(0.5)) * (x[2] - c(0.5))
        }
        "rosenbrock" => {
            let a = x[1] - x[0] * x[0];
            let b = c(1.0) - x[0];
            c(100.0) * (a * a) + b * b
        }
        "beale" => {
            let y = x[1];
            let a = c(1.5) - x[0] + x[0] * y;
            let b = c(2.25) - x[0] + x[0] * (y * y);
            let d = c(2.625) - x[0] + x[0] * (y * y * y);
            a * a + b * b + d * d
        }
        "booth" => {
            let a = x[0] + c(2.0) * x[1] - c(7.0);
            let b = c(2.0) * x[0] + x[1] - c(5.0);
            a * a + b * b
        }
        "ellipse4" => x
            .iter()
            .zip([1.0, 10.0, 100.0, 1000.0])
            .zip([1.0, -1.0, 2.0, 0.5])
            .fold(T::ZERO, |s, ((v, w), a)| {
                let d = *v - c(a);
                s + c(w) * (d * d)
            }),
        _ => panic!("unknown problem {name}"),
    }
}
fn error_row<T: Float>(name: &str) {
    let mut x = match name {
        "empty_x" => vec![],
        "nan_x" => vec![T::NAN],
        "inf_x" => vec![T::INFINITY],
        _ => vec![-T::ZERO, T::ONE],
    };
    for fail_at in 1..=if name == "trial_nan" { 9 } else { 1 } {
        let before = bits(&x);
        let mut h = vec![T::ZERO; if name == "short_hess" { 3 } else { 4 }];
        let mut calls = 0;
        let result = hessian_fd(
            |_| {
                calls += 1;
                match name {
                    "nan_f" => T::NAN,
                    "inf_f" => T::INFINITY,
                    "trial_nan" if calls == fail_at => {
                        if calls % 2 == 0 {
                            T::NAN
                        } else {
                            -T::INFINITY
                        }
                    }
                    _ => T::ZERO,
                }
            },
            &mut x,
            &mut h,
        );
        assert_eq!(bits(&x), before);
        if matches!(name, "nan_f" | "inf_f" | "trial_nan") {
            assert!(
                matches!(result, Err(Error::NonFiniteValue { evaluations }) if evaluations == calls)
            );
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == if name == "short_hess" { "hess" } else { "x" })
            );
            assert_eq!(calls, 0);
        }
    }
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 9);
        if row[0] == "error" {
            error_row::<T>(row[1]);
            counts[2] += 1;
            continue;
        }
        let mut x: Vec<T> = row[2]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let before = bits(&x);
        let n = x.len();
        let mut h = vec![T::NAN; n * n];
        let mut calls = 0;
        let evaluations = hessian_fd(
            |v| {
                calls += 1;
                problem(row[1], v)
            },
            &mut x,
            &mut h,
        )
        .unwrap();
        assert_eq!((evaluations, bits(&x)), (calls, before));
        if row[0] == "evaluations" {
            let o: f64 = row[5].parse().unwrap();
            assert!((f64::from(evaluations) - o).abs() < 0.5);
            counts[1] += 1;
            continue;
        }
        assert_eq!(row[0], "hessian_fd");
        let columns: Vec<Vec<f64>> = row[3..]
            .iter()
            .map(|c| c.split(',').map(|v| v.parse().unwrap()).collect())
            .collect();
        for (column, (i, j)) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).enumerate() {
            assert_eq!(columns[0][column], f64::from(u32::try_from(i).unwrap()));
            assert_eq!(columns[1][column], f64::from(u32::try_from(j).unwrap()));
            assert_eq!(bits(&[h[i * n + j]]), bits(&[h[j * n + i]]));
            let (o, k, scale, cross) = (
                columns[2][column],
                columns[3][column],
                columns[4][column],
                columns[5][column],
            );
            assert!(
                (h[i * n + j].to_f64() - o).abs() <= k * T::EPSILON.sqrt().to_f64() * scale,
                "{line}: {}",
                h[i * n + j]
            );
            assert!((cross - o).abs() <= 1e-6 * o.abs().max(1.0));
            counts[0] += 1;
        }
        assert!(columns.iter().all(|c| c.len() == n * n));
    }
    assert_eq!(counts, [148, 20, 7]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/hessian_fd.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/hessian_fd_f32.tsv"));
}
