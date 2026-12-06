//! Powell mutation regressions at the extrapolation equality boundary.

mod common;

use ricemath_optim_small::{Error, Options, powell, powell_work_len};

#[test]
fn equal_extrapolation_does_not_start_an_extra_line_search() {
    let mut options = Options::<f64>::default();
    options.ftol_rel = 0.0;
    options.ftol_abs = 0.0;
    options.max_iter = 1;
    let mut runs = Vec::new();
    for scale in [1.0_f64, f64::from_bits(2044_u64 << 52)] {
        let mut x = [0.0; 2];
        let mut work = vec![0.0; powell_work_len(2)];
        let mut samples = Vec::new();
        let result = powell(
            |v| {
                samples.push([v[0], v[1]]);
                let a = if (v[0] - 1.0).abs() < 0.25 { 0.0 } else { 1.0 };
                let b = if (v[1] - 1.0).abs() < 0.25 { 0.0 } else { 1.0 };
                (5.0 + a + b) * scale
            },
            &mut x,
            &options,
            &mut work,
        );
        let Error::IterationLimit { value, iterations, evaluations, .. } = result.unwrap_err() else {
            panic!("expected the single-iteration limit");
        };
        assert_eq!(iterations, 1);
        assert_eq!(value.to_bits(), (5.0 * scale).to_bits());
        assert_eq!(usize::try_from(evaluations).unwrap(), samples.len());
        runs.push((x, samples));
    }
    assert_eq!(runs[0], runs[1]);
}
