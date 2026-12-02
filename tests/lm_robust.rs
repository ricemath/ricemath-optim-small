//! Independent oracle replay and properties for robust least squares.
mod common;
use common::{Outcome, problems::Problem};
use ricemath_optim_small::lm::{
    Loss, levenberg_marquardt, levenberg_marquardt_robust as robust, lm_robust_work_len,
};
use ricemath_optim_small::{Error, Float, Options};
fn num(s: &str) -> f64 {
    s.parse().unwrap()
}
fn replay<T: Float>(data: &str) {
    let mut fits = std::collections::BTreeMap::new();
    let mut counts = (0, 0);
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 12);
        assert_eq!(c[0], "levenberg_marquardt_robust");
        let loss = match c[1] {
            "linear" => Loss::Linear,
            "soft_l1" => Loss::SoftL1,
            "huber" => Loss::Huber,
            "cauchy" => Loss::Cauchy,
            "arctan" => Loss::Arctan,
            _ => panic!("unknown loss"),
        };
        let p = Problem::parse(c[2]).unwrap();
        let mut x: Vec<T> = match c[2] {
            "exp_fit" => vec![T::ONE, T::from_f64(-0.1)],
            "quad_fit" => vec![T::ONE, T::HALF, T::from_f64(0.25)],
            _ => vec![T::ZERO, T::ZERO, T::ONE],
        };
        let start = x.clone();
        let r = |x: &[T], r: &mut [T]| {
            p.residual(x, r);
            if c[3] == "2" {
                r[1] = r[1] - T::TWO;
                let k = r.len() - 2;
                r[k] = r[k] + T::TWO;
            }
        };
        let j = |x: &[T], j: &mut [T]| p.jacobian(x, j);
        let mut o = Options::default();
        o.xtol_rel = T::from_f64(if T::MANTISSA_DIGITS == 53 { 1e-9 } else { 1e-4 });
        o.xtol_abs = o.xtol_rel;
        o.ftol_rel = o.xtol_rel;
        let mut work = vec![T::ZERO; lm_robust_work_len(p.m(), x.len())];
        let result = robust(
            r,
            j,
            loss,
            T::from_f64(num(c[4])),
            &mut x,
            p.m(),
            &o,
            &mut work,
        );
        counts.0 += 1;
        if c[11] != "-" {
            let Err(Error::InvalidInput { name, .. }) = result else {
                panic!("{line}")
            };
            assert_eq!(name, "f_scale");
            assert_eq!(x, start);
            counts.1 += 1;
            continue;
        }
        let fit = result.unwrap_or_else(|e| panic!("{line}: {e:?}"));
        let i: usize = c[5].parse().unwrap();
        let actual = if i == x.len() { fit.value } else { x[i] }.to_f64();
        let oracle = num(c[6]);
        let bound = num(c[7]) * num(c[8]);
        assert!((actual - oracle).abs() <= bound, "{actual}: {line}");
        let cross = num(c[9]);
        assert!(
            (actual - cross).abs() <= bound + (cross - oracle).abs(),
            "{line}"
        );
        let ev: u32 = c[10].parse().unwrap();
        assert!(fit.evaluations <= (2 * ev).max(ev + 30), "{line}: {fit:?}");
        fits.insert((c[2], c[1], c[4], c[3], i), actual);
        if loss == Loss::Linear {
            let mut plain = start;
            let v = levenberg_marquardt(r, j, &mut plain, p.m(), &o, &mut work).unwrap();
            assert_eq!((x, fit), (plain, v));
        }
    }
    assert_eq!(counts, (184, 4));
    for name in ["exp_fit", "quad_fit"] {
        let distance = |loss| {
            (0..if name == "exp_fit" { 2 } else { 3 })
                .map(|i| {
                    (fits[&(name, loss, "0.1", "2", i)] - fits[&(name, loss, "0.1", "0", i)])
                        .powi(2)
                })
                .sum::<f64>()
        };
        for loss in ["soft_l1", "huber", "cauchy", "arctan"] {
            assert!(distance(loss) < distance("linear"), "{name} {loss}");
        }
    }
}
#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/lm_robust.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/lm_robust_f32.tsv"));
}
#[test]
fn shared_replay() {
    common::replay::<f64, _>("levenberg_marquardt", |c| {
        let p = c.problem().unwrap();
        let mut x = c.x0::<f64>();
        if c.variant == "empty_x" {
            x.clear();
        }
        let len = if c.variant == "short_work" {
            0
        } else {
            lm_robust_work_len(c.m(), x.len())
        };
        let mut w = vec![0.; len];
        let fit = robust(
            |x, r| p.residual(x, r),
            |x, j| p.jacobian(x, j),
            Loss::Linear,
            1.,
            &mut x,
            c.m(),
            &c.options(),
            &mut w,
        )?;
        x.push(fit.value);
        Ok::<_, Error<f64>>(Outcome {
            values: x,
            evals: Some(fit.evaluations),
        })
    });
}
#[test]
fn budgets_and_workspace() {
    let r = |x: &[f64], r: &mut [f64]| r[0] = x[0] - 2.;
    let j = |_: &[f64], j: &mut [f64]| j[0] = 1.;
    let mut x = [0.];
    let mut w = [0.; 11];
    let mut o = Options::default();
    assert_eq!(lm_robust_work_len(usize::MAX, 1), usize::MAX);
    assert!(matches!(
        robust(r, j, Loss::Huber, 1., &mut x, 1, &o, &mut w[..10]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert_eq!(x, [0.]);
    o.max_iter = 1;
    assert!(matches!(
        robust(r, j, Loss::Huber, 1., &mut x, 1, &o, &mut w),
        Err(Error::IterationLimit { iterations: 1, .. })
    ));
    o.max_iter = 100;
    o.max_evals = 1;
    x[0] = 0.;
    let result = robust(r, j, Loss::Huber, 1., &mut x, 1, &o, &mut w);
    assert!(matches!(
        result,
        Err(Error::IterationLimit {
            evaluations: 1,
            value: 1.5,
            ..
        })
    ));
    assert!(matches!(
        robust(
            |_, r| r[0] = f64::NAN,
            j,
            Loss::Cauchy,
            1.,
            &mut x,
            1,
            &o,
            &mut w
        ),
        Err(Error::NonFiniteValue { evaluations: 1 })
    ));
}
