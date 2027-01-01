//! The `_ratio`, `_i64` and `_f32` forms of the C library against the plain functions and the list.
#![cfg(test)]
use core::ffi::c_void;
use core::ptr;
use ricemath_optim_small_capi::*;

const LIST: &str = include_str!("../../docs/number-forms.tsv");
const HEADER: &str = include_str!("../include/ricemath_optimsmall.h");
const PAGE: &str = include_str!("../../docs/c-api.md");

unsafe extern "C" fn parabola(x: f64, _ctx: *mut c_void) -> f64 {
    (x - 2.0) * (x - 2.0)
}
unsafe extern "C" fn parabola32(x: f32, _ctx: *mut c_void) -> f32 {
    (x - 2.0) * (x - 2.0)
}
unsafe extern "C" fn square(x: f64, _ctx: *mut c_void) -> f64 {
    x * x
}

fn options() -> RmOptimsmallOptions<f64> {
    let mut o = core::mem::MaybeUninit::<RmOptimsmallOptions<f64>>::uninit();
    // SAFETY: o is writable; detail is null.
    assert_eq!(
        unsafe { rm_optimsmall_options_default(o.as_mut_ptr(), ptr::null_mut()) },
        0
    );
    // SAFETY: the call above wrote every field.
    unsafe { o.assume_init() }
}
fn scalar() -> RmOptimsmallScalar<f64> {
    RmOptimsmallScalar {
        x: 0.0,
        value: 0.0,
        lo: 0.0,
        hi: 0.0,
        iterations: 0,
        evaluations: 0,
        stop: 0,
    }
}
fn bracket() -> RmOptimsmallBracket<f64> {
    RmOptimsmallBracket {
        a: 0.0,
        b: 0.0,
        c: 0.0,
        fa: 0.0,
        fb: 0.0,
        fc: 0.0,
        evaluations: 0,
    }
}
fn ratio(num: i64) -> RmRatio {
    RmRatio { num, den: 1 }
}

type Search = unsafe extern "C" fn(
    RmOptimsmallFn1<f64>,
    *mut c_void,
    f64,
    f64,
    *const RmOptimsmallOptions<f64>,
    *mut RmOptimsmallScalar<f64>,
    *mut RmOptimsmallErrorDetail,
) -> i32;
type SearchRatio = unsafe extern "C" fn(
    RmOptimsmallFn1<f64>,
    *mut c_void,
    RmRatio,
    RmRatio,
    *const RmOptimsmallOptions<f64>,
    *mut RmOptimsmallScalar<f64>,
    *mut RmOptimsmallErrorDetail,
) -> i32;
type SearchInt = unsafe extern "C" fn(
    RmOptimsmallFn1<f64>,
    *mut c_void,
    i64,
    i64,
    *const RmOptimsmallOptions<f64>,
    *mut RmOptimsmallScalar<f64>,
    *mut RmOptimsmallErrorDetail,
) -> i32;

#[test]
fn searches_match_the_plain_function() {
    let o = options();
    let forms: [(Search, SearchRatio, SearchInt); 2] = [
        (
            rm_optimsmall_golden,
            rm_optimsmall_golden_ratio,
            rm_optimsmall_golden_i64,
        ),
        (
            rm_optimsmall_brent_min,
            rm_optimsmall_brent_min_ratio,
            rm_optimsmall_brent_min_i64,
        ),
    ];
    for (plain, by_ratio, by_int) in forms {
        let (mut p, mut r, mut i) = (scalar(), scalar(), scalar());
        // SAFETY: every pointer is valid for the call; the callback does not unwind.
        unsafe {
            assert_eq!(
                plain(
                    Some(parabola),
                    ptr::null_mut(),
                    0.0,
                    5.0,
                    &raw const o,
                    &raw mut p,
                    ptr::null_mut()
                ),
                0
            );
            assert_eq!(
                by_ratio(
                    Some(parabola),
                    ptr::null_mut(),
                    ratio(0),
                    ratio(5),
                    &raw const o,
                    &raw mut r,
                    ptr::null_mut()
                ),
                0
            );
            assert_eq!(
                by_int(
                    Some(parabola),
                    ptr::null_mut(),
                    0,
                    5,
                    &raw const o,
                    &raw mut i,
                    ptr::null_mut()
                ),
                0
            );
        }
        assert_eq!(p, r);
        assert_eq!(p, i);
        // SAFETY: as above, with a ratio 0/5 + 10/2 = the same interval as 0 and 5.
        let half = RmRatio { num: 10, den: 2 };
        unsafe {
            assert_eq!(
                by_ratio(
                    Some(parabola),
                    ptr::null_mut(),
                    ratio(0),
                    half,
                    &raw const o,
                    &raw mut r,
                    ptr::null_mut()
                ),
                0
            );
        }
        assert_eq!(p, r);
    }
}

