//! Oracle replay and algebraic checks for the Cholesky extras.
mod common;
use ricemath_optim_small::linalg::{
    cholesky_factor, cholesky_inverse, cholesky_logdet, cholesky_rank1_update, cholesky_solve,
};
use ricemath_optim_small::{Error, Float};
fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(,).map(|v| T::from_f64(v.parse().unwrap())).collect()
}
fn error_row<T: Float>(case: &str) {
    let mut l = vec![T::ONE];
    let mut v = vec![T::ONE];
    let mut out = vec![T::NAN];
    let n = match case { "n" => 0, "overflow" => usize::MAX, _ => 1 };
    match case {
        "l" => l.clear(),
        "pivot_zero" => l[0] = T::ZERO,
        "pivot_negative" => l[0] = -T::ONE,
        "pivot_nan" => l[0] = T::NAN,
        "out" => out.clear(),
        "v" => v.clear(),
        "v_nan" => v[0] = T::NAN,
        "v_inf" => v[0] = T::INFINITY,
        _ => (),
    }
    let before: Vec<_> = l.iter().map(|x| x.to_f64().to_bits()).collect();
    let want = if case.starts_with("v") { "v" } else if case == "out" { "out" }
        else if case == "n" { "n" } else { "l" };
    let mut errors = Vec::new();
    if want != "v" && want != "out" { errors.push(cholesky_logdet(&l, n).map(|_| ())); }
    if want != "v" { errors.push(cholesky_inverse(&l, n, &mut out)); }
    if want != "out" { errors.push(cholesky_rank1_update(&mut l, n, &mut v)); }
    for error in errors { assert!(matches!(error, Err(Error::InvalidInput { name, .. }) if name == want)); }
    assert_eq!(before, l.iter().map(|x| x.to_f64().to_bits()).collect::<Vec<_>>());
    assert!(out.iter().all(|x| x.is_nan()));
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with(#)).skip(1) {
        let row: Vec<_> = line.split(t).collect();
        if row[0] == "error" { error_row::<T>(row[1]); counts[1] += 1; continue; }
        let input: Vec<_> = row[2].split(
