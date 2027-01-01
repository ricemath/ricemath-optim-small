//! The `_ratio`, `_i64` and `_f32` forms of the C library against the plain functions and the list.
#![cfg(test)]
use core::ffi::c_void;
use core::ptr;
use ricemath_optim_small_capi::*;

const LIST: &str = include_str!("../../docs/number-forms.tsv");
const HEADER: &str = include_str!("../include/ricemath_optimsmall.h");
const PAGE: &str = include_str!("../../docs/c-api.md");

type Opts = RmOptimsmallOptions<f64>;
type Scalar = RmOptimsmallScalar<f64>;
type Bracket = RmOptimsmallBracket<f64>;
type Detail = RmOptimsmallErrorDetail;
type Search<A> = unsafe extern "C" fn(
    RmOptimsmallFn1<f64>,
    *mut c_void,
    A,
    A,
    *const Opts,
    *mut Scalar,
    *mut Detail,
) -> i32;
type Brack<A> = unsafe extern "C" fn(
    RmOptimsmallFn1<f64>,
    *mut c_void,
    A,
    A,
    *const Opts,
    *mut Bracket,
    *mut Detail,
) -> i32;
type Slope<A> = unsafe extern "C" fn(
    RmOptimsmallFn1<f64>,
    *mut c_void,
    A,
    *mut f64,
    *mut u32,
    *mut Detail,
) -> i32;

unsafe extern "C" fn parabola(x: f64, _ctx: *mut c_void) -> f64 {
    (x - 2.0) * (x - 2.0)
}
unsafe extern "C" fn parabola32(x: f32, _ctx: *mut c_void) -> f32 {
    (x - 2.0) * (x - 2.0)
}
unsafe extern "C" fn square(x: f64, _ctx: *mut c_void) -> f64 {
    x * x
}

