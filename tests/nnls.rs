//! Reference replay, optimality conditions and error checks for the NNLS functions.
use ricemath_optim_small::Error;
use ricemath_optim_small::nnls::{
    bounded_least_squares, nnls, nnls_covariance, nnls_weighted, nnls_with_sum_constraint,
    nnls_work_len,
};

const DATA: &str = include_str!("data/nnls.tsv");

fn nums(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn close(got: f64, want: f64, rel: f64, scale: f64) -> bool {
    (got - want).abs() <= rel * (want.abs() + scale)
}

/// Residual `b - A x` and the dual `w = A'(b - A x)`.
fn dual(a: &[f64], m: usize, n: usize, b: &[f64], x: &[f64]) -> Vec<f64> {
    let r: Vec<f64> = (0..m)
        .map(|i| b[i] - (0..n).map(|j| a[i * n + j] * x[j]).sum::<f64>())
        .collect();
    (0..n)
        .map(|j| (0..m).map(|i| a[i * n + j] * r[i]).sum())
        .collect()
}

fn scale_of(a: &[f64], m: usize, n: usize, b: &[f64]) -> f64 {
    let n1 = (0..n)
        .map(|j| (0..m).map(|i| a[i * n + j].abs()).sum::<f64>())
        .fold(0.0, f64::max);
    n1 * b.iter().fold(0.0_f64, |s, v| s.max(v.abs())).max(1.0)
}

fn check_kkt_nnls(a: &[f64], m: usize, n: usize, b: &[f64], x: &[f64]) {
    let w = dual(a, m, n, b, x);
    let sc = scale_of(a, m, n, b);
    for j in 0..n {
        assert!(x[j] >= 0.0, "x_j negative");
        if x[j] == 0.0 {
            assert!(w[j] <= 1e-9 * sc, "w_j {} > 0 at zero (scale {sc})", w[j]);
        } else {
            assert!(
                w[j].abs() <= 1e-9 * sc,
                "w_j {} != 0 at free (scale {sc})",
                w[j]
            );
        }
    }
}

#[test]
fn given_identity_when_b_has_negative_part_then_x_is_clipped() {
    let a = [1.0, 0.0, 0.0, 1.0];
    let mut x = [0.0_f64; 2];
    let mut work = [0.0; 16];
    let out = nnls(&a, 2, 2, &[1.0, -1.0], &mut x, &mut work).unwrap();
    assert_eq!(x, [1.0, 0.0]);
    assert_eq!(&work[..2], &[0.0, -1.0]);
    assert!((out.residual_norm - 1.0).abs() < 1e-15);
    assert_eq!(out.free_count, 1);
}

#[test]
fn given_positive_unconstrained_solution_when_nnls_then_same() {
    let a = [1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 20];
    let out = nnls(&a, 3, 2, &[1.0, 2.0, 4.0], &mut x, &mut work).unwrap();
    assert!(close(x[0], 0.833_333_333_333_333_4, 1e-14, 0.0));
    assert!(close(x[1], 1.5, 1e-14, 0.0));
    assert!(close(out.residual_norm, 0.408_248_290_463_863, 1e-13, 0.0));
}

#[test]
fn given_negative_unconstrained_part_when_nnls_then_clipped_with_dual() {
    let a = [1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 20];
    let out = nnls(&a, 3, 2, &[4.0, 2.0, 1.0], &mut x, &mut work).unwrap();
    assert!(close(x[0], 7.0 / 3.0, 1e-14, 0.0) && x[1] == 0.0);
    assert!(work[0].abs() < 1e-12 && close(work[1], -3.0, 1e-12, 0.0));
    assert!(close(out.residual_norm, 2.160_246_899_469_287, 1e-13, 0.0));
}

#[test]
fn given_generated_cases_when_nnls_then_matches_exact_and_conditions_hold() {
    let mut seen = 0;
    for line in DATA.lines().filter(|l| l.starts_with("nnls\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (m, n): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (a, b) = (nums(f[4]), nums(f[5]));
        let (want_x, want_w) = (nums(f[7]), nums(f[8]));
        let want_r: f64 = f[9].parse().unwrap();
        let mut x = vec![0.0; n];
        let mut work = vec![0.0; nnls_work_len(m, n)];
        let out = nnls(&a, m, n, &b, &mut x, &mut work).unwrap();
        let sc = scale_of(&a, m, n, &b);
        for j in 0..n {
            assert!(
                close(
                    x[j],
                    want_x[j],
                    1e-10,
                    1e-10 * want_x.iter().fold(1.0, |s: f64, v| s.max(v.abs()))
                ),
                "{} x[{j}] {} vs {}",
                f[1],
                x[j],
                want_x[j]
            );
            assert!((work[j] - want_w[j]).abs() <= 1e-9 * sc, "{} w[{j}]", f[1]);
        }
        assert!(
            (out.residual_norm - want_r).abs() <= 1e-10 * want_r + 1e-13 * sc,
            "{} residual {} vs {want_r}",
            f[1],
            out.residual_norm
        );
        check_kkt_nnls(&a, m, n, &b, &x);
        seen += 1;
    }
    assert_eq!(seen, 80);
}

#[test]
fn given_rank_deficient_matrix_when_nnls_then_error_or_conditions() {
    let mut seen = 0;
    for line in DATA.lines().filter(|l| l.starts_with("rankdef\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (a, b) = (nums(f[4]), nums(f[5]));
        let mut x = [0.0; 3];
        let mut work = [0.0; 64];
        match nnls(&a, 3, 3, &b, &mut x, &mut work) {
            Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "a"),
            Ok(_) => check_kkt_nnls(&a, 3, 3, &b, &x),
            Err(e) => panic!("unexpected {e}"),
        }
        seen += 1;
    }
    assert_eq!(seen, 5);
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 32).unwrap()) / 2_147_483_648.0 - 1.0
    }
}

