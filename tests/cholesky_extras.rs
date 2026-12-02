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
fn error_row<T: Float>(case: &str) {
    let mut l = vec![T::ONE];
    let mut v = vec![T::ONE];
    let mut out = vec![T::NAN];
    let n = match case {
        "n" => 0,
        "overflow" => usize::MAX,
        _ => 1,
    };
    match case {
        "l" => l.clear(),
        "pivot_zero" => l[0] = T::ZERO,
        "pivot_negative" => l[0] = -T::ONE,
        "pivot_nan" => l[0] = T::NAN,
        "out" => out.clear(),
        "v" => v.clear(),
        "v_nan" => v[0] = T::NAN,
        "v_inf" => v[0] = T::INFINITY,
        _ => (),
    }
    let before: Vec<_> = l.iter().map(|x| x.to_f64().to_bits()).collect();
    let want = if case.starts_with("v") {
        "v"
    } else if case == "out" {
        "out"
    } else if case == "n" {
        "n"
    } else {
        "l"
    };
    let mut errors = Vec::new();
    if want != "v" && want != "out" {
        errors.push(cholesky_logdet(&l, n).map(|_| ()));
    }
    if want != "v" {
        errors.push(cholesky_inverse(&l, n, &mut out));
    }
    if want != "out" {
        errors.push(cholesky_rank1_update(&mut l, n, &mut v));
    }
    for error in errors {
        assert!(matches!(error, Err(Error::InvalidInput { name, .. }) if name == want));
    }
    assert_eq!(
        before,
        l.iter().map(|x| x.to_f64().to_bits()).collect::<Vec<_>>()
    );
    assert!(out.iter().all(|x| x.is_nan()));
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        if row[0] == "error" {
            error_row::<T>(row[1]);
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
        for i in 0..n {
            for j in 0..n {
                for k in 0..=i.min(j) {
                    a[i * n + j] = a[i * n + j] + l[i * n + k] * l[j * n + k];
                }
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
                assert_eq!(
                    got.iter().map(|x| x.to_f64().to_bits()).collect::<Vec<_>>(),
                    l.iter().map(|x| x.to_f64().to_bits()).collect::<Vec<_>>()
                );
                for i in 0..n {
                    for j in 0..n {
                        a[i * n + j] = a[i * n + j] + v[i] * v[j];
                    }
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
