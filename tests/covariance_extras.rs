//! Oracle replay and properties for unscaled covariance, standard errors and correlation.
use ricemath_optim_small::covariance::{
    correlation, covariance, covariance_unscaled, standard_errors,
};
use ricemath_optim_small::{Error, Float};
fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}
fn vec_of<T: Float>(s: &[f64]) -> Vec<T> {
    s.iter().map(|&v| T::from_f64(v)).collect()
}
fn name_of<T: Float>(r: Result<(), Error<T>>) -> &'static str {
    match r.unwrap_err() {
        Error::InvalidInput { name, .. } => name,
        Error::NotPositiveDefinite { .. } => "npd",
        other => panic!("unexpected error {other}"),
    }
}
fn error_row<T: Float>(case: &str) {
    let one = [T::ONE; 4];
    let mut out = [T::NAN; 4];
    let mut work = [T::NAN; 6];
    let nan_cov = [T::ONE, T::ZERO, T::ZERO, -T::ONE];
    let got = match case {
        "unscaled_n0" => name_of(covariance_unscaled(&one, 4, 0, &mut out, &mut work)),
        "unscaled_m_lt_n" => name_of(covariance_unscaled(&one, 1, 2, &mut out, &mut work)),
        "unscaled_short_jac" => name_of(covariance_unscaled(&one[..3], 4, 1, &mut out, &mut work)),
        "unscaled_short_cov" => name_of(covariance_unscaled(&one, 2, 2, &mut out[..3], &mut work)),
        "unscaled_short_work" => name_of(covariance_unscaled(&one, 2, 2, &mut out, &mut work[..5])),
        "unscaled_singular" => name_of(covariance_unscaled(
            &[T::ZERO; 2],
            2,
            1,
            &mut out,
            &mut work,
        )),
        "se_negative" => name_of(standard_errors(&nan_cov, 2, &mut out)),
        "se_nan" => name_of(standard_errors(&[T::NAN], 1, &mut out)),
        "se_short_cov" => name_of(standard_errors(&one[..3], 2, &mut out)),
        "se_short_se" => name_of(standard_errors(&one, 2, &mut out[..1])),
        "corr_zero_diag" => name_of(correlation(
            &[T::ONE, T::ZERO, T::ZERO, T::ZERO],
            2,
            &mut out,
        )),
        "corr_short_corr" => name_of(correlation(&one, 2, &mut out[..3])),
        _ => panic!("unknown error row {case}"),
    };
    let want = match case {
        "unscaled_n0" => "n",
        "unscaled_m_lt_n" => "m",
        "unscaled_short_jac" => "jac",
        "unscaled_short_work" => "work",
        "unscaled_singular" => "npd",
        "se_short_se" => "se",
        "corr_short_corr" => "corr",
        _ => "cov",
    };
    assert_eq!(got, want, "{case}");
    assert!(out.iter().all(|v| v.is_nan()), "{case}: output changed");
}
fn route_p<T: Float>(got: &[T], dims: (usize, usize), jac: &[T], kb: (f64, f64), line: &str) {
    let (m, n) = dims;
    let bound = kb.0 * T::EPSILON.to_f64() * kb.1;
    // Route P: s^2 times the unscaled matrix is the scaled covariance.
    if m > n {
        let cost = T::from_f64(0.75) * T::from_len(m - n);
        let mut scaled = vec![T::NAN; n * n];
        let mut work = vec![T::NAN; n * n + n];
        covariance(jac, m, n, cost, &mut scaled, &mut work).unwrap();
        for (s, u) in scaled.iter().zip(got) {
            assert!((s.to_f64() - 1.5 * u.to_f64()).abs() <= bound, "{line}");
        }
    }
    for i in 0..n {
        for j in 0..n {
            let (a, b) = (got[i * n + j].to_f64(), got[j * n + i].to_f64());
            assert!((a - b).abs() <= bound, "{line}");
        }
    }
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 4];
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 7);
        if row[0] == "error" {
            error_row::<T>(row[1]);
            counts[3] += 1;
            continue;
        }
        let (o, k, scale) = (
            numbers(row[4]),
            row[5].parse::<f64>().unwrap(),
            numbers(row[6]),
        );
        let parts: Vec<_> = row[2].split(';').collect();
        let (n, mut got, jac) = if row[0] == "covariance_unscaled" {
            let n: usize = parts[1].parse().unwrap();
            let m: usize = parts[0].parse().unwrap();
            let jac: Vec<T> = vec_of(&numbers(parts[2]));
            let mut cov = vec![T::NAN; n * n];
            let mut work = vec![T::NAN; n * n + n];
            covariance_unscaled(&jac, m, n, &mut cov, &mut work).unwrap();
            counts[0] += 1;
            (n, cov, Some((m, jac)))
        } else {
            let n: usize = parts[0].parse().unwrap();
            let cov: Vec<T> = vec_of(&numbers(parts[1]));
            let mut out = vec![T::NAN; n * n];
            if row[0] == "standard_errors" {
                standard_errors(&cov, n, &mut out).unwrap();
                counts[1] += 1;
            } else {
                assert_eq!(row[0], "correlation");
                correlation(&cov, n, &mut out).unwrap();
                counts[2] += 1;
                for i in 0..n {
                    assert_eq!(out[i * n + i].to_f64(), 1.0);
                    for j in 0..n {
                        assert_eq!(out[i * n + j].to_f64(), out[j * n + i].to_f64());
                        assert!(out[i * n + j].abs().to_f64() <= 1.0 + 1e-6);
                    }
                }
            }
            (n, out, None)
        };
        let want = o.len();
        if row[0] == "standard_errors" {
            got.truncate(n);
        }
        assert_eq!(got.len(), want, "{line}");
        for (idx, (g, ov)) in got.iter().zip(&o).enumerate() {
            let sc = scale.get(idx).copied().unwrap_or(scale[0]);
            let bound = k * T::EPSILON.to_f64() * sc;
            assert!((g.to_f64() - ov).abs() <= bound, "{line}: {idx} {g}");
        }
        if let Some((m, jac)) = jac {
            route_p(&got, (m, n), &jac, (k, scale[0]), line);
        }
    }
    assert_eq!(counts, [10, 10, 10, 12]);
}
#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/covariance_extras.tsv"));
    replay::<f32>(include_str!("data/covariance_extras_f32.tsv"));
}

