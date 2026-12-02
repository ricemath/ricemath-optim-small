//! Oracle replay and algebraic checks for the Cholesky extras.
mod common;
use ricemath_optim_small::linalg::{
    cholesky_factor, cholesky_inverse, cholesky_logdet, cholesky_rank1_update, cholesky_solve,
};
use ricemath_optim_small::{Error, Float};
fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn bits<T: Float>(v: &[T]) -> Vec<u64> {
    v.iter().map(|x| x.to_f64().to_bits()).collect()
}
fn error_row<T: Float>(row: &[&str]) {
    let input: Vec<_> = row[2].split(';').collect();
    let n = input[0].parse().unwrap();
    let mut l = numbers::<T>(input[1]);
    let mut v = numbers::<T>(input[2]);
    let mut out = vec![T::NAN; input[3].parse().unwrap()];
    let before = (bits(&l), bits(&v));
    let errors = match row[4] {
        "inverse" => vec![cholesky_inverse(&l, n, &mut out)],
        "update" => vec![cholesky_rank1_update(&mut l, n, &mut v)],
        _ => vec![
            cholesky_logdet(&l, n).map(|_| ()),
            cholesky_inverse(&l, n, &mut out),
            cholesky_rank1_update(&mut l, n, &mut v),
        ],
    };
    for error in errors {
        assert!(matches!(error, Err(Error::InvalidInput { name, .. }) if name == row[3]));
    }
    assert_eq!(before, (bits(&l), bits(&v)));
    assert!(out.iter().all(|x| x.is_nan()));
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        if row[0] == "error" {
            error_row::<T>(&row);
            counts[1] += 1;
            continue;
        }
        let input: Vec<_> = row[2].split(';').collect();
        let n: usize = input[0].parse().unwrap();
        let l = numbers::<T>(input[1]);
        let mut v = numbers::<T>(input[2]);
        let mut got = vec![T::NAN; n * n];
        let bound =
            row[5].parse::<f64>().unwrap() * T::EPSILON.to_f64() * row[6].parse::<f64>().unwrap();
        let mut a = vec![T::ZERO; n * n];
        for (p, value) in a.iter_mut().enumerate() {
            for k in 0..=(p / n).min(p % n) {
                *value = *value + l[p / n * n + k] * l[p % n * n + k];
            }
        }
        match row[0] {
            "cholesky_logdet" => got = vec![cholesky_logdet(&l, n).unwrap()],
            "cholesky_inverse" => {
                cholesky_inverse(&l, n, &mut got).unwrap();
                for i in 0..n {
                    for j in 0..n {
                        let product: f64 = (0..n)
                            .map(|k| got[i * n + k].to_f64() * a[k * n + j].to_f64())
                            .sum();
                        assert!((product - f64::from(i == j)).abs() <= bound, "{line}");
                    }
                }
            }
            "cholesky_rank1_update" => {
                got.clone_from(&l);
                cholesky_rank1_update(&mut got, n, &mut vec![T::ZERO; n]).unwrap();
                assert_eq!(bits(&got), bits(&l));
                for (p, value) in a.iter_mut().enumerate() {
                    *value = *value + v[p / n] * v[p % n];
                }
                cholesky_factor(&mut a, n).unwrap();
                cholesky_rank1_update(&mut got, n, &mut v).unwrap();
                for i in 0..n {
                    for j in 0..=i {
                        assert!((got[i * n + j] - a[i * n + j]).abs().to_f64() <= bound);
                    }
                }
            }
            _ => panic!("unknown row {line}"),
        }
        for (g, o) in got.iter().zip(numbers::<f64>(row[3])) {
            assert!((g.to_f64() - o).abs() <= bound, "{line}: {g} versus {o}");
        }
        for (x, o) in numbers::<f64>(row[4]).iter().zip(numbers::<f64>(row[3])) {
            assert!((x - o).abs() <= 1e-2 * (1.0 + o.abs()));
        }
        counts[0] += 1;
    }
    assert_eq!(counts, [24, 10]);
}
#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/cholesky_extras.tsv"));
    replay::<f32>(include_str!("data/cholesky_extras_f32.tsv"));
    common::replay::<f64, _>("cholesky_solve", |c| {
        let (n, mut l, mut b) = c.cholesky::<f64>();
        cholesky_factor(&mut l, n)?;
        cholesky_solve(&l, n, &mut b)?;
        Ok(common::Outcome {
            values: b,
            evals: None,
        })
    });
}