#[test]
fn given_random_40_by_20_problems_when_nnls_then_conditions_hold() {
    let mut rng = Lcg(12345);
    let (m, n) = (40, 20);
    for _ in 0..20 {
        let a: Vec<f64> = (0..m * n).map(|_| rng.next()).collect();
        let b: Vec<f64> = (0..m).map(|_| 3.0 * rng.next()).collect();
        let mut x = vec![0.0; n];
        let mut work = vec![0.0; nnls_work_len(m, n)];
        nnls(&a, m, n, &b, &mut x, &mut work).unwrap();
        check_kkt_nnls(&a, m, n, &b, &x);
    }
}

#[test]
fn given_sigma_when_weighted_then_equals_prescaled_problem() {
    let a = [1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
    let b = [4.0, 2.0, 1.0];
    let sigma = [1.0, 2.0, 4.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 20];
    let out = nnls_weighted(&a, 3, 2, &b, &sigma, &mut x, &mut work).unwrap();
    let a2: Vec<f64> = (0..6).map(|k| a[k] / sigma[k / 2]).collect();
    let b2: Vec<f64> = (0..3).map(|i| b[i] / sigma[i]).collect();
    let mut y = [0.0; 2];
    let o2 = nnls(&a2, 3, 2, &b2, &mut y, &mut work).unwrap();
    assert!(close(x[0], y[0], 1e-13, 0.0) && close(x[1], y[1], 1e-13, 0.0));
    assert!(close(out.residual_norm, o2.residual_norm, 1e-13, 0.0));
}

#[test]
fn given_generated_bounds_when_bounded_then_matches_exact() {
    let mut seen = 0;
    for line in DATA.lines().filter(|l| l.starts_with("bounded\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (m, n): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (a, b) = (nums(f[4]), nums(f[5]));
        let (lo, hi) = f[6].split_once(';').unwrap();
        let (lo, hi) = (nums(lo), nums(hi));
        let (want_x, want_r) = (nums(f[7]), f[9].parse::<f64>().unwrap());
        let mut x = vec![0.0; n];
        let mut work = vec![0.0; nnls_work_len(m, n)];
        let out = bounded_least_squares(&a, m, n, &b, &lo, &hi, &mut x, &mut work)
            .unwrap_or_else(|e| panic!("{}: {e}", f[1]));
        let sc = scale_of(&a, m, n, &b) + 10.0;
        for j in 0..n {
            assert!(x[j] >= lo[j] && x[j] <= hi[j]);
            assert!(
                (x[j] - want_x[j]).abs() <= 1e-9 * (1.0 + want_x[j].abs()),
                "{} x[{j}] {} vs {}",
                f[1],
                x[j],
                want_x[j]
            );
            let w = work[j];
            if (x[j] - lo[j]).abs() <= 1e-12 && (x[j] - hi[j]).abs() > 1e-12 {
                assert!(w <= 1e-9 * sc, "{} lower w", f[1]);
            } else if (x[j] - hi[j]).abs() <= 1e-12 && (x[j] - lo[j]).abs() > 1e-12 {
                assert!(w >= -1e-9 * sc, "{} upper w", f[1]);
            } else {
                assert!(w.abs() <= 1e-9 * sc, "{} free w", f[1]);
            }
        }
        assert!(
            close(out.residual_norm, want_r, 1e-9, 1e-12),
            "{} residual",
            f[1]
        );
        seen += 1;
    }
    assert_eq!(seen, 3 + 9 + 27 + 81 + 243);
}

#[test]
fn given_infinite_bounds_when_bounded_then_unconstrained_solution() {
    let a = [1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 20];
    let inf = f64::INFINITY;
    bounded_least_squares(
        &a,
        3,
        2,
        &[4.0, 2.0, 1.0],
        &[-inf; 2],
        &[inf; 2],
        &mut x,
        &mut work,
    )
    .unwrap();
    assert!(close(x[0], 23.0 / 6.0, 1e-13, 0.0) && close(x[1], -1.5, 1e-13, 0.0));
}

#[test]
fn given_free_set_when_covariance_then_matches_hand_value_and_zero_rows() {
    // A = [[1,0],[0,1],[1,1]], x = (1, 0): P = {0}; A_P' A_P = 2; s^2 = 4 / 2.
    let a = [1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let mut cov = [9.0; 4];
    let mut work = [0.0; 8];
    nnls_covariance(&a, 3, 2, &[1.0, 0.0], 2.0, &mut cov, &mut work).unwrap();
    assert!(close(cov[0], 1.0, 1e-14, 0.0));
    assert_eq!(&cov[1..], &[0.0, 0.0, 0.0]);
    // both free: A'A = [[2,1],[1,2]], inverse = [[2,-1],[-1,2]]/3, s^2 = 3/(3-2)
    nnls_covariance(&a, 3, 2, &[1.0, 1.0], 3.0_f64.sqrt(), &mut cov, &mut work).unwrap();
    let want = [2.0, -1.0, -1.0, 2.0];
    for k in 0..4 {
        assert!(close(cov[k], want[k], 1e-13, 0.0));
    }
}

#[test]
fn given_total_when_sum_constraint_then_sum_holds_to_1e_6() {
    let a = [1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let mut x = [0.0_f64; 2];
    let mut work = [0.0; 40];
    nnls_with_sum_constraint(&a, 3, 2, &[0.9, 0.5, 1.2], 1.0, &mut x, &mut work).unwrap();
    assert!((x[0] + x[1] - 1.0).abs() < 1e-6);
    assert!(x[0] >= 0.0 && x[1] >= 0.0);
    assert!(x[0] > x[1]);
}

#[test]
fn given_f32_when_nnls_then_close_to_f64() {
    let a = [1.0_f32, 0.0, 1.0, 1.0, 1.0, 2.0];
    let mut x = [0.0_f32; 2];
    let mut work = [0.0_f32; 20];
    nnls(&a, 3, 2, &[4.0, 2.0, 1.0], &mut x, &mut work).unwrap();
    assert!((x[0] - 7.0 / 3.0).abs() < 1e-5 && x[1] == 0.0);
}

fn arg_name<T: core::fmt::Debug>(r: Result<T, Error<f64>>) -> &'static str {
    match r.unwrap_err() {
        Error::InvalidInput { name, .. } => name,
        e => panic!("unexpected {e}"),
    }
}

#[test]
fn given_invalid_input_when_called_then_names_the_argument() {
    let a = [1.0, 0.0, 0.0, 1.0];
    let b = [1.0, 1.0];
    let mut x = [0.0; 2];
    let mut work = [0.0; 64];
    assert_eq!(arg_name(nnls(&a, 0, 2, &b, &mut x, &mut work)), "m");
    assert_eq!(arg_name(nnls(&a, 2, 0, &b, &mut x, &mut work)), "n");
    let big = vec![0.0; 2 * 65];
    let mut xb = vec![0.0; 65];
    let mut wb = vec![0.0; nnls_work_len(2, 65)];
    assert_eq!(arg_name(nnls(&big, 2, 65, &b, &mut xb, &mut wb)), "n");
    assert_eq!(arg_name(nnls(&a, 2, 2, &b, &mut x, &mut work[..5])), "work");
    let nan = [f64::NAN, 0.0, 0.0, 1.0];
    assert_eq!(arg_name(nnls(&nan, 2, 2, &b, &mut x, &mut work)), "a");
    assert_eq!(
        arg_name(nnls(&a, 2, 2, &[f64::INFINITY, 0.0], &mut x, &mut work)),
        "b"
    );
    assert_eq!(
        arg_name(nnls_weighted(&a, 2, 2, &b, &[1.0, 0.0], &mut x, &mut work)),
        "sigma"
    );
    assert_eq!(
        arg_name(nnls_weighted(&a, 2, 2, &b, &[1.0, -1.0], &mut x, &mut work)),
        "sigma"
    );
    assert_eq!(
        arg_name(bounded_least_squares(
            &a,
            2,
            2,
            &b,
            &[0.0, 2.0],
            &[1.0, 1.0],
            &mut x,
            &mut work
        )),
        "lower"
    );
    assert_eq!(
        arg_name(nnls_with_sum_constraint(
            &a,
            2,
            2,
            &b,
            f64::NAN,
            &mut x,
            &mut work
        )),
        "total"
    );
    let mut cov = [0.0; 4];
    assert_eq!(
        arg_name(nnls_covariance(
            &a,
            2,
            2,
            &[1.0, 1.0],
            1.0,
            &mut cov,
            &mut work
        )),
        "m"
    );
    assert_eq!(
        arg_name(nnls_covariance(
            &a,
            2,
            2,
            &[1.0, 1.0],
            -1.0,
            &mut cov,
            &mut work
        )),
        "residual_norm"
    );
}
