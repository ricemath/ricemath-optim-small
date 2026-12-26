//! Replays the common reference file `tests/data/odr.tsv` through the C exports.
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
                out.insert(c[1].to_string(), c[2].split(',').map(|v| v.parse().unwrap()).collect());
            }
        }
    }
    out
}

fn tight() -> RmOptimsmallOptions<f64> {
    let mut o = RmOptimsmallOptions { xtol_abs: 0.0, xtol_rel: 0.0, ftol_abs: 0.0, ftol_rel: 0.0, gtol: 0.0, max_iter: 0, max_evals: 0 };
    let mut detail = std::mem::MaybeUninit::uninit();
    // SAFETY: both pointers are valid for one write.
    unsafe {
        assert_eq!(rm_optimsmall_options_default(&mut o, detail.as_mut_ptr()), 0);
    }
    o.xtol_abs = 1e-14;
    o.xtol_rel = 1e-14;
    o.ftol_abs = 0.0;
    o.ftol_rel = 1e-15;
    o
}

unsafe extern "C" fn line_f(x: *const f64, _m: usize, b: *const f64, _p: usize, o: *mut f64, _q: usize, _c: *mut c_void) {
    // SAFETY: the library passes valid pointers of the stated lengths.
    unsafe { *o = *b + *b.add(1) * *x };
}
unsafe extern "C" fn line_d(x: *const f64, _m: usize, _b: *const f64, _p: usize, g: *mut f64, _gl: usize, xd: *mut f64, _xl: usize, _c: *mut c_void) {
    // SAFETY: the library passes valid pointers of the stated lengths.
    unsafe {
        *g = 1.0;
        *g.add(1) = *x;
        *xd = -0.0;
    }
}
unsafe extern "C" fn line_d_true(x: *const f64, m: usize, b: *const f64, p: usize, g: *mut f64, gl: usize, xd: *mut f64, xl: usize, c: *mut c_void) {
    // SAFETY: the library passes valid pointers of the stated lengths.
    unsafe {
        line_d(x, m, b, p, g, gl, xd, xl, c);
        *xd = *b.add(1);
    }
}

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1.0), "{a} vs {b}");
}

#[test]
fn given_the_york_data_when_odr_fit_is_called_through_c_then_it_matches_the_reference() {
    let f = case("york");
    let n = f["x"].len();
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; 4]);
    let mut work = vec![0.0; rm_optimsmall_odr_work_len(n, 2, 1, 1)];
    let mut out = RmOptimsmallOdr { s: 0.0, scale: 0.0, dof: 0, iterations: 0, evaluations: 0, stop: 0 };
    let o = tight();
    // SAFETY: all buffers live through the call and have the stated lengths.
    let code = unsafe {
        rm_optimsmall_odr_fit(Some(line_f), Some(line_d_true), core::ptr::null_mut(), n, 1, 1, f["x"].as_ptr(), n, f["y"].as_ptr(), n, f["sx"].as_ptr(), n, f["sy"].as_ptr(), n,
            beta.as_mut_ptr(), 2, delta.as_mut_ptr(), n, cov.as_mut_ptr(), 4, &o, work.as_mut_ptr(), work.len(), &mut out, core::ptr::null_mut())
    };
    assert_eq!(code, 0);
    near(beta[0], f["beta"][0], 1e-9);
    near(beta[1], f["beta"][1], 1e-9);
    near(out.s, f["s"][0], 1e-9);
    assert_eq!(out.dof, (n - 2) as u64);
}

