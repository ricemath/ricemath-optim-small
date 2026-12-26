//! Replays the common reference file `tests/data/odr.tsv` through the C exports, with the Rust test tolerances.
#![cfg(test)]
use core::ffi::c_void;
use ricemath_optim_small_capi::*;
use std::collections::BTreeMap;

const DATA: &str = include_str!("../../tests/data/odr.tsv");

fn case(name: &str) -> BTreeMap<String, Vec<f64>> {
    let mut out = BTreeMap::new();
    for base in ["york", name] {
        for l in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let c: Vec<&str> = l.split('\t').collect();
            if c[0] == base {
                out.insert(
                    c[1].to_string(),
                    c[2].split(',').map(|v| v.parse().unwrap()).collect(),
                );
            }
        }
    }
    out
}

fn tight() -> RmOptimsmallOptions<f64> {
    RmOptimsmallOptions {
        xtol_abs: 1e-14,
        xtol_rel: 1e-14,
        ftol_abs: 0.0,
        ftol_rel: 1e-15,
        gtol: 1e-15,
        max_iter: 200,
        max_evals: 100_000,
    }
}

fn zero_out() -> RmOptimsmallOdr<f64> {
    RmOptimsmallOdr {
        s: 0.0,
        scale: 0.0,
        dof: 0,
        iterations: 0,
        evaluations: 0,
        stop: 0,
    }
}

fn zero_detail() -> RmOptimsmallErrorDetail {
    RmOptimsmallErrorDetail {
        code: -1,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn view<'a>(p: *const f64, n: usize) -> &'a [f64] {
    // SAFETY: the library passes a valid pointer for n values.
    unsafe { core::slice::from_raw_parts(p, n) }
}

fn view_mut<'a>(p: *mut f64, n: usize) -> &'a mut [f64] {
    // SAFETY: the library passes a valid unique pointer for n values.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}

unsafe extern "C" fn line_f(
    x: *const f64,
    m: usize,
    b: *const f64,
    p: usize,
    o: *mut f64,
    q: usize,
    _c: *mut c_void,
) {
    let (x, b, o) = (view(x, m), view(b, p), view_mut(o, q));
    o[0] = b[0] + b[1] * x[0];
}

unsafe extern "C" fn line_d(
    x: *const f64,
    m: usize,
    b: *const f64,
    p: usize,
    g: *mut f64,
    gl: usize,
    xd: *mut f64,
    xl: usize,
    _c: *mut c_void,
) {
    let (x, b, g, xd) = (view(x, m), view(b, p), view_mut(g, gl), view_mut(xd, xl));
    g[0] = 1.0;
    g[1] = x[0];
    xd[0] = b[1];
}

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1.0), "{a} vs {b}");
}

struct Run {
    code: i32,
    beta: Vec<f64>,
    out: RmOptimsmallOdr<f64>,
    detail: RmOptimsmallErrorDetail,
}

/// Calls the fixed-model export (model number) with the data of a case.
fn run_model(model: u32, f: &BTreeMap<String, Vec<f64>>, m: usize, p: usize) -> Run {
    let n = f["x"].len() / m;
    let empty = [0.0f64; 1];
    let (y, sy): (&[f64], &[f64]) = if m == 1 {
        (&f["y"], &f["sy"])
    } else {
        (&empty[..0], &empty[..0])
    };
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; n * m], vec![0.0; p * p]);
    let mut work = vec![0.0; rm_optimsmall_odr_work_len(n, p, m, 1)];
    let (mut out, mut detail, o) = (zero_out(), zero_detail(), tight());
    // SAFETY: all buffers live through the call and have the stated lengths.
    let code = unsafe {
        rm_optimsmall_odr_fit_model(
            model,
            n,
            f["x"].as_ptr(),
            n * m,
            y.as_ptr(),
            y.len(),
            f["sx"].as_ptr(),
            n * m,
            sy.as_ptr(),
            sy.len(),
            beta.as_mut_ptr(),
            beta.len(),
            delta.as_mut_ptr(),
            n * m,
            cov.as_mut_ptr(),
            p * p,
            &raw const o,
            work.as_mut_ptr(),
            work.len(),
            &raw mut out,
            &raw mut detail,
        )
    };
    Run {
        code,
        beta,
        out,
        detail,
    }
}