#[test]
fn bracket_and_derivative_match_the_plain_function() {
    let o = options();
    let (mut p, mut r, mut i) = (bracket(), bracket(), bracket());
    let (mut dp, mut dr, mut di) = (0.0_f64, 0.0_f64, 0.0_f64);
    let (mut n, mut m, mut k) = (0_u32, 0_u32, 0_u32);
    // SAFETY: every pointer is valid for the call; the callbacks do not unwind.
    unsafe {
        assert_eq!(
            rm_optimsmall_bracket_min(
                Some(parabola),
                ptr::null_mut(),
                5.0,
                4.0,
                &raw const o,
                &raw mut p,
                ptr::null_mut()
            ),
            0
        );
        assert_eq!(
            rm_optimsmall_bracket_min_ratio(
                Some(parabola),
                ptr::null_mut(),
                ratio(5),
                ratio(4),
                &raw const o,
                &raw mut r,
                ptr::null_mut()
            ),
            0
        );
        assert_eq!(
            rm_optimsmall_bracket_min_i64(
                Some(parabola),
                ptr::null_mut(),
                5,
                4,
                &raw const o,
                &raw mut i,
                ptr::null_mut()
            ),
            0
        );
        assert_eq!(
            rm_optimsmall_derivative_richardson(
                Some(square),
                ptr::null_mut(),
                2.0,
                &raw mut dp,
                &raw mut n,
                ptr::null_mut()
            ),
            0
        );
        assert_eq!(
            rm_optimsmall_derivative_richardson_ratio(
                Some(square),
                ptr::null_mut(),
                ratio(2),
                &raw mut dr,
                &raw mut m,
                ptr::null_mut()
            ),
            0
        );
        assert_eq!(
            rm_optimsmall_derivative_richardson_i64(
                Some(square),
                ptr::null_mut(),
                2,
                &raw mut di,
                &raw mut k,
                ptr::null_mut()
            ),
            0
        );
    }
    assert_eq!(p, r);
    assert_eq!(p, i);
    assert_eq!(dp.to_bits(), dr.to_bits());
    assert_eq!(dp.to_bits(), di.to_bits());
    assert_eq!((n, n), (m, k));
}

#[test]
fn f32_forms_match_and_reject_a_value_above_the_range() {
    let o = RmOptimsmallOptions::<f32> {
        xtol_abs: 1e-6,
        xtol_rel: 1e-6,
        ftol_abs: 1e-9,
        ftol_rel: 1e-9,
        gtol: 1e-6,
        max_iter: 200,
        max_evals: 2000,
    };
    let mut out = RmOptimsmallScalar::<f32> {
        x: 0.0,
        value: 0.0,
        lo: 0.0,
        hi: 0.0,
        iterations: 0,
        evaluations: 0,
        stop: 0,
    };
    // SAFETY: every pointer is valid for the call; the callback does not unwind.
    unsafe {
        assert_eq!(
            rm_optimsmall_brent_min_f32(
                Some(parabola32),
                ptr::null_mut(),
                0.0,
                5.0,
                &raw const o,
                &raw mut out,
                ptr::null_mut()
            ),
            0
        );
        assert!((out.x - 2.0).abs() < 1e-2);
        // 1e39 is above the range of f32 and becomes infinity.
        let big = 1e39_f64 as f32;
        assert_ne!(
            rm_optimsmall_brent_min_f32(
                Some(parabola32),
                ptr::null_mut(),
                big,
                5.0,
                &raw const o,
                &raw mut out,
                ptr::null_mut()
            ),
            0
        );
    }
}

