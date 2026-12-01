//! Bounded Nelder-Mead: oracle replay, evaluation counts and box invariants.
use ricemath_optim_small::nelder_mead::{nelder_mead, nelder_mead_bounded, nelder_mead_work_len};
use ricemath_optim_small::{Error, Float, Options};

fn problem<T: Float>(name: &str, x: &[T]) -> T {
    let c = T::from_f64;
    let (a, b) = (x[0], x[1]);
    let residuals = match name {
        "sphere3" => vec![a - c(1.0), b + c(2.0), x[2] - c(0.5)],
        "ellipse4" => {
            return x
                .iter()
                .zip([1.0, 10.0, 100.0, 1000.0])
                .zip([1.0, -1.0, 2.0, 0.5])
                .fold(T::ZERO, |s, ((x, w), v)| {
                    let d = *x - c(v);
                    s + c(w) * (d * d)
                });
        }
        "booth" => vec![a + c(2.0) * b - c(7.0), c(2.0) * a + b - c(5.0)],
        "rosenbrock" => {
            return c(100.0) * ((b - a * a) * (b - a * a)) + (c(1.0) - a) * (c(1.0) - a);
        }
        "beale" => vec![
            c(1.5) - a + a * b,
            c(2.25) - a + a * (b * b),
            c(2.625) - a + a * (b * b * b),
        ],
        _ => panic!("unknown problem"),
    };
    residuals.iter().fold(T::ZERO, |s, r| s + *r * *r)
}
fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(",")
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect()
}
fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with("#")).skip(1) {
        let r: Vec<_> = line.split("\t").collect();
        assert_eq!(r[0], "nelder_mead_bounded");
        let (mut x, mut lower, mut upper) = (list::<T>(r[5]), list::<T>(r[19]), list::<T>(r[20]));
        let mut options = Options::default();
        if r[6] != "-" {
            options.xtol_abs = T::from_f64(r[6].parse().unwrap());
            options.xtol_rel = options.xtol_abs;
            options.ftol_abs = T::from_f64(r[7].parse().unwrap());
            options.ftol_rel = options.ftol_abs;
        }
        let mut work = vec![T::ZERO; nelder_mead_work_len(x.len())];
        match r[2] {
            "empty" => {
                x.clear();
                lower.clear();
                upper.clear();
            }
            "lower_length" => {
                lower.pop();
            }
            "upper_length" => upper.push(T::ZERO),
            "lower_nan" => lower[0] = T::NAN,
            "upper_inf" => upper[0] = T::INFINITY,
            "reversed" => lower[0] = upper[0] + T::ONE,
            "outside" => x[0] = upper[0] + T::ONE,
            "x_nan" => x[0] = T::NAN,
            "short_work" => {
                work.pop();
            }
            "options" => options.xtol_abs = -T::ONE,
            "limit" => options.max_iter = 1,
            _ => {}
        }
        let mut calls = 0;
        let mut f = |v: &[T]| {
            calls += 1;
            for ((v, l), u) in v.iter().zip(&lower).zip(&upper) {
                assert!(l <= v && v <= u);
            }
            if r[2] == "nonfinite" {
                T::NAN
            } else {
                problem(r[1], v)
            }
        };
        let result = nelder_mead_bounded(&mut f, &mut x, &lower, &upper, &options, &mut work);
        if r[11] != "-" {
            let error = result.unwrap_err();
            let (variant, field) = r[11].split_once(':').unwrap_or((r[11], ""));
            let actual = format!("{error:?}");
            assert!(actual.starts_with(variant) && actual.contains(field));
            if matches!(error, Error::InvalidInput { .. }) {
                assert_eq!(calls, 0);
            }
            counts.1 += 1;
            continue;
        }
        let m = result.unwrap();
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

fn trace<T: Float>(bounded: bool) -> (Vec<u64>, String) {
    let mut x = [T::ZERO; 3];
    let mut points = Vec::new();
    let mut f = |v: &[T]| {
        points.extend(v.iter().map(|v| v.to_f64().to_bits()));
        problem("sphere3", v)
    };
    let (options, mut work) = (Options::default(), [T::ZERO; 25]);
    let m = if bounded {
        nelder_mead_bounded(
            &mut f,
            &mut x,
            &[-T::MAX; 3],
            &[T::MAX; 3],
            &options,
            &mut work,
        )
    } else {
        nelder_mead(&mut f, &mut x, &options, &mut work)
    }
    .unwrap();
    points.extend(x.iter().map(|v| v.to_f64().to_bits()));
    points.push(m.value.to_f64().to_bits());
    (points, format!("{m:?}"))
}
#[test]
fn inactive_box_matches() {
    assert_eq!(trace::<f64>(false), trace::<f64>(true));
    assert_eq!(trace::<f32>(false), trace::<f32>(true));
}
#[test]
fn upper_start_reverses_step_and_fixed_box() {
    for lower in [0.0, 1.0] {
        let mut x = [1.0_f64];
        let mut seen = Vec::new();
        let mut f = |v: &[f64]| {
            assert!((lower..=1.0).contains(&v[0]));
            seen.push(v[0]);
            v[0] * v[0]
        };
        let (options, mut work) = (Options::default(), [0.0; 7]);
        let m = nelder_mead_bounded(&mut f, &mut x, &[lower], &[1.0], &options, &mut work).unwrap();
        assert_eq!(usize::try_from(m.evaluations).unwrap(), seen.len());
        assert_eq!(seen[1], if lower == 0.0 { 0.95 } else { 1.0 });
        if lower == 1.0 {
            assert_eq!((m.evaluations, m.iterations), (2, 0));
        }
    }
}