#[test]
fn given_the_york_data_when_odr_fit_is_called_through_c_then_it_matches_the_reference() {
    let f = case("york");
    let n = f["x"].len();
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; 4]);
    let mut work = vec![0.0; rm_optimsmall_odr_work_len(n, 2, 1, 1)];
    let (mut out, o) = (zero_out(), tight());
    // SAFETY: all buffers live through the call and have the stated lengths.
    let code = unsafe {
        rm_optimsmall_odr_fit(
            Some(line_f),
            Some(line_d),
            core::ptr::null_mut(),
            n,
            1,
            1,
            f["x"].as_ptr(),
            n,
            f["y"].as_ptr(),
            n,
            f["sx"].as_ptr(),
            n,
            f["sy"].as_ptr(),
            n,
            beta.as_mut_ptr(),
            2,
            delta.as_mut_ptr(),
            n,
            cov.as_mut_ptr(),
            4,
            &raw const o,
            work.as_mut_ptr(),
            work.len(),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    near(beta[0], f["beta"][0], 1e-9);
    near(beta[1], f["beta"][1], 1e-9);
    near(out.s, f["s"][0], 1e-9);
    assert_eq!(out.dof, (n - 2) as u64);
}

#[test]
fn given_a_short_work_slice_when_odr_fit_is_called_then_status_is_invalid_input_with_detail() {
    let f = case("york");
    let n = f["x"].len();
    let mut beta = f["start"].clone();
    let (mut delta, mut cov, mut work) = (vec![0.0; n], vec![0.0; 4], vec![0.0; 3]);
    let (mut out, mut detail, o) = (zero_out(), zero_detail(), tight());
    // SAFETY: all buffers live through the call and have the stated lengths.
    let code = unsafe {
        rm_optimsmall_odr_fit(
            Some(line_f),
            Some(line_d),
            core::ptr::null_mut(),
            n,
            1,
            1,
            f["x"].as_ptr(),
            n,
            f["y"].as_ptr(),
            n,
            f["sx"].as_ptr(),
            n,
            f["sy"].as_ptr(),
            n,
            beta.as_mut_ptr(),
            2,
            delta.as_mut_ptr(),
            n,
            cov.as_mut_ptr(),
            4,
            &raw const o,
            work.as_mut_ptr(),
            work.len(),
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(rm_optimsmall_error_kind(code), RM_OPTIMSMALL_INVALID_INPUT);
    assert_eq!(detail.code, code);
}

#[test]
fn given_the_york_data_when_the_fixed_line_model_is_used_then_it_matches_the_reference() {
    let f = case("york");
    let r = run_model(0, &f, 1, 2);
    assert_eq!(r.code, 0);
    near(r.beta[0], f["beta"][0], 1e-9);
    near(r.beta[1], f["beta"][1], 1e-9);
    near(r.out.s, f["s"][0], 1e-9);
}

#[test]
fn given_an_unknown_model_number_when_the_fixed_model_export_is_called_then_status_is_invalid_input()
 {
    let f = case("york");
    let r = run_model(9, &f, 1, 2);
    assert_eq!(
        rm_optimsmall_error_kind(r.code),
        RM_OPTIMSMALL_INVALID_INPUT
    );
    assert_eq!(r.detail.code, r.code);
}

#[test]
fn given_points_near_a_circle_when_the_fixed_circle_model_is_used_then_it_matches_the_reference() {
    let f = case("circle");
    let r = run_model(4, &f, 2, 3);
    assert_eq!(r.code, 0);
    for k in 0..3 {
        near(r.beta[k], f["beta"][k], 1e-6);
    }
    near(r.out.s, f["s"][0], 1e-6);
}
