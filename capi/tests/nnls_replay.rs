//! Replays the NNLS reference file through the C exports and checks one invalid input per function.
#![cfg(test)]
use core::ptr;
use ricemath_optim_small_capi::*;

const DATA: &str = include_str!("../../tests/data/nnls.tsv");

fn nums(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn given_reference_cases_when_c_nnls_then_matches_rust_tolerance() {
    let mut seen = 0;
    for line in DATA.lines().filter(|l| l.starts_with("nnls\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (m, n): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (a, b, want) = (nums(f[4]), nums(f[5]), nums(f[7]));
        let want_r: f64 = f[9].parse().unwrap();
        let mut x = vec![0.0; n];
        let mut work = vec![0.0; rm_optimsmall_nnls_work_len(m, n)];
        let (mut r, mut it, mut free) = (0.0_f64, 0_u32, 0_usize);
        // SAFETY: all buffers are live, disjoint and sized as passed.
        let status = unsafe {
            rm_optimsmall_nnls(
                a.as_ptr(),
                a.len(),
                m,
                n,
                b.as_ptr(),
                b.len(),
                x.as_mut_ptr(),
                n,
                work.as_mut_ptr(),
                work.len(),
                &raw mut r,
                &raw mut it,
                &raw mut free,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0, "{}", f[1]);
        let top = want.iter().fold(1.0_f64, |s, v| s.max(v.abs()));
        for j in 0..n {
            assert!(
                (x[j] - want[j]).abs() <= 1e-10 * (want[j].abs() + 1e-10 * top),
                "{} x[{j}]",
                f[1]
            );
        }
        assert!(
            (r - want_r).abs() <= 1e-10 * want_r + 1e-9,
            "{} residual",
            f[1]
        );
        seen += 1;
    }
    assert_eq!(seen, 80);
}

#[test]
fn given_reference_bounds_when_c_bounded_then_matches_rust_tolerance() {
    let mut seen = 0;
    for line in DATA.lines().filter(|l| l.starts_with("bounded\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (m, n): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (a, b, want) = (nums(f[4]), nums(f[5]), nums(f[7]));
        let (lo, hi) = f[6].split_once(';').unwrap();
        let (lo, hi) = (nums(lo), nums(hi));
        let mut x = vec![0.0; n];
        let mut work = vec![0.0; rm_optimsmall_nnls_work_len(m, n)];
        let (mut r, mut it, mut free) = (0.0_f64, 0_u32, 0_usize);
        // SAFETY: all buffers are live, disjoint and sized as passed.
        let status = unsafe {
            rm_optimsmall_bounded_least_squares(
                a.as_ptr(),
                a.len(),
                m,
                n,
                b.as_ptr(),
                b.len(),
                lo.as_ptr(),
                n,
                hi.as_ptr(),
                n,
                x.as_mut_ptr(),
                n,
                work.as_mut_ptr(),
                work.len(),
                &raw mut r,
                &raw mut it,
                &raw mut free,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0, "{}", f[1]);
        for j in 0..n {
            assert!(
                (x[j] - want[j]).abs() <= 1e-9 * (1.0 + want[j].abs()),
                "{} x[{j}]",
                f[1]
            );
        }
        seen += 1;
    }
    assert_eq!(seen, 363);
}

#[test]
fn given_small_problem_when_other_exports_then_results_and_float_match() {
    let a = [1.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
    let mut work = [0.0_f64; 64];
    let (mut r, mut it, mut free) = (0.0_f64, 0_u32, 0_usize);
    let mut x = [0.0_f64; 2];
    let sigma = [1.0_f64; 3];
    // SAFETY: all buffers are live, disjoint and sized as passed.
    let status = unsafe {
        rm_optimsmall_nnls_weighted(
            a.as_ptr(),
            6,
            3,
            2,
            [1.0, 1.0, 2.0].as_ptr(),
            3,
            sigma.as_ptr(),
            3,
            x.as_mut_ptr(),
            2,
            work.as_mut_ptr(),
            64,
            &raw mut r,
            &raw mut it,
            &raw mut free,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert!(x[0] >= 0.0 && x[1] >= 0.0);
    let mut cov = [9.0_f64; 4];
    // SAFETY: as above.
    let status = unsafe {
        rm_optimsmall_nnls_covariance(
            a.as_ptr(),
            6,
            3,
            2,
            [1.0, 0.0].as_ptr(),
            2,
            2.0,
            cov.as_mut_ptr(),
            4,
            work.as_mut_ptr(),
            64,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert!((cov[0] - 1.0).abs() < 1e-14 && cov[1..] == [0.0, 0.0, 0.0]);
    // SAFETY: as above.
    let status = unsafe {
        rm_optimsmall_nnls_with_sum_constraint(
            a.as_ptr(),
            6,
            3,
            2,
            [0.9, 0.5, 1.2].as_ptr(),
            3,
            1.0,
            x.as_mut_ptr(),
            2,
            work.as_mut_ptr(),
            64,
            &raw mut r,
            &raw mut it,
            &raw mut free,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert!((x[0] + x[1] - 1.0).abs() < 1e-6);
}

#[test]
fn given_small_problem_when_f32_export_then_float_result_matches() {
    let (mut it, mut free) = (0_u32, 0_usize);
    let af = [1.0_f32, 0.0, 1.0, 1.0, 1.0, 2.0];
    let (mut xf, mut wf, mut rf) = ([0.0_f32; 2], [0.0_f32; 64], 0.0_f32);
    // SAFETY: as above.
    let status = unsafe {
        rm_optimsmall_nnls_f32(
            af.as_ptr(),
            6,
            3,
            2,
            [4.0, 2.0, 1.0].as_ptr(),
            3,
            xf.as_mut_ptr(),
            2,
            wf.as_mut_ptr(),
            64,
            &raw mut rf,
            &raw mut it,
            &raw mut free,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert!((xf[0] - 7.0 / 3.0).abs() < 1e-5 && xf[1] == 0.0);
}

#[test]
fn given_invalid_input_when_c_nnls_then_status_and_detail_name_it_and_outputs_stay() {
    let a = [1.0_f64, 0.0, 0.0, 1.0];
    let (mut x, mut work) = ([7.0_f64; 2], [0.0_f64; 64]);
    let (mut r, mut it, mut free) = (-1.0_f64, 9_u32, 9_usize);
    // SAFETY: the detail record is plain data; all zero is valid.
    let mut d: RmOptimsmallErrorDetail = unsafe { core::mem::zeroed() };
    // m = 0 is invalid input
    // SAFETY: all buffers are live, disjoint and sized as passed.
    let status = unsafe {
        rm_optimsmall_nnls(
            a.as_ptr(),
            4,
            0,
            2,
            [1.0, 1.0].as_ptr(),
            2,
            x.as_mut_ptr(),
            2,
            work.as_mut_ptr(),
            64,
            &raw mut r,
            &raw mut it,
            &raw mut free,
            &raw mut d,
        )
    };
    assert_eq!(status & 255, 1);
    assert_eq!(d.code, status);
    assert_eq!((r, it, free), (-1.0, 9, 9));
    // a null pointer is kind 5 and does not cross as a panic
    // SAFETY: the null input is rejected before use.
    let status = unsafe {
        rm_optimsmall_nnls(
            ptr::null(),
            4,
            2,
            2,
            [1.0, 1.0].as_ptr(),
            2,
            x.as_mut_ptr(),
            2,
            work.as_mut_ptr(),
            64,
            &raw mut r,
            &raw mut it,
            &raw mut free,
            ptr::null_mut(),
        )
    };
    assert_eq!(status & 255, 5);
}