fn correlation_scale_properties<T: Float>() {
    let smallest = T::MIN_POSITIVE * T::EPSILON;
    for (a, b, c) in [
        (T::MAX, T::MAX, T::MAX * T::HALF),
        (T::MIN_POSITIVE, T::MIN_POSITIVE, T::MIN_POSITIVE * T::HALF),
        (smallest * T::TWO, smallest * T::TWO, smallest),
        (T::MAX, smallest, T::MAX.sqrt() * smallest.sqrt() * T::HALF),
    ] {
        for sign in [T::ONE, -T::ONE] {
            let mut out = [T::NAN; 5];
            correlation(&[a, sign * c, sign * c, b], 2, &mut out).unwrap();
            assert_eq!(out[0], T::ONE);
            assert_eq!(out[3], T::ONE);
            assert_eq!(out[1], out[2]);
            assert!((out[1] - sign * T::HALF).abs() <= T::from_f64(8.0) * T::EPSILON);
            assert!(out[4].is_nan());
        }
    }
}

#[test]
fn correlation_extreme_and_mixed_scale_properties() {
    correlation_scale_properties::<f64>();
    correlation_scale_properties::<f32>();
}

fn correlation_invalid_diagonals<T: Float>() {
    for d in [
        T::ZERO,
        -T::ZERO,
        -T::ONE,
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ] {
        for cov in [[d, T::ZERO, T::ZERO, T::ONE], [T::ONE, T::ZERO, T::ZERO, d]] {
            let mut out = [T::NAN; 5];
            assert_eq!(name_of(correlation(&cov, 2, &mut out)), "cov");
            assert!(out.iter().all(|v| v.is_nan()));
        }
    }
}

#[test]
fn correlation_rejects_invalid_diagonals_before_writing() {
    correlation_invalid_diagonals::<f64>();
    correlation_invalid_diagonals::<f32>();
}
