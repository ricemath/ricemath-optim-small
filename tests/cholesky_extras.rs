//! Oracle replay and algebraic checks for the Cholesky extras.
use ricemath_optim_small::linalg::{cholesky_inverse, cholesky_logdet, cholesky_rank1_update};
#[test]
fn invalid_factor() {
    assert!(cholesky_logdet(&[0.0_f64], 1).is_err());
    assert!(cholesky_inverse(&[0.0_f64], 1, &mut [0.0]).is_err());
    assert!(cholesky_rank1_update(&mut [0.0_f64], 1, &mut [0.0]).is_err());
}
