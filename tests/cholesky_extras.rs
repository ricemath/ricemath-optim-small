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
/// Returns `false` when the row's size does not fit into `usize` on this system
/// (the row is "not possible on this system"); `true` when the row ran.
fn error_row<T: Float>(row: &[&str]) -> bool {
    let input: Vec<_> = row[2].split(';').collect();
    // The size is read as u64, so that a size above 32 bits is not a parse error on 32-bit systems.
    let Ok(n) = usize::try_from(input[0].parse::<u64>().unwrap()) else {
        return false;
    };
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
    true
}
/// Replays the rows and returns how many ran on this pointer width.
fn replay<T: Float>(data: &str) -> usize {
    let mut ran = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        if row[0] == "error" {
            ran += usize::from(error_row::<T>(&row));
            continue;
        }
        ran += 1;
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
                for p in 0..n * n {
                    let product: f64 = (0..n)
                        .map(|k| got[p / n * n + k].to_f64() * a[k * n + p % n].to_f64())
                        .sum();
                    assert!(
                        (product - f64::from(p / n == p % n)).abs() <= bound,
                        "{line}"
                    );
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
                for p in (0..n * n).filter(|p| p % n <= p / n) {
                    assert!((got[p] - a[p]).abs().to_f64() <= bound);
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
    }
    assert_eq!(data.lines().count(), 33);
    ran
}
#[test]
fn replay_both_precisions() {
    // 31 data rows; the row with size u64::MAX is "not possible" where usize is 32 bits.
    let expected = if usize::BITS == 64 { 31 } else { 30 };
    assert_eq!(
        replay::<f64>(include_str!("data/cholesky_extras.tsv")),
        expected
    );
    assert_eq!(
        replay::<f32>(include_str!("data/cholesky_extras_f32.tsv")),
        expected
    );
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
