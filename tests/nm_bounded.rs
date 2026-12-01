//! Bounded Nelder-Mead: independent oracle replay and box invariants.

use ricemath_optim_small::nelder_mead::{nelder_mead, nelder_mead_bounded, nelder_mead_work_len};
use ricemath_optim_small::{Error, Float, Options};

#[test]
fn upper_start_reverses_step() {
    let mut x = [1.0_f64];
    let mut work = [0.0; 7];
    let mut seen = Vec::new();
    let result = nelder_mead_bounded(
        |v| {
            seen.push(v[0]);
            v[0] * v[0]
        },
        &mut x,
        &[0.0],
        &[1.0],
        &Options::default(),
        &mut work,
    )
    .unwrap();
    assert_eq!(seen[1].to_bits(), 0.95_f64.to_bits());
    assert!(seen.iter().all(|v| (0.0..=1.0).contains(v)));
    assert_eq!(usize::try_from(result.evaluations).unwrap(), seen.len());
}

fn problem<T: Float>(name: &str, x: &[T]) -> T {
    let c = T::from_f64;
    match name {
        "sphere3" => {
            let (a, b, d) = (x[0] - c(1.0), x[1] + c(2.0), x[2] - c(0.5));
            a * a + b * b + d * d
        }
        "ellipse4" => x
            .iter()
            .zip([1.0, 10.0, 100.0, 1000.0])
            .zip([1.0, -1.0, 2.0, 0.5])
            .fold(T::ZERO, |s, ((x, w), v)| {
                let d = *x - c(v);
                s + c(w) * (d * d)
            }),
        "booth" => {
            let (a, b) = (x[0] + c(2.0) * x[1] - c(7.0), c(2.0) * x[0] + x[1] - c(5.0));
            a * a + b * b
        }
        "rosenbrock" => {
            let (a, b) = (x[1] - x[0] * x[0], c(1.0) - x[0]);
            c(100.0) * (a * a) + b * b
        }
        "beale" => {
            let y = x[1];
            let a = c(1.5) - x[0] + x[0] * y;
            let b = c(2.25) - x[0] + x[0] * (y * y);
            let d = c(2.625) - x[0] + x[0] * (y * y * y);
            a * a + b * b + d * d
        }
        _ => panic!("unknown problem"),
    }
}

fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect()
}

fn check_error<T: Float>(error: Error<T>, expected: &str, calls: u32) {
    match error {
        Error::InvalidInput { name, .. } => {
            assert_eq!(expected, format!("InvalidInput:{name}"));
            assert_eq!(calls, 0);
        }
        Error::NonFiniteValue { evaluations } => {
            assert_eq!(expected, "NonFiniteValue");
            assert_eq!(evaluations, 1);
        }
        Error::IterationLimit { evaluations, .. } => {
            assert_eq!(expected, "IterationLimit");
            assert_eq!(evaluations, calls);
        }
        _ => panic!("unexpected error {error:?}"),
    }
}

fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 21);
        assert_eq!(r[0], "nelder_mead_bounded");
        let (mut x, mut lower, mut upper) = (list::<T>(r[5]), list::<T>(r[19]), list::<T>(r[20]));
        let mut options = Options::default();
        if r[6] != "-" {
            options.xtol_abs = T::from_f64(r[6].parse().unwrap());
            options.xtol_rel = options.xtol_abs;
            options.ftol_abs = T::from_f64(r[7].parse().unwrap());
            options.ftol_rel = options.ftol_abs;
        }
        let mut len = nelder_mead_work_len(x.len());
        match r[2] {
            "empty" => {
                x.clear();
                lower.clear();
                upper.clear();
            }
            "lower_length" => {
                lower.pop();
            }
            "upper_length" => {
                upper.push(T::ZERO);
            }
            "lower_nan" => lower[0] = T::NAN,
            "upper_inf" => upper[0] = T::INFINITY,
            "reversed" => lower[0] = upper[0] + T::ONE,
            "outside" => x[0] = upper[0] + T::ONE,
            "x_nan" => x[0] = T::NAN,
            "short_work" => len -= 1,
            "options" => options.xtol_abs = -T::ONE,
            "limit" => options.max_iter = 1,
            _ => {}
        }
        let mut calls = 0;
        let result = nelder_mead_bounded(
            |v| {
                calls += 1;
                assert!(
                    v.iter()
                        .zip(&lower)
                        .zip(&upper)
                        .all(|((v, l), u)| l <= v && v <= u)
                );
                if r[2] == "nonfinite" {
                    T::NAN
                } else {
                    problem(r[1], v)
                }
            },
            &mut x,
            &lower,
            &upper,
            &options,
            &mut vec![T::ZERO; len],
        );
        if r[11] == "-" {
            let m = result.unwrap();
            assert_eq!(m.evaluations, calls);
            assert_eq!(m.evaluations, r[18].parse::<u32>().unwrap());
            let index: usize = r[10].parse().unwrap();
            let y = match r[2] {
                "x" => x[index].to_f64(),
                "f" => m.value.to_f64(),
                "evaluations" => f64::from(m.evaluations),
                _ => panic!("variant"),
            };
            let oracle: f64 = r[12].parse().unwrap();
            let bound = r[15].parse::<f64>().unwrap() * r[16].parse::<f64>().unwrap();
            let cross: f64 = r[17].parse().unwrap();
            assert!((y - oracle).abs() <= bound, "{line}: {y}, bound {bound}");
            assert!((y - cross).abs() <= bound + (cross - oracle).abs());
            counts.0 += 1;
        } else {
            check_error(result.unwrap_err(), r[11], calls);
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (23, 12));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/nm_bounded.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/nm_bounded_f32.tsv"));
}

fn inactive<T: Float>() {
    for (name, start) in [
        ("sphere3", vec![0.0; 3]),
        ("ellipse4", vec![0.0; 4]),
        ("rosenbrock", vec![-1.2, 1.0]),
        ("booth", vec![0.0; 2]),
        ("beale", vec![1.0; 2]),
    ] {
        let mut a: Vec<_> = start.into_iter().map(T::from_f64).collect();
        let mut b = a.clone();
        let n = a.len();
        let opts = Options::default();
        let mut first = Vec::new();
        let mut second = Vec::new();
        let ma = nelder_mead(
            |v| {
                first.push(v.to_vec());
                problem(name, v)
            },
            &mut a,
            &opts,
            &mut vec![T::ZERO; nelder_mead_work_len(n)],
        )
        .unwrap();
        let mb = nelder_mead_bounded(
            |v| {
                second.push(v.to_vec());
                problem(name, v)
            },
            &mut b,
            &vec![-T::MAX; n],
            &vec![T::MAX; n],
            &opts,
            &mut vec![T::ZERO; nelder_mead_work_len(n)],
        )
        .unwrap();
        assert_eq!(ma.value.to_f64().to_bits(), mb.value.to_f64().to_bits());
        assert_eq!(
            (ma.iterations, ma.evaluations, ma.stop),
            (mb.iterations, mb.evaluations, mb.stop)
        );
        let bits = |points: Vec<Vec<T>>| {
            points
                .into_iter()
                .flatten()
                .map(|v| v.to_f64().to_bits())
                .collect::<Vec<_>>()
        };
        assert_eq!(bits(first), bits(second));
        assert_eq!(bits(vec![a]), bits(vec![b]));
    }
}
#[test]
fn inactive_box_matches() {
    inactive::<f64>();
    inactive::<f32>();
}

#[test]
fn fixed_box() {
    let mut x = [2.0_f64, -3.0];
    let m = nelder_mead_bounded(
        |v| {
            assert_eq!(v, &[2.0, -3.0]);
            0.0
        },
        &mut x,
        &[2.0, -3.0],
        &[2.0, -3.0],
        &Options::default(),
        &mut [0.0; 15],
    )
    .unwrap();
    assert_eq!(m.evaluations, 3);
    assert_eq!(m.iterations, 0);
}