#[test]
fn an_integer_above_2_pow_53_and_a_zero_denominator_are_errors() {
    let o = options();
    let mut out = scalar();
    let mut d = RmOptimsmallErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    let exact: i64 = 1 << 53;
    // SAFETY: every pointer is valid for the call; the callback does not unwind.
    unsafe {
        assert_eq!(
            rm_optimsmall_golden_i64(
                Some(parabola),
                ptr::null_mut(),
                0,
                exact,
                &raw const o,
                &raw mut out,
                &raw mut d
            ),
            0,
            "2^53 is exact"
        );
        let status = rm_optimsmall_golden_i64(
            Some(parabola),
            ptr::null_mut(),
            0,
            exact + 1,
            &raw const o,
            &raw mut out,
            &raw mut d,
        );
        assert_eq!(
            status,
            1024 + 1,
            "2^53 + 1 is an error at the fourth argument"
        );
        assert_eq!(status, d.code);
        assert_eq!(d.field[0], b'b' as core::ffi::c_char);
        let zero = RmRatio { num: 1, den: 0 };
        assert_eq!(
            rm_optimsmall_brent_min_ratio(
                Some(parabola),
                ptr::null_mut(),
                zero,
                ratio(5),
                &raw const o,
                &raw mut out,
                &raw mut d
            ),
            768 + 1
        );
        assert_eq!(
            rm_optimsmall_bracket_min_ratio(
                Some(parabola),
                ptr::null_mut(),
                ratio(0),
                ratio(exact + 1),
                &raw const o,
                ptr::null_mut(),
                ptr::null_mut()
            ) & 255,
            1
        );
        let mut x = 0.0_f64;
        let mut n = 0_u32;
        assert_eq!(
            rm_optimsmall_derivative_richardson_i64(
                Some(square),
                ptr::null_mut(),
                i64::MIN,
                &raw mut x,
                &raw mut n,
                ptr::null_mut()
            ),
            769
        );
        assert_eq!(
            rm_optimsmall_derivative_richardson_i64(
                Some(square),
                ptr::null_mut(),
                i64::MAX,
                &raw mut x,
                &raw mut n,
                ptr::null_mut()
            ),
            769
        );
    }
}

/// Each form of the list is in the header, or the page names the function and says why not.
#[test]
fn every_form_of_the_list_is_there_or_the_page_says_why_not() {
    let mut seen = 0;
    for line in LIST.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let plain = format!("rm_optimsmall_{}(", c[1]);
        if !HEADER.contains(&plain) {
            continue; // no C function for it
        }
        for (form, cell) in [("_f32", c[3]), ("_ratio", c[5]), ("_i64", c[6])] {
            let name = format!("rm_optimsmall_{}{form}(", c[1]);
            if cell == "-" {
                assert!(
                    !HEADER.contains(&name) || form == "_f32",
                    "{name} is there but the list has `-`"
                );
            } else {
                let said = PAGE.contains(&format!("`rm_optimsmall_{}`", c[1]))
                    && PAGE.contains("no number form here");
                assert!(
                    HEADER.contains(&name) || said,
                    "missing {name}, and the page does not say why"
                );
                seen += 1;
            }
        }
    }
    assert!(seen >= 14, "the list has {seen} forms");
}
