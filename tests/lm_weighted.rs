//! Independent oracle replay and properties for weighted least squares.
use ricemath_optim_small::lm::{levenberg_marquardt, levenberg_marquardt_weighted, lm_work_len};
use ricemath_optim_small::{Error, Float, Options};

fn model<T: Float>(name: &str, x: &[T], t: T) -> T {
    match name {
        "line" => x[0] + x[1] * t,
        "decay" => x[0] * (x[1] * t).exp(),
        "gaussian" => {
            let d = t - x[1];
            x[0] * (-d * d).exp()
        }
        _ => unreachable!(),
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

fn properties<T: Float>() {
    for name in ["line", "decay", "gaussian"] {
        let start = if name == "line" {
            [T::ZERO; 2]
        } else if name == "decay" {
            [T::ONE, T::from_f64(-0.25)]
        } else {
            [T::ONE, T::from_f64(0.75)]
        };
        let options = Options::default();
        let mut x = start;
        let mut work = vec![T::ZERO; lm_work_len(6, 2)];
        let plain = levenberg_marquardt(
            |x, r| residual(name, x, r),
            |x, j| jacobian(name, x, j),
            &mut x,
            6,
            &options,
            &mut work,
        )
        .unwrap();
        for w in [T::ONE, T::from_f64(4.0)] {
            let mut y = start;
            let weighted = levenberg_marquardt_weighted(
                |x, r| residual(name, x, r),
                |x, j| jacobian(name, x, j),
                &[w; 6],
                &mut y,
                6,
                &options,
                &mut work,
            )
            .unwrap();
            if w == T::ONE {
                assert_eq!(x, y);
                assert_eq!(plain, weighted);
            } else {
                let bound = T::from_f64(32.0) * T::EPSILON.sqrt();
                for (a, b) in x.iter().zip(y) {
                    assert!((*a - b).abs() <= bound);
                }
                assert!((weighted.value - w * plain.value).abs() <= bound);
            }
        }
    }
}

#[test]
fn unit_weights_and_uniform_scaling() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn zero_weights_and_input_checks() {
    let mut x = [0.0_f64; 2];
    let mut work = vec![0.0; lm_work_len(6, 2)];
    let fit = levenberg_marquardt_weighted(
        |x, r| residual("line", x, r),
        |x, j| jacobian("line", x, j),
        &[0.0; 6],
        &mut x,
        6,
        &Options::default(),
        &mut work,
    )
    .unwrap();
    assert_eq!(fit.value, 0.0);
    assert_eq!(fit.evaluations, 1);
    assert_eq!(x, [0.0; 2]);
    let bad = levenberg_marquardt_weighted(
        |_, _| panic!("must validate before callback"),
        |_, _| panic!("must validate before callback"),
        &[-1.0; 6],
        &mut x,
        6,
        &Options::default(),
        &mut work,
    );
    assert!(matches!(
        bad,
        Err(Error::InvalidInput {
            name: "weights",
            ..
        })
    ));
    let nan = levenberg_marquardt_weighted(
        |_, r| r.fill(f64::NAN),
        |_, j| j.fill(1.0),
        &[0.0; 6],
        &mut x,
        6,
        &Options::default(),
        &mut work,
    );
    assert!(matches!(nan, Err(Error::NonFiniteValue { evaluations: 1 })));
}
