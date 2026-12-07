//! Independent SVERIF probes and reproducible failures; oracle data is generated.
mod common;
use ricemath_optim_small::Float;
#[test]
fn fresh_oracle_both_types() {
    check::<f64>(false);
    check::<f32>(false);
}
#[test]
fn fresh_table_guard() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let head = text.lines().next().unwrap();
    assert!(
        head.contains("mpmath 1.4.1")
            && head.contains("scipy 1.18.1")
            && head.contains("numpy 2.5.5")
    );
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    assert!(rows.iter().all(|c| c.len() == 7));
    for group in [
        "golden",
        "brent_min",
        "bracket_min",
        "gradient_fd",
        "gradient_richardson",
        "derivative_richardson",
        "jacobian_fd",
        "hessian_fd",
        "cholesky_factor",
        "cholesky_solve",
        "cholesky_logdet",
        "cholesky_inverse",
        "cholesky_rank1_update",
        "covariance",
        "covariance_unscaled",
        "standard_errors",
        "correlation",
        "nelder_mead",
        "powell",
        "nelder_mead_bounded",
        "powell_bounded",
        "levenberg_marquardt",
        "levenberg_marquardt_fd",
        "levenberg_marquardt_weighted",
        "levenberg_marquardt_robust",
        "nelder_mead_work_len",
        "powell_work_len",
        "lm_work_len",
        "lm_robust_work_len",
    ] {
        for precision in ["f64", "f32"] {
            assert!(
                rows.iter().any(|c| c[0] == group && c[1] == precision),
                "missing function group {group} {precision}"
            );
        }
    }
}
fn check<T: Float>(extreme: bool) {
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
        if (c[0] == "correlation_extreme") != extreme {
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
macro_rules! first {
    ($a:ident; $call:expr) => {{
        $call.unwrap();
        $a[0]
    }};
}
fn run<T: Float>(name: &str, p: T, q: T) -> T {
    use ricemath_optim_small::diff::*;
    use ricemath_optim_small::{bracket_min, brent_min, golden};
    let options = options::<T>();
    let f = |x: T| (x - p) * (x - p);
    let mut out = [p; 4];
    if let Some(function) = name.strip_prefix("boundary_") {
        return boundary(function, p, q);
    }
    if let Some(function) = name.strip_prefix("coupled_") {
        let index = q.to_f64().to_string().parse::<usize>().unwrap();
        return coupled(function, p)[index];
    }
    match name {
        "golden" => golden(f, p - T::TWO, p + T::TWO, &options).unwrap().x,
        "brent_min" => brent_min(f, p - T::TWO, p + T::TWO, &options).unwrap().x,
        "bracket_min" => {
            let b = bracket_min(f, p - T::TWO, p - T::ONE, &options).unwrap();
            assert!((b.a < b.b && b.b < b.c) || (b.c < b.b && b.b < b.a));
            assert!(b.fb <= b.fa && b.fb <= b.fc);
            assert_eq!(b.fb, f(b.b));
            T::ZERO
        }
        "gradient_fd" => first!(out; gradient_fd(|v|v[0]*v[0],&mut [p],&mut out)),
        "gradient_richardson" => first!(out; gradient_richardson(|v|v[0]*v[0],&mut [p],&mut out)),
        "derivative_richardson" => derivative_richardson(|v| v * v, p).unwrap().0,
        "jacobian_fd" => {
            first!(out; jacobian_fd(|v,r|r[0]=v[0]*v[0],&mut [p],&[p*p],&mut out,&mut [T::ZERO]))
        }
        "hessian_fd" => first!(out; hessian_fd(|v|v[0]*v[0],&mut [p],&mut out)),
        _ => matrix_or_fit(name, p, q),
    }
}
fn options<T: Float>() -> ricemath_optim_small::Options<T> {
    let mut o = ricemath_optim_small::Options::default();
    o.xtol_abs = T::from_f64(if T::MANTISSA_DIGITS == 53 { 1e-7 } else { 1e-4 });
    o.xtol_rel = o.xtol_abs;
    o
}
fn matrix_or_fit<T: Float>(name: &str, p: T, q: T) -> T {
    use ricemath_optim_small::{covariance::*, linalg::*};
    let mut out = [p; 4];
    let mut work = [T::ZERO; 2];
    match name {
        "cholesky_factor" => first!(out; cholesky_factor(&mut out,1)),
        "cholesky_solve" => {
            out[0] = q;
            first!(out; cholesky_solve(&[p],1,&mut out))
        }
        "cholesky_logdet" => cholesky_logdet(&[p], 1).unwrap(),
        "cholesky_inverse" => first!(out; cholesky_inverse(&[p],1,&mut out)),
        "cholesky_rank1_update" => first!(out; cholesky_rank1_update(&mut out,1,&mut [q])),
        "covariance" => first!(out; covariance(&[p;3],3,1,q,&mut out,&mut work)),
        "covariance_unscaled" => first!(out; covariance_unscaled(&[p;3],3,1,&mut out,&mut work)),
        "standard_errors" => first!(out; standard_errors(&[p],1,&mut out)),
        "correlation_extreme" => {
            correlation(&[p, q, q, p], 2, &mut out).unwrap();
            out[1]
        }
        "correlation" => first!(out; correlation(&[p],1,&mut out)),
        _ => fit(name, p, q),
    }
}
fn fit<T: Float>(name: &str, p: T, q: T) -> T {
    use ricemath_optim_small::{lm::*, nelder_mead::*, powell::*};
    let o = options::<T>();
    let mut x = [q];
    let mut w = [T::ZERO; 64];
    let f = |v: &[T]| (v[0] - p) * (v[0] - p);
    let r = |v: &[T], r: &mut [T]| r.fill(v[0] - p);
    let j = |_: &[T], j: &mut [T]| j.fill(T::ONE);
    let (lo, hi) = ([p - T::ONE], [p + T::ONE]);
    match name {
        "nelder_mead" => first!(x; nelder_mead(f,&mut x,&o,&mut w)),
        "powell" => first!(x; powell(f,&mut x,&o,&mut w)),
        "nelder_mead_bounded" => first!(x; nelder_mead_bounded(f,&mut x,&lo,&hi,&o,&mut w)),
        "powell_bounded" => first!(x; powell_bounded(f,&mut x,&lo,&hi,&o,&mut w)),
        "levenberg_marquardt" => first!(x; levenberg_marquardt(r,j,&mut x,3,&o,&mut w)),
        "levenberg_marquardt_fd" => first!(x; levenberg_marquardt_fd(r,&mut x,3,&o,&mut w)),
        "levenberg_marquardt_weighted" => {
            first!(x; levenberg_marquardt_weighted(r,j,&[p,q,T::ONE],&mut x,3,&o,&mut w))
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
                first!(x; levenberg_marquardt_robust(r,j,loss,T::ONE,&mut x,3,&o,&mut w));
                assert!((x[0] - p).abs() <= T::TWO * o.xtol_abs * (T::ONE + p));
            }
            x[0]
        }
        _ => {
            let n = format!("{:.0}", (p.to_f64() * 4.0).floor())
                .parse::<usize>()
                .unwrap()
                + 1;
            T::from_len(match name {
                "nelder_mead_work_len" => nelder_mead_work_len(n),
                "powell_work_len" => powell_work_len(n),
                "lm_work_len" => lm_work_len(3, n),
                "lm_robust_work_len" => lm_robust_work_len(3, n),
                _ => panic!("unknown function {name}"),
            })
        }
    }
}
#[test]
fn sverif_f1_correlation_large_diagonals() {
    check::<f64>(true);
}
#[test]
fn sverif_f1_correlation_f32() {
    check::<f32>(true);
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

#[test]
fn fresh_boundary_groups_present() {
    let table = include_str!("sverif/generated/fresh_points.tsv");
    for group in [
        "boundary_gradient_fd",
        "boundary_gradient_richardson",
        "boundary_derivative_richardson",
        "boundary_jacobian_fd",
        "boundary_hessian_fd",
        "coupled_gradient_fd",
        "coupled_gradient_richardson",
        "coupled_jacobian_fd",
        "coupled_hessian_fd",
        "coupled_factor",
        "coupled_solve",
        "coupled_inverse",
        "coupled_update",
        "coupled_logdet",
        "coupled_covariance",
        "coupled_unscaled",
        "coupled_errors",
        "coupled_correlation",
    ] {
        for precision in ["f64", "f32"] {
            assert!(
                table
                    .lines()
                    .any(|line| line.starts_with(&format!("{group}\t{precision}\t"))),
                "missing fresh group {group} {precision}"
            );
        }
    }
}

fn boundary<T: Float>(name: &str, p: T, q: T) -> T {
    use ricemath_optim_small::diff::*;
    let mut x = [p];
    let mut out = [T::ZERO];
    let f = |v: &[T]| q * v[0];
    let actual = match name {
        "gradient_fd" => first!(out; gradient_fd(f, &mut x, &mut out)),
        "gradient_richardson" => first!(out; gradient_richardson(f, &mut x, &mut out)),
        "derivative_richardson" => derivative_richardson(|z| q * z, p).unwrap().0,
        "jacobian_fd" => first!(out; jacobian_fd(|v,r| r[0]=q*v[0], &mut x,
            &[q*p], &mut out, &mut [T::ZERO])),
        "hessian_fd" => first!(out; hessian_fd(f, &mut x, &mut out)),
        _ => panic!("unknown boundary function {name}"),
    };
    assert_eq!(x[0].to_f64().to_bits(), p.to_f64().to_bits());
    actual
}

fn coupled<T: Float>(name: &str, p: T) -> Vec<T> {
    use ricemath_optim_small::{covariance::*, diff::*, linalg::*};
    if name.ends_with("_fd") || name == "gradient_richardson" {
        let mut x = [p, T::from_f64(-0.421_875)];
        let saved = x;
        let mut out = [T::ZERO; 4];
        let f = |v: &[T]| T::TWO * v[0] * v[0] + v[0] * v[1] + T::from_f64(3.0) * v[1] * v[1];
        let residual = |v: &[T], r: &mut [T]| {
            r[0] = T::TWO * v[0] + v[1];
            r[1] = v[0] - T::from_f64(3.0) * v[1];
        };
        let count = match name {
            "gradient_fd" => {
                gradient_fd(f, &mut x, &mut out).unwrap();
                2
            }
            "gradient_richardson" => {
                gradient_richardson(f, &mut x, &mut out).unwrap();
                2
            }
            "hessian_fd" => {
                hessian_fd(f, &mut x, &mut out).unwrap();
                4
            }
            "jacobian_fd" => {
                let mut base = [T::ZERO; 2];
                residual(&x, &mut base);
                jacobian_fd(residual, &mut x, &base, &mut out, &mut [T::ZERO; 2]).unwrap();
                4
            }
            _ => panic!("unknown coupled derivative {name}"),
        };
        assert_eq!(x, saved);
        return out[..count].to_vec();
    }
    let a = [T::from_f64(4.0) * p, p, p, T::from_f64(3.0) * p];
    let mut l = a;
    cholesky_factor(&mut l, 2).unwrap();
    let mut out = [T::ZERO; 4];
    match name {
        "factor" => {
            l[1] = T::ZERO;
            l.to_vec()
        }
        "solve" => {
            let mut b = [T::ONE, -T::TWO];
            cholesky_solve(&l, 2, &mut b).unwrap();
            b.to_vec()
        }
        "inverse" => {
            cholesky_inverse(&l, 2, &mut out).unwrap();
            out.to_vec()
        }
        "update" => {
            let mut v = [p.sqrt() / T::TWO, -p.sqrt() / T::from_f64(4.0)];
            cholesky_rank1_update(&mut l, 2, &mut v).unwrap();
            l[1] = T::ZERO;
            l.to_vec()
        }
        "logdet" => vec![cholesky_logdet(&l, 2).unwrap()],
        "covariance" | "unscaled" => {
            let j = [p, T::TWO * p, T::TWO * p, -p, p, p];
            let mut work = [T::ZERO; 6];
            if name == "covariance" {
                covariance(&j, 3, 2, T::from_f64(0.75), &mut out, &mut work).unwrap();
            } else {
                covariance_unscaled(&j, 3, 2, &mut out, &mut work).unwrap();
            }
            out.to_vec()
        }
        "errors" => {
            standard_errors(&a, 2, &mut out).unwrap();
            out[..2].to_vec()
        }
        "correlation" => {
            correlation(&a, 2, &mut out).unwrap();
            out.to_vec()
        }
        _ => panic!("unknown coupled function {name}"),
    }
}

fn table_intact(text: &str) -> bool {
    let payload: String = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let hash = payload
        .bytes()
        .fold(14_695_981_039_346_656_037_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(1_099_511_628_211)
        });
    text.lines()
        .any(|line| line == format!("# payload-fnv1a64: {hash:016x}"))
}

#[test]
fn fresh_table_rejects_mutations() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(table_intact(text));
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let row = lines
        .iter_mut()
        .find(|line| line.starts_with("gradient_fd\t"))
        .unwrap();
    let mut columns: Vec<String> = row.split('\t').map(str::to_owned).collect();
    columns[4] = "123".into();
    *row = columns.join("\t");
    assert!(!table_intact(&lines.join("\n")));
    let missing: String = text
        .lines()
        .filter(|line| !line.starts_with("cholesky_inverse\t"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert!(!table_intact(&missing));
}
