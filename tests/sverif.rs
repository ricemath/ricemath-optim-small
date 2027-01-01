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
    assert!(table_intact(text));
    let head = text.lines().next().unwrap();
    assert!(
        ["mpmath 1.4.1", "scipy 1.18.1", "numpy 2.5.5"]
            .iter()
            .all(|version| head.contains(version))
    );
    assert!(
        text.lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .all(|line| line.split('\t').count() == 7)
    );
    require_groups(
        text,
        "golden brent_min bracket_min gradient_fd gradient_richardson derivative_richardson
        jacobian_fd hessian_fd cholesky_factor cholesky_solve cholesky_logdet
        cholesky_inverse cholesky_rank1_update covariance covariance_unscaled standard_errors
        correlation nelder_mead powell nelder_mead_bounded powell_bounded levenberg_marquardt
        levenberg_marquardt_fd levenberg_marquardt_weighted levenberg_marquardt_robust
        nelder_mead_work_len powell_work_len lm_work_len lm_robust_work_len",
    );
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
        if c[0].starts_with("trace_") {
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
    if let Some(function) = name.strip_prefix("opt_") {
        let index = q.to_f64().to_string().parse::<usize>().unwrap();
        return optimizer_sweep(function, p)[index];
    }
    if let Some(function) = name
        .strip_prefix("boundary_")
        .or_else(|| name.strip_prefix("sweep_"))
    {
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
    require_groups(
        table,
        "boundary_gradient_fd boundary_gradient_richardson boundary_derivative_richardson
        boundary_jacobian_fd boundary_hessian_fd coupled_gradient_fd
        coupled_gradient_richardson coupled_jacobian_fd coupled_hessian_fd coupled_factor
        coupled_solve coupled_inverse coupled_update coupled_logdet coupled_covariance
        coupled_unscaled coupled_errors coupled_correlation",
    );
}

fn require_groups(table: &str, groups: &str) {
    for group in groups.split_whitespace() {
        for precision in ["f64", "f32"] {
            let prefix = format!("{group}\t{precision}\t");
            assert!(
                table.lines().any(|line| line.starts_with(&prefix)),
                "missing {prefix}"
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

fn coupled<T: Float>(name: &str, p: T) -> [T; 4] {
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
        match name {
            "gradient_fd" => gradient_fd(f, &mut x, &mut out).unwrap(),
            "gradient_richardson" => gradient_richardson(f, &mut x, &mut out).unwrap(),
            "hessian_fd" => hessian_fd(f, &mut x, &mut out).unwrap(),
            "jacobian_fd" => {
                let mut base = [T::ZERO; 2];
                residual(&x, &mut base);
                jacobian_fd(residual, &mut x, &base, &mut out, &mut [T::ZERO; 2]).unwrap()
            }
            _ => panic!("unknown coupled derivative {name}"),
        };
        assert_eq!(x, saved);
        return out;
    }
    let a = [T::from_f64(4.0) * p, p, p, T::from_f64(3.0) * p];
    let mut l = a;
    cholesky_factor(&mut l, 2).unwrap();
    let mut out = [T::ZERO; 4];
    match name {
        "factor" => {
            l[1] = T::ZERO;
            out = l;
        }
        "solve" => {
            let mut b = [T::ONE, -T::TWO];
            cholesky_solve(&l, 2, &mut b).unwrap();
            out[..2].copy_from_slice(&b);
        }
        "inverse" => cholesky_inverse(&l, 2, &mut out).unwrap(),
        "update" => {
            let mut v = [p.sqrt() / T::TWO, -p.sqrt() / T::from_f64(4.0)];
            cholesky_rank1_update(&mut l, 2, &mut v).unwrap();
            l[1] = T::ZERO;
            out = l;
        }
        "logdet" => out[0] = cholesky_logdet(&l, 2).unwrap(),
        "covariance" | "unscaled" => {
            let j = [p, T::TWO * p, T::TWO * p, -p, p, p];
            let mut work = [T::ZERO; 6];
            if name == "covariance" {
                covariance(&j, 3, 2, T::from_f64(0.75), &mut out, &mut work).unwrap();
            } else {
                covariance_unscaled(&j, 3, 2, &mut out, &mut work).unwrap();
            }
        }
        "errors" => standard_errors(&a, 2, &mut out).unwrap(),
        "correlation" => correlation(&a, 2, &mut out).unwrap(),
        _ => panic!("unknown coupled function {name}"),
    }
    out
}

fn table_intact(text: &str) -> bool {
    let hash = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(|line| line.bytes().chain(core::iter::once(b'\n')))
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
    let row = text
        .lines()
        .find(|line| line.starts_with("gradient_fd\t"))
        .unwrap();
    let mut columns: Vec<&str> = row.split('\t').collect();
    columns[4] = "123";
    assert!(!table_intact(&text.replacen(row, &columns.join("\t"), 1)));
    let missing: String = text
        .lines()
        .filter(|line| !line.starts_with("cholesky_inverse\t"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert!(!table_intact(&missing));
}

const SWEEP_GROUPS: &str = "opt_golden opt_brent_min opt_bracket_min
    opt_nelder_mead opt_powell opt_nelder_mead_bounded opt_powell_bounded
    opt_lm opt_lm_fd opt_lm_weighted opt_lm_linear opt_lm_soft_l1
    opt_lm_huber opt_lm_cauchy opt_lm_arctan";

fn optimizer_sweep<T: Float>(name: &str, regime: T) -> [T; 3] {
    use ricemath_optim_small::{lm::*, nelder_mead::*, powell::*};
    let c = |v| T::from_f64(v);
    let center = c(0.371_093_75) + regime * c(0.218_75);
    let o = options::<T>();
    if matches!(name, "golden" | "brent_min" | "bracket_min") {
        return scalar_sweep(name, regime);
    }
    let a = [
        [T::ONE, T::TWO],
        [T::TWO, -T::ONE],
        [T::ONE, -T::ONE],
        [T::ONE, T::ONE],
    ];
    let noise = [c(0.125), c(-0.1875), c(0.25), c(1.5)];
    let residual = |x: &[T], r: &mut [T]| {
        for ((r, row), e) in r.iter_mut().zip(a).zip(noise) {
            *r = row[0] * (x[0] - center) + row[1] * (x[1] + c(0.421_875)) - e;
        }
    };
    let jac = |_: &[T], j: &mut [T]| {
        for (out, row) in j.chunks_exact_mut(2).zip(a) {
            out.copy_from_slice(&row);
        }
    };
    let side = if regime == T::ONE { T::ONE } else { -T::ONE };
    let (near, far) = (center + side * c(0.5), center + side * T::TWO);
    let (lo, hi) = ([near.min(far), c(-3.0)], [near.max(far), c(3.0)]);
    let mut x = [center + side * c(1.25), c(0.75)];
    let bounded = name.ends_with("bounded");
    let f = |v: &[T]| {
        if bounded {
            assert!(
                v.iter()
                    .zip(lo)
                    .zip(hi)
                    .all(|((&v, l), h)| v >= l && v <= h)
            );
        }
        let mut r = [T::ZERO; 4];
        residual(v, &mut r);
        r.iter().fold(T::ZERO, |s, &r| s + r * r) / T::TWO
    };
    let mut w = [T::ZERO; 128];
    let weight = c(16.0_f64.powf(regime.to_f64() - 1.0));
    let weights = [weight, T::TWO * weight, c(0.5) * weight, weight];
    let result = match name {
        "nelder_mead" => nelder_mead(f, &mut x, &o, &mut w),
        "powell" => powell(f, &mut x, &o, &mut w),
        "nelder_mead_bounded" => nelder_mead_bounded(f, &mut x, &lo, &hi, &o, &mut w),
        "powell_bounded" => powell_bounded(f, &mut x, &lo, &hi, &o, &mut w),
        "lm" => levenberg_marquardt(residual, jac, &mut x, 4, &o, &mut w),
        "lm_fd" => levenberg_marquardt_fd(residual, &mut x, 4, &o, &mut w),
        "lm_weighted" => {
            levenberg_marquardt_weighted(residual, jac, &weights, &mut x, 4, &o, &mut w)
        }
        _ => {
            let (_, loss) = [
                ("lm_linear", Loss::Linear),
                ("lm_soft_l1", Loss::SoftL1),
                ("lm_huber", Loss::Huber),
                ("lm_cauchy", Loss::Cauchy),
                ("lm_arctan", Loss::Arctan),
            ]
            .into_iter()
            .find(|(known, _)| *known == name)
            .expect("known optimizer");
            let scale = c(0.5) + regime * c(0.75);
            levenberg_marquardt_robust(residual, jac, loss, scale, &mut x, 4, &o, &mut w)
        }
    }
    .unwrap();
    assert!(result.value.is_finite() && result.value > T::ZERO);
    [x[0], x[1], result.value]
}

fn scalar_sweep<T: Float>(name: &str, regime: T) -> [T; 3] {
    use ricemath_optim_small::{bracket_min, brent_min, golden};
    let c = |v| T::from_f64(v);
    let center = c(0.371_093_75) + regime * c(0.218_75);
    let o = options::<T>();
    let f = |x: T| {
        let d = x - center;
        if regime == T::TWO && name != "bracket_min" {
            c(16.0) + d
        } else if regime == T::ONE {
            c(3.0) + d * d + d * d * d * d / c(8.0)
        } else {
            d * d + regime * c(8.0)
        }
    };
    if name == "bracket_min" {
        let (a, b) = if regime == T::ONE {
            (center - c(0.75), center - c(1.75))
        } else {
            (center - c(1.75), center - c(0.75))
        };
        let b = bracket_min(f, a, b, &o).unwrap();
        assert!((b.a < b.b && b.b < b.c) || (b.c < b.b && b.b < b.a));
        assert!(b.fb <= b.fa && b.fb <= b.fc);
        assert_eq!([b.fa, b.fb, b.fc], [f(b.a), f(b.b), f(b.c)]);
        assert!(center >= b.a.min(b.c) && center <= b.a.max(b.c));
        return [T::ZERO; 3];
    }
    let (a, b) = if regime == T::ONE {
        (center + T::TWO, center - T::TWO)
    } else {
        (center - T::TWO, center + T::TWO)
    };
    let result = if name == "golden" {
        golden(f, a, b, &o)
    } else {
        brent_min(f, a, b, &o)
    }
    .unwrap();
    assert!(result.x >= result.bracket.0 && result.x <= result.bracket.1);
    assert_eq!(result.value, f(result.x));
    [result.x, result.value, T::ZERO]
}

fn sweep_table_complete(table: &str) -> bool {
    SWEEP_GROUPS.split_whitespace().all(|group| {
        let outputs = match group {
            "opt_bracket_min" => 1,
            "opt_golden" | "opt_brent_min" => 2,
            _ => 3,
        };
        // Both types, three regimes, every output component, each exactly once.
        (0..6 * outputs).all(|i| {
            let (precision, regime) = (["f64", "f32"][i % 2], i / 2 % 3);
            let prefix = format!("{group}\t{precision}\t{regime}\t{}\t", i / 6);
            table.lines().filter(|l| l.starts_with(&prefix)).count() == 1
        })
    })
}

#[test]
fn fresh_optimizer_table_rejects_mutations() {
    let table = include_str!("sverif/generated/fresh_points.tsv");
    assert!(table_intact(table) && sweep_table_complete(table));
    for group in SWEEP_GROUPS.split_whitespace() {
        let prefix = format!("{group}\t");
        let row = table
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap();
        let mut columns: Vec<_> = row.split('\t').collect();
        columns[4] = "123";
        assert!(!table_intact(&table.replacen(row, &columns.join("\t"), 1)));
        let missing = table
            .lines()
            .filter(|line| !line.starts_with(&prefix))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        assert!(!sweep_table_complete(&missing));
        assert!(!sweep_table_complete(&table.replacen(row, "", 1)));
    }
}

#[test]
fn fresh_weight_rescaling_both_types() {
    weight_rescaling::<f64>();
    weight_rescaling::<f32>();
}

fn weight_rescaling<T: Float>() {
    let base = optimizer_sweep("lm_weighted", T::ONE);
    let tolerance = T::from_f64(32.0) * (options::<T>().xtol_abs + T::EPSILON.sqrt());
    for (regime, scale) in [(T::ZERO, 0.0625), (T::TWO, 16.0)] {
        let fit = optimizer_sweep("lm_weighted", regime);
        let translated = fit[0] - (regime - T::ONE) * T::from_f64(0.218_75);
        assert!((translated - base[0]).abs() <= tolerance);
        assert!((fit[1] - base[1]).abs() <= tolerance);
        assert!((fit[2] / T::from_f64(scale) - base[2]).abs() <= tolerance);
    }
}

#[test]
fn sweep_rows_present_and_pass_in_both_types() {
    let table = include_str!("sverif/generated/fresh_points.tsv");
    require_groups(
        table,
        "sweep_gradient_fd sweep_gradient_richardson sweep_derivative_richardson
        sweep_jacobian_fd sweep_hessian_fd",
    );
    let points = table
        .lines()
        .filter(|line| line.starts_with("sweep_gradient_fd\tf64\t"))
        .count();
    assert!(points >= 16, "sweep too small: {points}");
}

#[test]
fn external_crate_cannot_implement_float() {
    let root = env!("CARGO_MANIFEST_DIR");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("sealing_probe");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    // The shared number crate: the folder of RICEMATH_CORE_DIR, else the checked copy of this repository, else no patch.
    let core = std::env::var("RICEMATH_CORE_DIR")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(|| {
            let copy = std::path::Path::new(root).join("vendor/generated/num-core");
            copy.is_dir().then_some(copy)
        });
    let patch = core.map_or(String::new(), |folder| {
        format!(
            "\n[patch.crates-io]\nricemath-core = {{ path = '{}' }}\n",
            folder.display()
        )
    });
    let toml = |name: &str| {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\nricemath-optim-small = {{ path = '{root}' }}\n\n[workspace]\n{patch}"
        )
    };
    let run = |name: &str, source: &str| {
        std::fs::write(dir.join("Cargo.toml"), toml(name)).unwrap();
        std::fs::write(dir.join("src/lib.rs"), source).unwrap();
        std::process::Command::new(env!("CARGO"))
            .args(["check", "--offline", "--quiet"])
            .current_dir(&dir)
            .env("CARGO_TARGET_DIR", dir.join("target"))
            .output()
            .unwrap()
    };
    // Control: an external crate that only uses the trait compiles.
    let ok = run(
        "sealing_ok",
        "pub fn two<T: ricemath_optim_small::Float>() -> T { T::TWO }\n",
    );
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    // Probe: an external type that implements the trait must not compile.
    let bad = run(
        "sealing_bad",
        "#[derive(Clone, Copy)]\npub struct Mine;\n\
         impl ricemath_optim_small::Float for Mine {}\n",
    );
    assert!(!bad.status.success(), "external impl of Float compiled");
    let text = String::from_utf8_lossy(&bad.stderr);
    assert!(
        text.contains("Sealed") || text.contains("private"),
        "{text}"
    );
}

// ---- Special-value matrix: every floating input position of every public function. ----
mod special_matrix {
    use ricemath_optim_small::lm::{
        Loss, levenberg_marquardt_robust, levenberg_marquardt_weighted, lm_robust_work_len,
    };
    use ricemath_optim_small::{
        Float, Options, bracket::bracket_min, brent::brent_min, cholesky_factor, cholesky_solve,
        covariance, covariance::correlation, covariance::covariance_unscaled,
        covariance::standard_errors, diff::derivative_richardson, diff::gradient_richardson,
        diff::hessian_fd, golden::golden, gradient_fd, jacobian_fd, levenberg_marquardt,
        levenberg_marquardt_fd, linalg::cholesky_inverse, linalg::cholesky_logdet,
        linalg::cholesky_rank1_update, lm_work_len, nelder_mead, nelder_mead::nelder_mead_bounded,
        nelder_mead_work_len, powell, powell::powell_bounded, powell_work_len,
    };

    fn specials<T: Float>() -> [T; 7] {
        let (subnormal, max) = if T::MANTISSA_DIGITS == 53 {
            (f64::MIN_POSITIVE / 4.0, f64::MAX)
        } else {
            (f64::from(f32::MIN_POSITIVE) / 4.0, f64::from(f32::MAX))
        };
        [
            T::ZERO,
            -T::ONE,
            T::NAN,
            T::INFINITY,
            -T::INFINITY,
            T::from_f64(subnormal),
            T::from_f64(max),
        ]
    }

    /// A vector of base values with `s` written at index `slot - first` when it falls inside.
    fn vec_with<T: Float>(base: &[f64], first: usize, slot: usize, s: T) -> Vec<T> {
        let mut v: Vec<T> = base.iter().map(|&b| T::from_f64(b)).collect();
        if let Some(e) = slot.checked_sub(first).and_then(|i| v.get_mut(i)) {
            *e = s;
        }
        v
    }
    fn one<T: Float>(base: f64, first: usize, slot: usize, s: T) -> T {
        vec_with(&[base], first, slot, s)[0]
    }
    /// Options whose five floating fields start at slot `first`.
    fn opts_at<T: Float>(first: usize, slot: usize, s: T) -> Options<T> {
        let mut o = Options::<T>::default();
        o.max_iter = 40;
        o.max_evals = 400;
        for (i, field) in [
            &mut o.xtol_abs,
            &mut o.xtol_rel,
            &mut o.ftol_abs,
            &mut o.ftol_rel,
            &mut o.gtol,
        ]
        .into_iter()
        .enumerate()
        {
            if slot == first + i {
                *field = s;
            }
        }
        o
    }
    fn xy<T: Float>(k: usize, s: T) -> Vec<T> {
        vec_with(&[1.0, 2.0], 0, k, s)
    }
    fn quad<T: Float>(x: &[T]) -> T {
        x.iter()
            .fold(T::ZERO, |a, &v| a + (v - T::ONE) * (v - T::ONE))
    }
    fn bowl<T: Float>(k: usize, at: usize, s: T) -> impl FnMut(T) -> T {
        move |x: T| {
            if k == at {
                s
            } else {
                (x - T::ONE) * (x - T::ONE)
            }
        }
    }
    fn surf<T: Float>(k: usize, at: usize, s: T) -> impl FnMut(&[T]) -> T {
        move |x: &[T]| if k == at { s } else { quad(x) }
    }

    type Probe<T> = fn(usize, T) -> bool;

    /// One matrix row: public name, floating slots, slots where a non-finite value must be
    /// rejected, and the probe returning `is_err`.
    type Row<T> = (&'static str, usize, &'static [usize], Probe<T>);

    const SQ: &[f64] = &[4.0, 1.0, 1.0, 3.0];
    const LOW: &[f64] = &[2.0, 0.0, 0.5, 1.5];
    const JAC: &[f64] = &[1.0, 0.0, 0.0, 1.0, 1.0, 1.0];

    fn lm_res<T: Float>(k: usize, at: usize, s: T) -> impl FnMut(&[T], &mut [T]) {
        move |x: &[T], r: &mut [T]| {
            for (i, out) in r.iter_mut().enumerate() {
                let t = T::from_len(i);
                *out = x[0] + t * x[1] - t;
            }
            if k == at {
                r[0] = s;
            }
        }
    }
    fn lm_jac<T: Float>(k: usize, at: usize, s: T) -> impl FnMut(&[T], &mut [T]) {
        move |_: &[T], j: &mut [T]| {
            for (i, row) in j.chunks_exact_mut(2).enumerate() {
                row[0] = T::ONE;
                row[1] = T::from_len(i);
            }
            if k == at {
                j[0] = s;
            }
        }
    }
    fn row<T: Float>(n: &'static str, c: usize, r: &'static [usize], p: Probe<T>) -> Row<T> {
        (n, c, r, p)
    }
    const SEVEN: &[usize] = &[0, 1, 2, 3, 4, 5, 6];
    const TEN: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

    fn rows<T: Float>() -> Vec<Row<T>> {
        let parts = [
            rows_scalar(),
            rows_linalg(),
            rows_simplex(),
            rows_lm(),
            rows_len(),
        ];
        parts.into_iter().flatten().collect()
    }

    fn rows_scalar<T: Float>() -> Vec<Row<T>> {
        vec![
            row("golden", 8, SEVEN, |k, s| {
                golden(
                    bowl(k, 7, s),
                    one(0.0, 0, k, s),
                    one(3.0, 1, k, s),
                    &opts_at(2, k, s),
                )
                .is_err()
            }),
            row("brent_min", 8, SEVEN, |k, s| {
                brent_min(
                    bowl(k, 7, s),
                    one(0.0, 0, k, s),
                    one(3.0, 1, k, s),
                    &opts_at(2, k, s),
                )
                .is_err()
            }),
            row("bracket_min", 8, SEVEN, |k, s| {
                bracket_min(
                    bowl(k, 7, s),
                    one(0.0, 0, k, s),
                    one(0.5, 1, k, s),
                    &opts_at(2, k, s),
                )
                .is_err()
            }),
            row("derivative_richardson", 2, &[0], |k, s| {
                derivative_richardson(|x| if k == 1 { s } else { x * x }, one(1.0, 0, k, s))
                    .is_err()
            }),
            row("gradient_fd", 3, &[0, 1], |k, s| {
                gradient_fd(surf(k, 2, s), &mut xy(k, s), &mut [T::ZERO; 2]).is_err()
            }),
            row("gradient_richardson", 3, &[0, 1], |k, s| {
                gradient_richardson(surf(k, 2, s), &mut xy(k, s), &mut [T::ZERO; 2]).is_err()
            }),
            row("hessian_fd", 3, &[0, 1], |k, s| {
                hessian_fd(surf(k, 2, s), &mut xy(k, s), &mut [T::ZERO; 4]).is_err()
            }),
            row("jacobian_fd", 5, &[0, 1], |k, s| {
                let mut x = xy(k, s);
                let r0 = vec_with::<T>(&[1.0, 2.0], 2, k, s);
                let step = |x: &[T], r: &mut [T]| {
                    r[0] = if k == 4 { s } else { x[0] };
                    r[1] = x[1];
                };
                jacobian_fd(step, &mut x, &r0, &mut [T::ZERO; 4], &mut [T::ZERO; 8]).is_err()
            }),
        ]
    }

    fn rows_linalg<T: Float>() -> Vec<Row<T>> {
        vec![
            row("cholesky_factor", 4, &[], |k, s| {
                cholesky_factor(&mut vec_with::<T>(SQ, 0, k, s), 2).is_err()
            }),
            row("cholesky_solve", 6, &[], |k, s| {
                let l = vec_with::<T>(LOW, 0, k, s);
                let mut b = vec_with::<T>(&[1.0, 2.0], 4, k, s);
                cholesky_solve(&l, 2, &mut b).is_err()
            }),
            row("cholesky_logdet", 4, &[], |k, s| {
                cholesky_logdet(&vec_with::<T>(LOW, 0, k, s), 2).is_err()
            }),
            row("cholesky_inverse", 4, &[], |k, s| {
                cholesky_inverse(&vec_with::<T>(LOW, 0, k, s), 2, &mut [T::ZERO; 4]).is_err()
            }),
            row("cholesky_rank1_update", 6, &[4, 5], |k, s| {
                let mut l = vec_with::<T>(LOW, 0, k, s);
                let mut v = vec_with::<T>(&[1.0, 2.0], 4, k, s);
                cholesky_rank1_update(&mut l, 2, &mut v).is_err()
            }),
            row("covariance", 7, &[], |k, s| {
                let jac = vec_with::<T>(JAC, 0, k, s);
                let cost = one(0.5, 6, k, s);
                covariance(&jac, 3, 2, cost, &mut [T::ZERO; 4], &mut [T::ZERO; 16]).is_err()
            }),
            row("covariance_unscaled", 6, &[], |k, s| {
                let jac = vec_with::<T>(JAC, 0, k, s);
                covariance_unscaled(&jac, 3, 2, &mut [T::ZERO; 4], &mut [T::ZERO; 16]).is_err()
            }),
            row("standard_errors", 4, &[], |k, s| {
                standard_errors(&vec_with::<T>(SQ, 0, k, s), 2, &mut [T::ZERO; 2]).is_err()
            }),
            row("correlation", 4, &[], |k, s| {
                correlation(&vec_with::<T>(SQ, 0, k, s), 2, &mut [T::ZERO; 4]).is_err()
            }),
        ]
    }

    fn rows_simplex<T: Float>() -> Vec<Row<T>> {
        vec![
            row("nelder_mead", 8, SEVEN, |k, s| {
                let mut x = xy(k, s);
                nelder_mead(surf(k, 7, s), &mut x, &opts_at(2, k, s), &mut [T::ZERO; 32]).is_err()
            }),
            row("powell", 8, SEVEN, |k, s| {
                let mut x = xy(k, s);
                powell(surf(k, 7, s), &mut x, &opts_at(2, k, s), &mut [T::ZERO; 64]).is_err()
            }),
            row("nelder_mead_bounded", 12, TEN, |k, s| {
                let mut x = xy(k, s);
                let lo = vec_with::<T>(&[-5.0, -5.0], 2, k, s);
                let hi = vec_with::<T>(&[5.0, 5.0], 4, k, s);
                let o = opts_at(6, k, s);
                nelder_mead_bounded(surf(k, 11, s), &mut x, &lo, &hi, &o, &mut [T::ZERO; 32])
                    .is_err()
            }),
            row("powell_bounded", 12, TEN, |k, s| {
                let mut x = xy(k, s);
                let lo = vec_with::<T>(&[-5.0, -5.0], 2, k, s);
                let hi = vec_with::<T>(&[5.0, 5.0], 4, k, s);
                let o = opts_at(6, k, s);
                powell_bounded(surf(k, 11, s), &mut x, &lo, &hi, &o, &mut [T::ZERO; 64]).is_err()
            }),
        ]
    }

    fn rows_lm<T: Float>() -> Vec<Row<T>> {
        vec![
            row("levenberg_marquardt", 9, SEVEN, |k, s| {
                let mut x = xy(k, s);
                let o = opts_at(2, k, s);
                levenberg_marquardt(
                    lm_res(k, 7, s),
                    lm_jac(k, 8, s),
                    &mut x,
                    3,
                    &o,
                    &mut [T::ZERO; 64],
                )
                .is_err()
            }),
            row("levenberg_marquardt_fd", 8, SEVEN, |k, s| {
                let mut x = xy(k, s);
                let o = opts_at(2, k, s);
                levenberg_marquardt_fd(lm_res(k, 7, s), &mut x, 3, &o, &mut [T::ZERO; 64]).is_err()
            }),
            row("levenberg_marquardt_weighted", 12, SEVEN, |k, s| {
                let mut x = xy(k, s);
                let w = vec_with::<T>(&[1.0, 1.0, 1.0], 9, k, s);
                let o = opts_at(2, k, s);
                let (res, jac) = (lm_res(k, 7, s), lm_jac(k, 8, s));
                levenberg_marquardt_weighted(res, jac, &w, &mut x, 3, &o, &mut [T::ZERO; 64])
                    .is_err()
            }),
            row("levenberg_marquardt_robust", 10, SEVEN, |k, s| {
                let scale = one(1.0, 9, k, s);
                let o = opts_at(2, k, s);
                let mut failed = false;
                for loss in [
                    Loss::Linear,
                    Loss::SoftL1,
                    Loss::Huber,
                    Loss::Cauchy,
                    Loss::Arctan,
                ] {
                    let mut x = xy(k, s);
                    let (res, jac) = (lm_res(k, 7, s), lm_jac(k, 8, s));
                    failed |= levenberg_marquardt_robust(
                        res,
                        jac,
                        loss,
                        scale,
                        &mut x,
                        3,
                        &o,
                        &mut [T::ZERO; 96],
                    )
                    .is_err();
                }
                failed
            }),
        ]
    }
    fn rows_len<T: Float>() -> Vec<Row<T>> {
        vec![
            row("nelder_mead_work_len", 0, &[], |_, _| {
                nelder_mead_work_len(2) == 0
            }),
            row("powell_work_len", 0, &[], |_, _| powell_work_len(2) == 0),
            row("lm_work_len", 0, &[], |_, _| lm_work_len(3, 2) == 0),
            row("lm_robust_work_len", 0, &[], |_, _| {
                lm_robust_work_len(3, 2) == 0
            }),
        ]
    }
    fn special_matrix<T: Float>() {
        for (name, slots, reject, probe) in rows::<T>() {
            for slot in 0..slots.max(1) {
                for (i, s) in specials::<T>().into_iter().enumerate() {
                    let failed = probe(slot, s);
                    if !s.is_finite() && reject.contains(&slot) {
                        assert!(failed, "{name} slot {slot} special {i} must be an error");
                    }
                }
            }
        }
    }

    #[test]
    fn special_values_each_floating_position_both_types() {
        special_matrix::<f64>();
        special_matrix::<f32>();
    }

    fn public_functions(sources: &[&str]) -> Vec<String> {
        let lines = sources.iter().flat_map(|t| t.lines());
        lines
            .filter_map(|l| {
                l.strip_prefix("pub const fn ")
                    .or(l.strip_prefix("pub fn "))
            })
            .map(|r| r.split(['<', '(']).next().unwrap().to_string())
            .collect()
    }
    fn matrix_covers(sources: &[&str], matrix: &[&str]) -> bool {
        public_functions(sources)
            .iter()
            .all(|n| matrix.contains(&n.as_str()))
    }

    const PUBLIC_SOURCES: [&str; 9] = [
        include_str!("../src/bracket.rs"),
        include_str!("../src/brent.rs"),
        include_str!("../src/covariance.rs"),
        include_str!("../src/diff.rs"),
        include_str!("../src/golden.rs"),
        include_str!("../src/linalg.rs"),
        include_str!("../src/lm.rs"),
        include_str!("../src/nelder_mead.rs"),
        include_str!("../src/powell.rs"),
    ];

    #[test]
    fn special_value_matrix_guard_lists_every_public_function() {
        let names: Vec<&str> = rows::<f64>().iter().map(|r| r.0).collect();
        assert!(matrix_covers(&PUBLIC_SOURCES, &names));
        assert!(public_functions(&PUBLIC_SOURCES).len() >= 28);
        // A public function that is absent from the matrix makes the guard fail.
        let mut sources = PUBLIC_SOURCES.to_vec();
        sources.push("pub fn brand_new_function<T>(x: T) -> T {\n");
        assert!(!matrix_covers(&sources, &names));
        assert!(!matrix_covers(&PUBLIC_SOURCES, &names[1..]));
    }
}

// F3 (D3.12, D3.21): trace the sampled points of each difference helper and
// compare the actual denominator. With f(x) = x the quotient is exactly 1 only
// if the divisor is the representable step between the sampled points.
fn step_trace<T: Float>(x0: T) {
    use ricemath_optim_small::diff::{gradient_fd, jacobian_fd};
    let mut seen = Vec::new();
    let mut g = [T::ZERO];
    let mut x = [x0];
    gradient_fd(
        |v: &[T]| {
            seen.push(v[0]);
            v[0]
        },
        &mut x,
        &mut g,
    )
    .unwrap();
    assert_eq!(x[0], x0, "x restored");
    assert_eq!(seen.len(), 2);
    assert!(seen[0] != seen[1], "samples must differ at {x0:?}");
    assert_eq!(g[0], T::ONE, "gradient_fd denominator at {x0:?}");
    let mut seen = Vec::new();
    let mut jac = [T::ZERO];
    jacobian_fd(
        |v: &[T], r: &mut [T]| {
            seen.push(v[0]);
            r[0] = v[0];
        },
        &mut x,
        &[x0],
        &mut jac,
        &mut [T::ZERO],
    )
    .unwrap();
    assert_eq!(seen.len(), 1);
    assert!(seen[0] != x0, "sample must move at {x0:?}");
    assert_eq!(jac[0], T::ONE, "jacobian_fd denominator at {x0:?}");
}

#[test]
fn sverif_f3_step_denominators_both_types() {
    for x in [0.0, 1e-300, 5e-324, -3e-310, 1.0, -1.0, 1e8, 1e16, -1e300] {
        step_trace::<f64>(x);
    }
    for x in [0.0, 1e-30, 1e-45, -2e-40, 1.0, 16_777_216.0, -1e30] {
        step_trace::<f32>(x);
    }
}

fn bounded<T: Float>(centre: f64, lo: f64, hi: f64, start: f64) -> T {
    use ricemath_optim_small::nelder_mead::nelder_mead_bounded;
    let c = T::from_f64(centre);
    let mut x = [T::from_f64(start)];
    nelder_mead_bounded(
        |v: &[T]| (v[0] - c) * (v[0] - c),
        &mut x,
        &[T::from_f64(lo)],
        &[T::from_f64(hi)],
        &options::<T>(),
        &mut [T::ZERO; 7],
    )
    .unwrap();
    x[0]
}

fn box_faces<T: Float>(tol: f64) {
    let (lo, hi) = (-1.0, 1.0);
    for start in [-1.0, 0.0, 1.0] {
        // minimum below the face, at the face, above the face, inside
        for (centre, want) in [(-3.0, lo), (lo, lo), (hi, hi), (3.0, hi), (0.25, 0.25)] {
            let got = bounded::<T>(centre, lo, hi, start).to_f64();
            assert!(got >= lo && got <= hi, "outside box: {got}");
            assert!((got - want).abs() <= tol, "c={centre} s={start} got {got}");
        }
    }
}

#[test]
fn sverif_f3_box_faces_both_sides_and_equality() {
    box_faces::<f64>(1e-5);
    box_faces::<f32>(1e-2);
}

const TRACE_NAMES: &str = "golden_0 golden_1 brent_min_0 brent_min_1 bracket_min_0 bracket_min_1
    nelder_mead_0 levenberg_marquardt_0";

/// Record every point the method passes to the callback for one trace problem.
fn trace_run<T: Float>(name: &str) -> Vec<Vec<T>> {
    use ricemath_optim_small::{bracket_min, brent_min, golden, lm::*, nelder_mead::*};
    let c = |v: f64| T::from_f64(v);
    let tol = c(if T::MANTISSA_DIGITS == 53 { 1e-7 } else { 1e-4 });
    let mut o = ricemath_optim_small::Options::<T>::default();
    (o.xtol_abs, o.xtol_rel, o.ftol_abs, o.ftol_rel, o.gtol) =
        (tol, tol, T::ZERO, T::ZERO, T::ZERO);
    let mut seen: Vec<Vec<T>> = Vec::new();
    let regime = name.chars().last().unwrap().to_digit(10).unwrap();
    let center = c(0.371_093_75) + c(f64::from(regime)) * c(0.218_75);
    let scalar = |z: T| {
        let d = z - center;
        if regime == 1 {
            c(3.0) + d * d + d * d * d * d / c(8.0)
        } else {
            d * d + c(f64::from(regime) * 8.0)
        }
    };
    if name.starts_with("golden") || name.starts_with("brent_min") {
        let (mut lo, mut hi) = (center - T::TWO, center + T::TWO);
        if regime == 1 {
            (lo, hi) = (hi, lo);
        }
        let f = |z: T| {
            seen.push(vec![z]);
            scalar(z)
        };
        if name.starts_with("golden") {
            let _ = golden(f, lo, hi, &o);
        } else {
            let _ = brent_min(f, lo, hi, &o);
        }
    } else if name.starts_with("bracket_min") {
        let top = c(0.371_093_75) + c(9.0);
        let f = |z: T| {
            seen.push(vec![z]);
            (z - top) * (z - top) + c(8.0)
        };
        let (mut a, mut b) = (c(0.371_093_75), c(0.871_093_75));
        if regime == 1 {
            (a, b) = (b, a);
        }
        let _ = bracket_min(f, a, b, &o);
    } else if name.starts_with("nelder_mead") {
        (o.ftol_abs, o.ftol_rel) = (tol, tol);
        let f = |v: &[T]| {
            seen.push(v.to_vec());
            let (a, b) = (T::ONE - v[0], v[1] - v[0] * v[0]);
            a * a + c(100.0) * (b * b)
        };
        let mut work = [T::ZERO; 32];
        let _ = nelder_mead(f, &mut [c(-1.2), T::ONE], &o, &mut work);
    } else {
        let res = |v: &[T], r: &mut [T]| {
            seen.push(v.to_vec());
            r[0] = c(10.0) * (v[1] - v[0] * v[0]);
            r[1] = T::ONE - v[0];
        };
        let jac = |v: &[T], j: &mut [T]| {
            j.copy_from_slice(&[c(-20.0) * v[0], c(10.0), -T::ONE, T::ZERO]);
        };
        let mut work = [T::ZERO; 64];
        let _ = levenberg_marquardt(res, jac, &mut [c(-1.2), T::ONE], 2, &o, &mut work);
    }
    seen
}

fn check_traces<T: Float>() {
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let table = include_str!("sverif/generated/fresh_points.tsv");
    for name in TRACE_NAMES.split_whitespace() {
        let prefix = format!("trace_{name}\t{precision}\t");
        let rows: Vec<Vec<&str>> = table
            .lines()
            .filter(|l| l.starts_with(&prefix))
            .map(|l| l.split('\t').collect())
            .collect();
        if rows.is_empty() {
            // The trace rows are written by tools/sverif/fresh_points.py on the pinned box.
            eprintln!("trace rows for {name} ({precision}) not generated yet");
            continue;
        }
        let seen = trace_run::<T>(name);
        let steps = rows
            .iter()
            .map(|r| r[2].parse::<usize>().unwrap())
            .max()
            .unwrap()
            + 1;
        assert!(
            seen.len() >= steps,
            "{name}: {} points, need {steps}",
            seen.len()
        );
        for row in &rows {
            let index = row[2].parse::<usize>().unwrap();
            let coord = row[3].parse::<usize>().unwrap();
            let (oracle, bound) = (
                row[4].parse::<f64>().unwrap(),
                row[6].parse::<f64>().unwrap(),
            );
            let got = seen[index][coord].to_f64();
            assert!(
                (got - oracle).abs() <= bound,
                "{name}[{index}][{coord}]: {got} vs {oracle}"
            );
        }
    }
}

#[test]
fn fresh_method_traces_both_types() {
    check_traces::<f64>();
    check_traces::<f32>();
}
