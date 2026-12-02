//! Bounded Powell: oracle replay, evaluation counts and box invariants.
use ricemath_optim_small::powell::{powell, powell_bounded, powell_work_len};
use ricemath_optim_small::{Error, Float, Options};
mod common;

fn problem<T: Float>(name: &str, x: &[T]) -> T {
    let c = T::from_f64;
    let (a, b) = (x[0], x[1]);
    let b2 = b * b;
    let residuals = match name {
        "sphere3" => vec![a - c(1.0), b + c(2.0), x[2] - c(0.5)],
        "booth" => vec![a + c(2.0) * b - c(7.0), c(2.0) * a + b - c(5.0)],
        "rosenbrock" => {
            return c(100.0) * ((b - a * a) * (b - a * a)) + (c(1.0) - a) * (c(1.0) - a);
        }
        "beale" => vec![
            c(1.5) - a + a * b,
            c(2.25) - a + a * b2,
            c(2.625) - a + a * (b2 * b),
        ],
        _ => panic!("unknown problem"),
    };
    residuals.iter().fold(T::ZERO, |s, r| s + *r * *r)
}
fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|s| !s.is_empty())
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect()
}
fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let (mut x, lower, upper) = (list::<T>(r[5]), list::<T>(r[19]), list::<T>(r[20]));
        let mut options = Options::default();
        if r[6] != "-" {
            options.xtol_abs = T::from_f64(r[6].parse().unwrap());
            options.xtol_rel = options.xtol_abs;
            options.ftol_abs = T::from_f64(r[7].parse().unwrap());
            options.ftol_rel = options.ftol_abs;
        }
        let mut work = vec![T::ZERO; powell_work_len(x.len())];
        let mut calls = 0;
        let mut f = |v: &[T]| {
            calls += 1;
            for ((v, l), u) in v.iter().zip(&lower).zip(&upper) {
                assert!(l <= v && v <= u);
            }
            problem(r[1], v)
        };
        let result = powell_bounded(&mut f, &mut x, &lower, &upper, &options, &mut work);
        if r[11] != "-" {
            let Error::InvalidInput { name, .. } = result.unwrap_err() else {
                panic!("error kind")
            };
            assert_eq!(format!("InvalidInput:{name}"), r[11]);
            assert_eq!(calls, 0);
            counts.1 += 1;
            continue;
        }
        let m = result.unwrap();
        if r[2] == "f" {
            let v: Vec<_> = x.iter().map(|v| v.to_f64()).collect();
            for j in 0..x.len() {
                let mut plus = v.clone();
                let mut minus = v.clone();
                plus[j] += 1e-5;
                minus[j] -= 1e-5;
                let g = (problem(r[1], &plus) - problem(r[1], &minus)) / 2e-5;
                let projected = v[j] - (v[j] - g).clamp(lower[j].to_f64(), upper[j].to_f64());
                assert!(
                    projected.abs() < 2.0 * options.xtol_abs.to_f64().sqrt(),
                    "{line}: {projected}"
                );
            }
        }
        assert_eq!(m.evaluations, calls);
        assert_eq!(m.evaluations, r[18].parse::<u32>().unwrap());
        let y = match r[2] {
            "x" => x[r[10].parse::<usize>().unwrap()].to_f64(),
            "f" => m.value.to_f64(),
            "evaluations" => f64::from(m.evaluations),
            _ => panic!("variant"),
        };
        let number = |i: usize| r[i].parse::<f64>().unwrap();
        let (oracle, bound, cross) = (number(12), number(15) * number(16), number(17));
        assert!((y - oracle).abs() <= bound, "{line}: {y}, bound {bound}");
        assert!((y - cross).abs() <= bound + (cross - oracle).abs());
        counts.0 += 1;
    }
    assert_eq!(counts, (22, 8));
}
#[test]
fn replay_both_precisions() {
    replay::<f64>(include_str!("data/powell_bounded.tsv"));

    replay::<f32>(include_str!("data/powell_bounded_f32.tsv"));
}

#[test]
fn inactive_box_matches() {
    let (mut a, mut b) = ([0.0_f64; 2], [0.0_f64; 2]);
    let mut w = [0.0; 10];
    let o = Options::default();
    powell(|x| problem("booth", x), &mut a, &o, &mut w).unwrap();
    powell_bounded(
        |x| problem("booth", x),
        &mut b,
        &[-8.0; 2],
        &[8.0; 2],
        &o,
        &mut w,
    )
    .unwrap();
    assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5));
    let r = common::replay::<f64, _>("powell", |c| {
        let mut x = c.x0::<f64>();
        if c.variant == "empty_x" {
            x.clear();
        }
        let mut w = vec![0.0; powell_work_len(x.len())];
        if c.variant == "short_work" {
            w.pop();
        }
        let p = c.problem().unwrap();
        let m = powell(|v| p.f(v), &mut x, &c.options(), &mut w)?;
        x.push(m.value);
        Ok(common::Outcome {
            values: x,
            evals: Some(m.evaluations),
        })
    });
    assert_eq!((r.rows, r.error_rows), (54, 6));
}

#[test]
fn fixed_box_and_input_order() {
    let mut x = [0.0_f64];
    let mut w = [0.0; 4];
    let mut o = Options::default();
    let m = powell_bounded(|_| 3.0, &mut x, &[0.0], &[0.0], &o, &mut w).unwrap();
    assert_eq!(m.evaluations, 1);
    o.max_iter = 0;
    let e = powell_bounded(
        |_| panic!("invalid input evaluated"),
        &mut x,
        &[0.0],
        &[0.0],
        &o,
        &mut [],
    )
    .unwrap_err();
    assert!(matches!(
        e,
        Error::InvalidInput {
            name: "max_iter",
            ..
        }
    ));
    o.max_iter = 1;
    let e = powell_bounded(
        |_| panic!("short work evaluated"),
        &mut x,
        &[0.0],
        &[0.0],
        &o,
        &mut [],
    )
    .unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "work", .. }));
    let e = powell_bounded(|_| f64::NAN, &mut x, &[0.0], &[0.0], &o, &mut w).unwrap_err();
    assert!(matches!(e, Error::NonFiniteValue { evaluations: 1 }));
    o.max_evals = 1;
    let e = powell_bounded(|_| 3.0, &mut x, &[0.0], &[0.0], &o, &mut w).unwrap_err();
    assert!(matches!(e, Error::IterationLimit { evaluations: 1, .. }));
}
