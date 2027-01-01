//! Batch calls preserve scalar bits and finish valid rows after an error.
use ricemath_optim_small::Error;
use ricemath_optim_small::batch::{curve_inverse_batch, curve_value_batch};
use ricemath_optim_small::calibration::{Curve, curve_inverse, curve_value};

mod common;

type Batch = fn(Curve, &[f64], &[f64], &mut [f64]) -> Result<(), (Option<usize>, Error<f64>)>;
type Scalar = fn(Curve, &[f64], f64) -> Result<f64, Error<f64>>;

fn calls() -> [(Batch, Scalar); 2] {
    [
        (curve_value_batch, curve_value),
        (curve_inverse_batch, curve_inverse),
    ]
}

#[test]
fn given_lengths_when_batched_then_scalar_bits() {
    for (batch, scalar) in calls() {
        for (curve, p) in [
            (Curve::MichaelisMenten, vec![2.0, 0.0]),
            (Curve::Logistic4, vec![0.0, 1.0, 0.0, 2.0]),
            (Curve::Logistic5, vec![0.0, 1.0, 0.0, 2.0, 2.0]),
        ] {
            for len in [0, 1, 63, 64, 65, 200] {
                let input: Vec<_> = (0..len).map(|i| 0.5 + f64::from(i) / 400.0).collect();
                let mut out = vec![0.0; input.len()];
                batch(curve, &p, &input, &mut out).unwrap();
                for (&x, &y) in input.iter().zip(&out) {
                    assert_eq!(y.to_bits(), scalar(curve, &p, x).unwrap().to_bits());
                }
            }
        }
    }
}

#[test]
fn given_one_bad_element_when_batched_then_nan_and_first_scalar_error() {
    for (batch, scalar) in calls() {
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            let input = [0.5, bad, 0.75];
            let mut out = [0.0; 3];
            let (index, error) =
                batch(Curve::MichaelisMenten, &[2.0, 0.0], &input, &mut out).unwrap_err();
            assert_eq!(index, Some(1));
            assert_eq!(
                error,
                scalar(Curve::MichaelisMenten, &[2.0, 0.0], bad).unwrap_err()
            );
            assert!(out[1].is_nan());
            for i in [0, 2] {
                assert_eq!(
                    out[i].to_bits(),
                    scalar(Curve::MichaelisMenten, &[2.0, 0.0], input[i])
                        .unwrap()
                        .to_bits()
                );
            }
        }
        let mut out = [0.0; 3];
        let error = batch(
            Curve::MichaelisMenten,
            &[2.0, 0.0],
            &[-1.0, f64::NAN, 0.5],
            &mut out,
        )
        .unwrap_err();
        assert_eq!(error.0, Some(0));
        assert!(out[0].is_nan() && out[1].is_nan() && out[2].is_finite());
    }
}

#[test]
fn given_wrong_lengths_when_batched_then_no_output_changes() {
    for (batch, _) in calls() {
        for len in [0, 1, 3] {
            let mut out = vec![42.0; len];
            let (index, error) =
                batch(Curve::MichaelisMenten, &[2.0, 0.0], &[0.5; 2], &mut out).unwrap_err();
            assert_eq!(index, None);
            assert!(matches!(error, Error::InvalidInput { name: "out", .. }));
            assert_eq!(out, vec![42.0; len]);
        }
        let mut out = [0.0; 2];
        assert_eq!(
            batch(Curve::MichaelisMenten, &[2.0], &[0.5; 2], &mut out)
                .unwrap_err()
                .0,
            Some(0)
        );
        assert!(out.iter().all(|v| v.is_nan()));
    }
}

#[test]
fn given_benchmark_page_when_read_then_choices_and_reasons() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
    if !path.is_dir() {
        eprintln!("docs absent: benchmark page check skipped");
        return;
    }
    let page = std::fs::read_to_string(path.join("benchmarks.md")).unwrap();
    for name in ["curve_value", "curve_inverse"] {
        assert!(
            page.lines()
                .any(|line| line.contains(name) && line.contains("No") && line.contains("exp"))
        );
    }
}

#[test]
fn scalar_oracle_routes_remain_available() {
    common::replay::<f64, _>("golden", |case| {
        let problem = case.problem().unwrap();
        let result =
            ricemath_optim_small::golden(|x| problem.f1(x), case.a(), case.b(), &case.options())?;
        Ok(common::Outcome {
            values: vec![result.x, result.value],
            evals: Some(result.evaluations),
        })
    });
}
