//! Bounded Nelder-Mead: independent oracle replay and box invariants.

use ricemath_optim_small::nelder_mead::{nelder_mead, nelder_mead_bounded, nelder_mead_work_len};
use ricemath_optim_small::{Error, Float, Options};

#[test]
fn upper_start_reverses_step() {
    let mut x = [1.0_f64];
    let mut work = [0.0; 7];
    let mut seen = Vec::new();
    let result = nelder_mead_bounded(|v| { seen.push(v[0]); v[0] * v[0] },
        &mut x, &[0.0], &[1.0], &Options::default(), &mut work).unwrap();
    assert_eq!(seen[1].to_bits(), 0.95_f64.to_bits());
    assert!(seen.iter().all(|v| (0.0..=1.0).contains(v)));
    assert_eq!(usize::try_from(result.evaluations).unwrap(), seen.len());
}
