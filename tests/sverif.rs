//! Independent SVERIF probes and reproducible failures; oracle data is generated.
mod common;
use ricemath_optim_small::Float;
use ricemath_optim_small::covariance::correlation;
#[test]
fn fresh_oracle_both_types() {
    verify::<f64>();
    verify::<f32>();
}
fn verify<T: Float>() {
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[1]
            != if T::MANTISSA_DIGITS == 53 {
                "f64"
            } else {
                "f32"
            }
        {
            continue;
        }
        let number = |i: usize| c[i].parse::<f64>().unwrap();
        let (p, q) = (T::from_f64(number(2)), T::from_f64(number(3)));
        let actual = run(c[0], p, q).to_f64();
        let (oracle, bound) = (number(4), number(6));
        assert!((actual - oracle).abs() <= bound, "{line}: got {actual}");
        if c[5] != "-" {
            let cross = number(5);
            assert!(
                (actual - cross).abs() <= bound + (cross - oracle).abs(),
                "{line}"
            );
        }
    }
}
fn run<T: Float>(name: &str, p: T, q: T) -> T {
    use ricemath_optim_small::covariance::*;
    use ricemath_optim_small::{Options, bracket_min, brent_min, golden};
    use ricemath_optim_small::{diff::*, linalg::*, lm::*, nelder_mead::*, powell::*};
    let mut options = Options::default();
    let tol = T::from_f64(if T::MANTISSA_DIGITS == 53 { 1e-7 } else { 1e-4 });
    options.xtol_abs = tol;
    options.xtol_rel = tol;
    let objective = |x: T| (x - p) * (x - p);
    let vector = |x: &[T]| objective(x[0]);
    let residual = |x: &[T], r: &mut [T]| r.fill(x[0] - p);
    let jac = |_: &[T], j: &mut [T]| j.fill(T::ONE);
    let mut x = [q];
    let mut out = [T::ZERO; 4];
    let mut work = [T::ZERO; 64];
    match name {
        "golden" => {
            golden(objective, p - T::TWO, p + T::TWO, &options)
                .unwrap()
                .x
        }
        "brent_min" => {
            brent_min(objective, p - T::TWO, p + T::TWO, &options)
                .unwrap()
                .x
        }
        "bracket_min" => {
            let b = bracket_min(objective, p - T::TWO, p - T::ONE, &options).unwrap();
            assert!((b.a < b.b && b.b < b.c) || (b.c < b.b && b.b < b.a));
            assert!(b.fb <= b.fa && b.fb <= b.fc);
            assert_eq!(b.fb, objective(b.b));
            T::ZERO
        }
        "gradient_fd" => {
            gradient_fd(|v| v[0] * v[0], &mut [p], &mut out).unwrap();
            out[0]
        }
        "gradient_richardson" => {
            gradient_richardson(|v| v[0] * v[0], &mut [p], &mut out).unwrap();
            out[0]
        }
        "derivative_richardson" => derivative_richardson(|v| v * v, p).unwrap().0,
        "jacobian_fd" => {
            jacobian_fd(
                |v, r| r[0] = v[0] * v[0],
                &mut [p],
                &[p * p],
                &mut out,
                &mut work,
            )
            .unwrap();
            out[0]
        }
        "hessian_fd" => {
            hessian_fd(|v| v[0] * v[0], &mut [p], &mut out).unwrap();
            out[0]
        }
        "cholesky_factor" => {
            out[0] = p;
            cholesky_factor(&mut out, 1).unwrap();
            out[0]
        }
        "cholesky_solve" => {
            out[0] = q;
            cholesky_solve(&[p], 1, &mut out).unwrap();
            out[0]
        }
        "cholesky_logdet" => cholesky_logdet(&[p], 1).unwrap(),
        "cholesky_inverse" => {
            cholesky_inverse(&[p], 1, &mut out).unwrap();
            out[0]
        }
        "cholesky_rank1_update" => {
            out[0] = p;
            cholesky_rank1_update(&mut out, 1, &mut [q]).unwrap();
            out[0]
        }
        "covariance" => {
            covariance(&[p; 3], 3, 1, q, &mut out, &mut work).unwrap();
            out[0]
        }
        "covariance_unscaled" => {
            covariance_unscaled(&[p; 3], 3, 1, &mut out, &mut work).unwrap();
            out[0]
        }
        "standard_errors" => {
            standard_errors(&[p], 1, &mut out).unwrap();
            out[0]
        }
        "correlation" => {
            correlation(&[p], 1, &mut out).unwrap();
            out[0]
        }
        "nelder_mead" => {
            nelder_mead(vector, &mut x, &options, &mut work).unwrap();
            x[0]
        }
        "powell" => {
            powell(vector, &mut x, &options, &mut work).unwrap();
            x[0]
        }
        "nelder_mead_bounded" => {
            nelder_mead_bounded(
                vector,
                &mut x,
                &[p - T::ONE],
                &[p + T::ONE],
                &options,
                &mut work,
            )
            .unwrap();
            x[0]
        }
        "powell_bounded" => {
            powell_bounded(
                vector,
                &mut x,
                &[p - T::ONE],
                &[p + T::ONE],
                &options,
                &mut work,
            )
            .unwrap();
            x[0]
        }
        "levenberg_marquardt" => {
            levenberg_marquardt(residual, jac, &mut x, 3, &options, &mut work).unwrap();
            x[0]
        }
        "levenberg_marquardt_fd" => {
            levenberg_marquardt_fd(residual, &mut x, 3, &options, &mut work).unwrap();
            x[0]
        }
        "levenberg_marquardt_weighted" => {
            levenberg_marquardt_weighted(
                residual,
                jac,
                &[p, q, T::ONE],
                &mut x,
                3,
                &options,
                &mut work,
            )
            .unwrap();
            x[0]
        }
        "levenberg_marquardt_robust" => {
            for loss in [
                Loss::Linear,
                Loss::SoftL1,
                Loss::Huber,
                Loss::Cauchy,
                Loss::Arctan,
            ] {
                x[0] = q;
                levenberg_marquardt_robust(
                    residual,
                    jac,
                    loss,
                    T::ONE,
                    &mut x,
                    3,
                    &options,
                    &mut work,
                )
                .unwrap();
                assert!((x[0] - p).abs() <= T::TWO * tol * (T::ONE + p));
            }
            x[0]
        }
        _ => {
            let n = (p.to_f64() * 4.0).floor();
            let n: usize = format!("{n:.0}").parse::<usize>().unwrap() + 1;
            let length = match name {
                "nelder_mead_work_len" => nelder_mead_work_len(n),
                "powell_work_len" => powell_work_len(n),
                "lm_work_len" => lm_work_len(3, n),
                "lm_robust_work_len" => lm_robust_work_len(3, n),
                _ => panic!("unknown function {name}"),
            };
            T::from_len(length)
        }
    }
}
#[test]
#[ignore = "SVERIF F1: correlation overflows for finite large diagonal products"]
fn sverif_f1_correlation_large_diagonals() {
    let mut out = [0.0; 4];
    correlation(&[1e200_f64, 5e199, 5e199, 1e200], 2, &mut out).unwrap();
    assert!((out[1] - 0.5).abs() <= 8.0 * f64::EPSILON, "{out:?}");
}
#[test]
fn fixture_route_guard() {
    common::replay::<f64, _>("cholesky_solve", |c| {
        let (n, mut a, mut b) = c.cholesky();
        ricemath_optim_small::cholesky_factor(&mut a, n)?;
        ricemath_optim_small::cholesky_solve(&a, n, &mut b)?;
        Ok(common::Outcome {
            values: b,
            evals: None,
        })
    });
}
