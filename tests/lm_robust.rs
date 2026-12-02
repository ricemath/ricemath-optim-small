//! Independent oracle replay and properties for robust least squares.
mod common;
use common::{Outcome, problems::Problem};
use ricemath_optim_small::lm::{
    Loss, levenberg_marquardt, levenberg_marquardt_robust as robust, lm_robust_work_len,
};
use ricemath_optim_small::{Error, Float, Options};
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
        let scale = T::from_f64(c[4].parse::<f64>().unwrap());
        let result = robust(r, j, loss, scale, &mut x, p.m(), &o, &mut work);
        counts.0 += 1;
        if c[11] != "-" {
            assert!(
                matches!(
                    result,
                    Err(Error::InvalidInput {
                        name: "f_scale",
                        ..
                    })
                ),
                "{line}"
            );
            assert_eq!(x, start);
            counts.1 += 1;
            continue;
        }
        let fit = result.unwrap_or_else(|e| panic!("{line}: {e:?}"));
        let i: usize = c[5].parse().unwrap();
        let actual = if i == x.len() { fit.value } else { x[i] }.to_f64();
        let oracle = c[6].parse::<f64>().unwrap();
        let bound = c[7].parse::<f64>().unwrap() * c[8].parse::<f64>().unwrap();
        assert!((actual - oracle).abs() <= bound, "{actual}: {line}");
        let cross = c[9].parse::<f64>().unwrap();
        assert!((actual - cross).abs() <= bound + (cross - oracle).abs());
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
    resistance(&fits);
}
fn resistance(fits: &std::collections::BTreeMap<(&str, &str, &str, &str, usize), f64>) {
    for name in ["exp_fit", "quad_fit"] {
        let distance = |loss| {
            (0..if name == "exp_fit" { 2 } else { 3 })
                .map(|i| {
                    let d = fits[&(name, loss, "0.1", "2", i)] - fits[&(name, loss, "0.1", "0", i)];
                    d * d
                })
                .sum::<f64>()
        };
        for loss in ["soft_l1", "huber", "cauchy", "arctan"] {
            assert!(distance(loss) < distance("linear"), "{name} {loss}");
        }
    }
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/lm_robust.tsv"));
    replay::<f32>(include_str!("data/lm_robust_f32.tsv"));
}
#[test]
fn shared_replay() {
    common::replay::<f64, _>("levenberg_marquardt", |c| {
        let p = c.problem().unwrap();
        let mut x = c.x0::<f64>();
        x.truncate(usize::from(c.variant != "empty_x") * x.len());
        let len = usize::from(c.variant != "short_work") * lm_robust_work_len(c.m(), x.len());
        let mut w = vec![0.; len];
        let r = |x: &[f64], r: &mut [f64]| p.residual(x, r);
        let j = |x: &[f64], j: &mut [f64]| p.jacobian(x, j);
        let fit = robust(r, j, Loss::Linear, 1., &mut x, c.m(), &c.options(), &mut w)?;
        x.push(fit.value);
        Ok::<_, Error<f64>>(Outcome {
            values: x,
            evals: Some(fit.evaluations),
        })
    });
}
