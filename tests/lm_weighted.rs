//! Independent oracle replay and properties for weighted least squares.
use ricemath_optim_small::lm::{levenberg_marquardt, levenberg_marquardt_weighted, lm_work_len};
use ricemath_optim_small::{Error, Float, Minimum, Options};

fn model<T: Float>(name: &str, x: &[T], t: T) -> T {
    match name {
        "line" => x[0] + x[1] * t,
        "decay" => x[0] * (x[1] * t).exp(),
        _ => {
            let d = t - x[1];
            x[0] * (-d * d).exp()
        }
    }
}

fn residual<T: Float>(name: &str, x: &[T], r: &mut [T]) {
    let truth = match name {
        "line" => [T::ONE, T::TWO],
        "decay" => [T::TWO, -T::HALF],
        _ => [T::TWO, T::ONE],
    };
    for (i, v) in r.iter_mut().enumerate() {
        let t = T::from_len(i) * T::HALF;
        let noise = (T::from_len(i % 3) - T::ONE) / T::from_f64(16.0);
        *v = model(name, x, t) - (model(name, &truth, t) + noise);
    }
}

fn jacobian<T: Float>(name: &str, x: &[T], j: &mut [T]) {
    for (i, row) in j.chunks_exact_mut(2).enumerate() {
        let t = T::from_len(i) * T::HALF;
        let (a, b) = match name {
            "line" => (T::ONE, t),
            "decay" => {
                let e = (x[1] * t).exp();
                (e, x[0] * t * e)
            }
            _ => {
                let d = t - x[1];
                let e = (-d * d).exp();
                (e, T::TWO * x[0] * d * e)
            }
        };
        row.copy_from_slice(&[a, b]);
    }
}

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().unwrap())
}
fn list<T: Float>(s: &str) -> Vec<T> {
    s.split(',').map(number).collect()
}

fn solve<T: Float>(
    name: &str,
    weights: Option<&[T]>,
    x: &mut [T],
    options: &Options<T>,
) -> Minimum<T> {
    let r = |x: &[T], r: &mut [T]| residual(name, x, r);
    let j = |x: &[T], j: &mut [T]| jacobian(name, x, j);
    let mut work = vec![T::ZERO; lm_work_len(6, 2)];
    match weights {
        Some(w) => levenberg_marquardt_weighted(r, j, w, x, 6, options, &mut work),
        None => levenberg_marquardt(r, j, x, 6, options, &mut work),
    }
    .unwrap()
}

fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 20);
        assert_eq!(c[0], "levenberg_marquardt_weighted");
        let mut x = list::<T>(c[5]);
        let weights = list::<T>(c[19]);
        let mut work = vec![T::ZERO; lm_work_len(6, 2)];
        let mut options = Options::default();
        options.xtol_abs = number(c[6]);
        options.xtol_rel = number(c[6]);
        let result = levenberg_marquardt_weighted(
            |x, r| residual(c[1], x, r),
            |x, j| jacobian(c[1], x, j),
            &weights,
            &mut x,
            6,
            &options,
            &mut work,
        );
        counts.0 += 1;
        if c[11] != "-" {
            assert!(matches!(
                result,
                Err(Error::InvalidInput {
                    name: "weights",
                    ..
                })
            ));
            counts.1 += 1;
            continue;
        }
        let fit = result.unwrap();
        let evals: u32 = c[18].parse().unwrap();
        assert!(fit.evaluations <= (2 * evals).max(evals + 30));
        if c[2] == "evaluations" {
            continue;
        }
        let index: usize = c[10].parse().unwrap();
        let actual = if index == 2 { fit.value } else { x[index] };
        let oracle = number::<T>(c[12]);
        let bound = number::<T>(c[15]) * number::<T>(c[16]);
        assert!(
            (actual - oracle).abs() <= bound,
            "{line}: {actual:?}, bound {bound:?}"
        );
        let mut plain_x = list::<T>(c[5]);
        let mut unit_x = plain_x.clone();
        let plain = solve(c[1], None, &mut plain_x, &options);
        let unit = solve(c[1], Some(&[T::ONE; 6]), &mut unit_x, &options);
        assert_eq!(plain_x, unit_x);
        assert_eq!(plain, unit);
        let scaled: Vec<_> = weights.iter().map(|w| *w * T::from_f64(4.0)).collect();
        let mut y = list::<T>(c[5]);
        let scaled_fit = solve(c[1], Some(&scaled), &mut y, &options);
        let scaled_actual = if index == 2 {
            scaled_fit.value / T::from_f64(4.0)
        } else {
            y[index]
        };
        assert!((scaled_actual - actual).abs() <= bound);
        let cross = number::<T>(c[17]);
        assert!((actual - cross).abs() <= bound + (cross - oracle).abs());
    }
    assert_eq!(counts, (28, 4));
}

#[test]
fn oracle_rows_f64() {
    replay::<f64>(include_str!("data/lm_weighted.tsv"));
}
#[test]
fn oracle_rows_f32() {
    replay::<f32>(include_str!("data/lm_weighted_f32.tsv"));
}