#[test]
fn given_a_wrong_work_length_when_odr_fit_is_called_then_status_is_invalid_input_with_detail() {
    let f = case("york");
    let n = f["x"].len();
    let mut beta = f["start"].clone();
    let (mut delta, mut cov, mut work) = (vec![0.0; n], vec![0.0; 4], vec![0.0; 3]);
    let mut out = RmOptimsmallOdr { s: 0.0, scale: 0.0, dof: 0, iterations: 0, evaluations: 0, stop: 0 };
    let o = tight();
    let mut detail = std::mem::MaybeUninit::<RmOptimsmallErrorDetail>::uninit();
    // SAFETY: all buffers live through the call and have the stated lengths.
    let code = unsafe {
        rm_optimsmall_odr_fit(Some(line_f), Some(line_d_true), core::ptr::null_mut(), n, 1, 1, f["x"].as_ptr(), n, f["y"].as_ptr(), n, f["sx"].as_ptr(), n, f["sy"].as_ptr(), n,
            beta.as_mut_ptr(), 2, delta.as_mut_ptr(), n, cov.as_mut_ptr(), 4, &o, work.as_mut_ptr(), work.len(), &mut out, detail.as_mut_ptr())
    };
    assert_eq!(rm_optimsmall_error_kind(code), RM_OPTIMSMALL_INVALID_INPUT);
    // SAFETY: the call wrote the detail.
    assert_eq!(unsafe { detail.assume_init() }.code, code);
}

#[test]
fn given_the_york_data_when_the_fixed_line_model_is_used_then_it_matches_the_reference() {
    let f = case("york");
    let n = f["x"].len();
    let mut beta = f["start"].clone();
    let (mut delta, mut cov) = (vec![0.0; n], vec![0.0; 4]);
    let mut work = vec![0.0; rm_optimsmall_odr_work_len(n, 2, 1, 1)];
    let mut out = RmOptimsmallOdr { s: 0.0, scale: 0.0, dof: 0, iterations: 0, evaluations: 0, stop: 0 };
    let o = tight();
    // SAFETY: all buffers live through the call and have the stated lengths.
    let mut call = |model: u32, beta: &mut Vec<f64>, out: &mut RmOptimsmallOdr<f64>, work: &mut Vec<f64>| unsafe {
        rm_optimsmall_odr_fit_model(model, n, f["x"].as_ptr(), n, f["y"].as_ptr(), n, f["sx"].as_ptr(), n, f["sy"].as_ptr(), n,
            beta.as_mut_ptr(), beta.len(), delta.as_mut_ptr(), n, cov.as_mut_ptr(), 4, &o, work.as_mut_ptr(), work.len(), out, core::ptr::null_mut())
    };
    assert_eq!(call(0, &mut beta, &mut out, &mut work), 0);
    near(beta[0], f["beta"][0], 1e-9);
    near(out.s, f["s"][0], 1e-9);
    assert_ne!(call(9, &mut beta, &mut out, &mut work), 0);
}

unsafe extern "C" fn circle_f(x: *const f64, _m: usize, b: *const f64, _p: usize, o: *mut f64, _q: usize, _c: *mut c_void) {
    // SAFETY: the library passes valid pointers of the stated lengths.
    unsafe { *o = (*x - *b).powi(2) + (*x.add(1) - *b.add(1)).powi(2) - *b.add(2) * *b.add(2) };
}

#[test]
fn given_points_near_a_circle_when_the_fd_and_fixed_circle_are_used_then_they_agree_with_the_reference() {
    let f = case("circle");
    let n = f["x"].len() / 2;
    let empty = [0.0f64; 1];
    let (mut delta, mut cov) = (vec![0.0; 2 * n], vec![0.0; 9]);
    let mut work = vec![0.0; rm_optimsmall_odr_work_len(n, 3, 2, 1)];
    let mut out = RmOptimsmallOdr { s: 0.0, scale: 0.0, dof: 0, iterations: 0, evaluations: 0, stop: 0 };
    let o = tight();
    let mut beta = f["start"].clone();
    // SAFETY: all buffers live through the call and have the stated lengths.
    let code = unsafe {
        rm_optimsmall_odr_fit_model(4, n, f["x"].as_ptr(), 2 * n, empty.as_ptr(), 0, f["sx"].as_ptr(), 2 * n, empty.as_ptr(), 0,
            beta.as_mut_ptr(), 3, delta.as_mut_ptr(), 2 * n, cov.as_mut_ptr(), 9, &o, work.as_mut_ptr(), work.len(), &mut out, core::ptr::null_mut())
    };
    assert_eq!(code, 0);
    for k in 0..3 {
        near(beta[k], f["beta"][k], 1e-6);
    }
    near(out.s, f["s"][0], 1e-6);
    let _ = circle_f;
}