fn options() -> Opts {
    let mut o = core::mem::MaybeUninit::<Opts>::uninit();
    // SAFETY: o is writable for one options struct; detail is null.
    let status = unsafe { rm_optimsmall_options_default(o.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
    // SAFETY: the successful call wrote every field.
    unsafe { o.assume_init() }
}
fn scalar() -> Scalar {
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
fn bracket() -> Bracket {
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
fn detail() -> Detail {
    RmOptimsmallErrorDetail {
        code: 0,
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
fn ratio(num: i64) -> RmRatio {
    RmRatio { num, den: 1 }
}

fn search<A>(f: Search<A>, a: A, b: A, d: Option<&mut Detail>) -> (i32, Scalar) {
    let (o, mut out) = (options(), scalar());
    let d = d.map_or(ptr::null_mut(), ptr::from_mut);
    // SAFETY: every pointer is valid for the call; the callback does not unwind.
    let status = unsafe {
        f(
            Some(parabola),
            ptr::null_mut(),
            a,
            b,
            &raw const o,
            &raw mut out,
            d,
        )
    };
    (status, out)
}
fn bracketing<A>(f: Brack<A>, a: A, b: A) -> (i32, Bracket) {
    let (o, mut out) = (options(), bracket());
    // SAFETY: every pointer is valid for the call; the callback does not unwind.
    let status = unsafe {
        f(
            Some(parabola),
            ptr::null_mut(),
            a,
            b,
            &raw const o,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    (status, out)
}
fn slope<A>(f: Slope<A>, x: A) -> (i32, f64, u32) {
    let (mut out, mut n) = (0.0, 0);
    // SAFETY: every pointer is valid for the call; the callback does not unwind.
    let status = unsafe {
        f(
            Some(square),
            ptr::null_mut(),
            x,
            &raw mut out,
            &raw mut n,
            ptr::null_mut(),
        )
    };
    (status, out, n)
}

#[test]
fn searches_match_the_plain_function() {
    let plain = [
        search(rm_optimsmall_golden, 0.0, 5.0, None),
        search(rm_optimsmall_brent_min, 0.0, 5.0, None),
    ];
    let by_ratio = [
        search(rm_optimsmall_golden_ratio, ratio(0), ratio(5), None),
        search(rm_optimsmall_brent_min_ratio, ratio(0), ratio(5), None),
    ];
    let half = RmRatio { num: 10, den: 2 };
    let by_fraction = [
        search(rm_optimsmall_golden_ratio, ratio(0), half, None),
        search(rm_optimsmall_brent_min_ratio, ratio(0), half, None),
    ];
    let by_int = [
        search(rm_optimsmall_golden_i64, 0, 5, None),
        search(rm_optimsmall_brent_min_i64, 0, 5, None),
    ];
    for i in 0..2 {
        assert_eq!(plain[i].0, 0);
        assert_eq!(plain[i], by_ratio[i]);
        assert_eq!(plain[i], by_fraction[i]);
        assert_eq!(plain[i], by_int[i]);
    }
}

#[test]
fn bracket_and_derivative_match_the_plain_function() {
    let plain = bracketing(rm_optimsmall_bracket_min, 5.0, 4.0);
    assert_eq!(plain.0, 0);
    assert_eq!(
        plain,
        bracketing(rm_optimsmall_bracket_min_ratio, ratio(5), ratio(4))
    );
    assert_eq!(plain, bracketing(rm_optimsmall_bracket_min_i64, 5, 4));
    let slope_plain = slope(rm_optimsmall_derivative_richardson, 2.0);
    assert_eq!(slope_plain.0, 0);
    assert_eq!(
        slope_plain,
        slope(rm_optimsmall_derivative_richardson_ratio, ratio(2))
    );
    assert_eq!(
        slope_plain,
        slope(rm_optimsmall_derivative_richardson_i64, 2)
    );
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
    let ok = {
        let f: RmOptimsmallFn1<f32> = Some(parabola32);
        // SAFETY: every pointer is valid for the call; the callback does not unwind.
        unsafe {
            rm_optimsmall_brent_min_f32(
                f,
                ptr::null_mut(),
                0.0,
                5.0,
                &raw const o,
                &raw mut out,
                ptr::null_mut(),
            )
        }
    };
    assert_eq!(ok, 0);
    assert!((out.x - 2.0).abs() < 1e-2);
    // 1e39 is above the range of f32: the value is infinity there.
    let big = f32::INFINITY;
    let f: RmOptimsmallFn1<f32> = Some(parabola32);
    // SAFETY: as above.
    let bad = unsafe {
        rm_optimsmall_brent_min_f32(
            f,
            ptr::null_mut(),
            big,
            5.0,
            &raw const o,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_ne!(bad, 0);
}

#[test]
fn an_integer_above_2_pow_53_is_an_error() {
    let exact: i64 = 1 << 53;
    assert_eq!(
        search(rm_optimsmall_golden_i64, 0, exact, None).0,
        0,
        "2^53 is exact"
    );
    let mut d = detail();
    let status = search(rm_optimsmall_golden_i64, 0, exact + 1, Some(&mut d)).0;
    assert_eq!(status, 1024 + 1, "an error at the fourth argument");
    assert_eq!(status, d.code);
    assert_eq!(d.field[0], i8::try_from(b'b').unwrap_or(0));
    assert_eq!(
        search(rm_optimsmall_golden_ratio, ratio(0), ratio(exact + 1), None).0,
        1025
    );
    assert_eq!(
        bracketing(rm_optimsmall_bracket_min_i64, 0, -exact - 1).0,
        1025
    );
    assert_eq!(
        slope(rm_optimsmall_derivative_richardson_i64, i64::MIN).0,
        769
    );
    assert_eq!(
        slope(rm_optimsmall_derivative_richardson_i64, i64::MAX).0,
        769
    );
}

#[test]
fn a_zero_denominator_is_an_error() {
    let zero = RmRatio { num: 1, den: 0 };
    assert_eq!(
        search(rm_optimsmall_brent_min_ratio, zero, ratio(5), None).0,
        769
    );
    assert_eq!(
        bracketing(rm_optimsmall_bracket_min_ratio, ratio(0), zero).0,
        1025
    );
    assert_eq!(
        slope(rm_optimsmall_derivative_richardson_ratio, zero).0,
        769
    );
}

/// Each form of the list is in the header, or the page names the function and says why not.
#[test]
fn every_form_of_the_list_is_there_or_the_page_says_why_not() {
    let mut seen = 0;
    for line in LIST.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if !HEADER.contains(&format!("rm_optimsmall_{}(", c[1])) {
            continue; // no C function for it
        }
        for (form, cell) in [("_f32", c[3]), ("_ratio", c[5]), ("_i64", c[6])] {
            let name = format!("rm_optimsmall_{}{form}(", c[1]);
            if cell == "-" {
                assert!(
                    !HEADER.contains(&name) || form == "_f32",
                    "{name} is there, the list has `-`"
                );
            } else {
                let said = PAGE.contains(&format!("`rm_optimsmall_{}`", c[1]))
                    && PAGE.contains("no number form here");
                assert!(
                    HEADER.contains(&name) || said,
                    "{name} is not there and the page is silent"
                );
                seen += 1;
            }
        }
    }
    assert!(seen >= 14, "the list has {seen} forms");
}
