//! A thin C layer over the Rust crate, with no formulas or mutable state.
//! Status zero means success; other statuses encode an error kind and input position.
//! Output is written only on success. Optional detail is reset on every call and
//! carries core error data. Returned strings are static and must not be freed.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{c_char, c_void};
use ricemath_optim_small::{Bracket, Error, Float, Options, Scalar, Stop};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

macro_rules! codes {
    ($($name:ident = $value:expr, $doc:literal;)*) => { $(#[doc = $doc] pub const $name: i32 = $value;)* };
}
codes! {
    RM_OPTIMSMALL_OK = 0, "Success.";
    RM_OPTIMSMALL_INVALID_INPUT = 1, "An input is invalid.";
    RM_OPTIMSMALL_NON_FINITE_VALUE = 2, "A starting function value is not finite.";
    RM_OPTIMSMALL_ITERATION_LIMIT = 3, "An iteration or evaluation limit was reached.";
    RM_OPTIMSMALL_NOT_POSITIVE_DEFINITE = 4, "A matrix pivot is not positive.";
    RM_OPTIMSMALL_NULL_POINTER = 5, "A required pointer is null.";
    RM_OPTIMSMALL_PANIC = 6, "The Rust call panicked.";
    RM_OPTIMSMALL_UNKNOWN_ERROR = 7, "An unrecognized core error.";
    RM_OPTIMSMALL_STOP_TOLERANCE = 0, "The method tolerance was met.";
    RM_OPTIMSMALL_STOP_GRADIENT = 1, "The gradient tolerance was met.";
    RM_OPTIMSMALL_STOP_SMALL_STEP = 2, "The step was small.";
    RM_OPTIMSMALL_STOP_NO_PROGRESS = 3, "No new point could be made.";
    RM_OPTIMSMALL_STOP_UNKNOWN = 4, "An unrecognized stop reason.";
}
macro_rules! record {
    ($name:ident, $doc:literal, $($field:ident: $ty:ty => $text:literal),+ $(,)?) => {
        #[doc = $doc] #[repr(C)] #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> { $(#[doc = $text] pub $field: $ty,)+ }
    };
}
record!(RmOptimsmallOptions, "C tolerances and limits.", xtol_abs:T => "Absolute x tolerance.", xtol_rel:T => "Relative x tolerance.", ftol_abs:T => "Absolute value tolerance.", ftol_rel:T => "Relative value tolerance.", gtol:T => "Gradient tolerance.", max_iter:u32 => "Iteration limit.", max_evals:u32 => "Evaluation limit.");
record!(RmOptimsmallScalar, "C scalar result.", x:T => "Best point.", value:T => "Value at x.", lo:T => "Lower bracket end.", hi:T => "Upper bracket end.", iterations:u32 => "Iterations made.", evaluations:u32 => "Evaluations made.", stop:i32 => "Stop code.");
record!(RmOptimsmallBracket, "C downhill bracket.", a:T => "First end.", b:T => "Middle point.", c:T => "Other end.", fa:T => "Value at a.", fb:T => "Value at b.", fc:T => "Value at c.", evaluations:u32 => "Evaluations made.");
record!(RmOptimsmallDetail, "Optional error data.", x:T => "Best point, otherwise NaN.", value:T => "Best value, otherwise NaN.", iterations:u32 => "Iterations made, otherwise zero.", evaluations:u32 => "Evaluations made, otherwise zero.", column:u64 => "Failed pivot column, otherwise u64::MAX.");

/// Function value at `x`; `ctx` is passed unchanged. The callback must not unwind.
pub type RmOptimsmallFn1<T> = Option<unsafe extern "C" fn(x: T, ctx: *mut c_void) -> T>;

fn position(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|&s| s == name)
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .and_then(|offset| kind.checked_add(offset))
        .unwrap_or(kind)
}
/// Encodes an error kind and its input position; option fields name `options`.
pub fn error_code<T>(e: &Error<T>, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let name = match *name {
                "xtol_abs" | "xtol_rel" | "ftol_abs" | "ftol_rel" | "gtol" | "max_iter"
                | "max_evals" => "options",
                name => name,
            };
            position(RM_OPTIMSMALL_INVALID_INPUT, name, inputs)
        }
        Error::NonFiniteValue { .. } => RM_OPTIMSMALL_NON_FINITE_VALUE,
        Error::IterationLimit { .. } => RM_OPTIMSMALL_ITERATION_LIMIT,
        Error::NotPositiveDefinite { .. } => RM_OPTIMSMALL_NOT_POSITIVE_DEFINITE,
        _ => RM_OPTIMSMALL_UNKNOWN_ERROR,
    }
}
/// Copies C option fields into core defaults; the solver validates them.
pub fn options_of<T: Float>(o: &RmOptimsmallOptions<T>) -> Options<T> {
    let mut result = Options::default();
    result.xtol_abs = o.xtol_abs;
    result.xtol_rel = o.xtol_rel;
    result.ftol_abs = o.ftol_abs;
    result.ftol_rel = o.ftol_rel;
    result.gtol = o.gtol;
    result.max_iter = o.max_iter;
    result.max_evals = o.max_evals;
    result
}
/// Copies core options into the C layout.
pub fn options_values<T: Float>(o: &Options<T>) -> RmOptimsmallOptions<T> {
    RmOptimsmallOptions {
        xtol_abs: o.xtol_abs,
        xtol_rel: o.xtol_rel,
        ftol_abs: o.ftol_abs,
        ftol_rel: o.ftol_rel,
        gtol: o.gtol,
        max_iter: o.max_iter,
        max_evals: o.max_evals,
    }
}
/// Copies a scalar result into the C layout without changing float bits.
pub fn scalar_of<T: Float>(s: &Scalar<T>) -> RmOptimsmallScalar<T> {
    RmOptimsmallScalar {
        x: s.x,
        value: s.value,
        lo: s.bracket.0,
        hi: s.bracket.1,
        iterations: s.iterations,
        evaluations: s.evaluations,
        stop: stop_code(s.stop),
    }
}
/// Copies a bracket result into the C layout without changing float bits.
pub fn bracket_of<T: Float>(b: &Bracket<T>) -> RmOptimsmallBracket<T> {
    RmOptimsmallBracket {
        a: b.a,
        b: b.b,
        c: b.c,
        fa: b.fa,
        fb: b.fb,
        fc: b.fc,
        evaluations: b.evaluations,
    }
}
/// Converts a core stop reason to its C code.
pub fn stop_code(s: Stop) -> i32 {
    match s {
        Stop::Tolerance => RM_OPTIMSMALL_STOP_TOLERANCE,
        Stop::Gradient => RM_OPTIMSMALL_STOP_GRADIENT,
        Stop::SmallStep => RM_OPTIMSMALL_STOP_SMALL_STEP,
        Stop::NoProgress => RM_OPTIMSMALL_STOP_NO_PROGRESS,
        _ => RM_OPTIMSMALL_STOP_UNKNOWN,
    }
}
/// Initializes detail and copies any data carried by the core error.
pub fn detail_of<T: Float>(e: Option<&Error<T>>) -> RmOptimsmallDetail<T> {
    let mut d = RmOptimsmallDetail {
        x: T::NAN,
        value: T::NAN,
        iterations: 0,
        evaluations: 0,
        column: u64::MAX,
    };
    match e {
        Some(Error::IterationLimit {
            x,
            value,
            iterations,
            evaluations,
        }) => {
            d.x = *x;
            d.value = *value;
            d.iterations = *iterations;
            d.evaluations = *evaluations;
        }
        Some(Error::NonFiniteValue { evaluations }) => d.evaluations = *evaluations,
        Some(Error::NotPositiveDefinite { column }) => {
            d.column = u64::try_from(*column).unwrap_or(u64::MAX)
        }
        _ => {}
    }
    d
}
/// Returns the low byte of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static, nul-terminated error kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_error_kind_name(code: i32) -> *const c_char {
    match rm_optimsmall_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"non_finite_value",
        3 => c"iteration_limit",
        4 => c"not_positive_definite",
        5 => c"null_pointer",
        6 => c"panic",
        7 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the static, nul-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_version() -> *const c_char {
    static VERSION: [u8; ricemath_optim_small::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_optim_small::VERSION.len() + 1];
        let mut source = ricemath_optim_small::VERSION.as_bytes();
        let mut target = bytes.as_mut_slice();
        while let ([byte, rest @ ..], [out, tail @ ..]) = (source, target) {
            *out = *byte;
            source = rest;
            target = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

struct Call<T, R> {
    f: RmOptimsmallFn1<T>,
    ctx: *mut c_void,
    a: T,
    b: T,
    options: *const RmOptimsmallOptions<T>,
    out: *mut R,
    detail: *mut RmOptimsmallDetail<T>,
}
fn run<T: Float, R>(
    c: Call<T, R>,
    method: impl FnOnce(&mut dyn FnMut(T) -> T, T, T, &Options<T>) -> Result<R, Error<T>>,
) -> i32 {
    let mut detail = detail_of(None);
    let status = if c.f.is_none() {
        261
    } else if c.options.is_null() {
        1285
    } else if c.out.is_null() {
        1541
    } else if let Some(f) = c.f {
        // SAFETY: the export contract requires readable aligned options; null was rejected.
        let options = unsafe { *c.options };
        let mut callback = |x| {
            // SAFETY: the export contract requires a callable non-unwinding function and valid ctx.
            unsafe { f(x, c.ctx) }
        };
        let invoke = || method(&mut callback, c.a, c.b, &options_of(&options));
        #[cfg(feature = "std")]
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(invoke));
        #[cfg(not(feature = "std"))]
        let result: Result<_, core::convert::Infallible> = Ok(invoke());
        match result {
            Ok(Ok(value)) => {
                // SAFETY: the export contract requires a writable aligned output; null was rejected.
                unsafe {
                    c.out.write(value);
                }
                RM_OPTIMSMALL_OK
            }
            Ok(Err(e)) => {
                detail = detail_of(Some(&e));
                error_code(&e, &["f", "ctx", "a", "b", "options", "out", "detail"])
            }
            Err(_) => RM_OPTIMSMALL_PANIC,
        }
    } else {
        RM_OPTIMSMALL_NULL_POINTER + 256
    };
    if !c.detail.is_null() {
        // SAFETY: the export contract requires a writable aligned detail when non-null.
        unsafe {
            c.detail.write(detail);
        }
    }
    status
}
fn defaults<T: Float>(out: *mut RmOptimsmallOptions<T>) -> i32 {
    if out.is_null() {
        return RM_OPTIMSMALL_NULL_POINTER + 256;
    }
    // SAFETY: the export contract requires a writable aligned output; null was rejected.
    unsafe {
        out.write(options_values(&Options::default()));
    }
    RM_OPTIMSMALL_OK
}
macro_rules! options_default {
    ($doc:literal,$double:ident,$single:ident,$method:path) => { options_default!(@one $doc,$double,f64); options_default!(@one $doc,$single,f32); };
    (@one $doc:literal,$name:ident,$t:ty) => {
        #[doc=$doc] #[doc="# Safety\nNon-null out must be aligned and writable for one options struct."]
        #[unsafe(no_mangle)] pub unsafe extern "C" fn $name(out:*mut RmOptimsmallOptions<$t>)->i32 { defaults(out) }
    };
}
macro_rules! export_method {
    ($doc:literal,$double:ident,$single:ident,$method:path,$result:ident,$convert:ident) => { export_method!(@one $doc,$double,f64,$method,$result,$convert); export_method!(@one $doc,$single,f32,$method,$result,$convert); };
    (@one $doc:literal,$name:ident,$t:ty,$method:path,$result:ident,$convert:ident) => {
        #[doc=$doc] #[doc="# Safety\nNon-null options must be aligned and readable; out and optional detail must be aligned, writable, and disjoint. The callback must accept x and ctx, keep these objects valid, and never unwind. Null ctx is passed unchanged; a null callback, options, or out is rejected."]
        #[unsafe(no_mangle)] pub unsafe extern "C" fn $name(f:RmOptimsmallFn1<$t>,ctx:*mut c_void,a:$t,b:$t,options:*const RmOptimsmallOptions<$t>,out:*mut $result<$t>,detail:*mut RmOptimsmallDetail<$t>)->i32 {
            run(Call { f,ctx,a,b,options,out,detail },|f,a,b,o| $method(f,a,b,o).map(|s| $convert(&s)))
        }
    };
}
macro_rules! method_1d {
    ($doc:literal,$d:ident,$s:ident,$method:path) => {
        export_method!($doc, $d, $s, $method, RmOptimsmallScalar, scalar_of);
    };
}
macro_rules! bracket {
    ($doc:literal,$d:ident,$s:ident,$method:path) => {
        export_method!($doc, $d, $s, $method, RmOptimsmallBracket, bracket_of);
    };
}
options_default!(
    "Writes the default options.",
    rm_optimsmall_options_default,
    rm_optimsmall_options_default_f32,
    ricemath_optim_small::Options::default
);
method_1d!(
    "Minimizes by golden-section search.",
    rm_optimsmall_golden,
    rm_optimsmall_golden_f32,
    ricemath_optim_small::golden::golden
);
method_1d!(
    "Minimizes by Brent's method.",
    rm_optimsmall_brent_min,
    rm_optimsmall_brent_min_f32,
    ricemath_optim_small::brent::brent_min
);
bracket!(
    "Finds a downhill bracket.",
    rm_optimsmall_bracket_min,
    rm_optimsmall_bracket_min_f32,
    ricemath_optim_small::bracket::bracket_min
);
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    macro_rules! precision {
        ($test:ident, $t:ty, $default:ident, $golden:ident, $brent:ident, $bracket:ident) => {
            #[test]
            fn $test() -> Result<(), Error<$t>> {
                unsafe extern "C" fn parabola(x: $t, _: *mut c_void) -> $t {
                    (x - 2.0) * (x - 2.0) + 1.0
                }
                unsafe extern "C" fn nan_fn(_: $t, _: *mut c_void) -> $t {
                    <$t>::NAN
                }
                unsafe extern "C" fn counted(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: the test passes a unique live u32 counter.
                    unsafe {
                        *ctx.cast::<u32>() += 1;
                    }
                    (x - 2.0) * (x - 2.0) + 1.0
                }
                let mut o = options_values(&Options::<$t>::default());
                // SAFETY: o is a writable options object.
                assert_eq!(unsafe { $default(&raw mut o) }, 0);
                assert_eq!(o, options_values(&Options::<$t>::default()));
                assert_eq!(options_values(&options_of(&o)), o);
                // SAFETY: null is explicitly handled before accessing out.
                assert_eq!(unsafe { $default(ptr::null_mut()) }, 261);
                let marker = RmOptimsmallScalar {
                    x: -9.0,
                    value: -8.0,
                    lo: -7.0,
                    hi: -6.0,
                    iterations: 9,
                    evaluations: 8,
                    stop: -1,
                };
                let mut out = marker;
                let mut detail = detail_of::<$t>(None);
                type Export = unsafe extern "C" fn(
                    RmOptimsmallFn1<$t>,
                    *mut c_void,
                    $t,
                    $t,
                    *const RmOptimsmallOptions<$t>,
                    *mut RmOptimsmallScalar<$t>,
                    *mut RmOptimsmallDetail<$t>,
                ) -> i32;
                type Solver =
                    fn(fn($t) -> $t, $t, $t, &Options<$t>) -> Result<Scalar<$t>, Error<$t>>;
                let methods: [(Export, Solver); 2] = [
                    ($golden, ricemath_optim_small::golden::golden),
                    ($brent, ricemath_optim_small::brent::brent_min),
                ];
                let callback: RmOptimsmallFn1<$t> = Some(parabola);
                for (export, core) in methods {
                    let mut count = 0_u32;
                    let ctx = (&raw mut count).cast();
                    let expected = scalar_of(&core(
                        |x: $t| (x - 2.0) * (x - 2.0) + 1.0,
                        0.0,
                        5.0,
                        &options_of(&o),
                    )?);
                    // SAFETY: all objects live through the call; counted receives the counter.
                    assert_eq!(
                        unsafe {
                            export(
                                Some(counted),
                                ctx,
                                0.0,
                                5.0,
                                &raw const o,
                                &raw mut out,
                                &raw mut detail,
                            )
                        },
                        0
                    );
                    assert_eq!(
                        (
                            out.x.to_bits(),
                            out.value.to_bits(),
                            out.lo.to_bits(),
                            out.hi.to_bits(),
                            out.iterations,
                            out.evaluations,
                            out.stop
                        ),
                        (
                            expected.x.to_bits(),
                            expected.value.to_bits(),
                            expected.lo.to_bits(),
                            expected.hi.to_bits(),
                            expected.iterations,
                            expected.evaluations,
                            expected.stop
                        )
                    );
                    assert_eq!(count, out.evaluations);
                    assert!(detail.x.is_nan() && detail.value.is_nan());
                    assert_eq!(
                        (detail.iterations, detail.evaluations, detail.column),
                        (0, 0, u64::MAX)
                    );
                    for (a, b, negative, status) in [
                        (<$t>::NAN, 5.0, false, 769),
                        (1.0, 1.0, false, 1025),
                        (0.0, 5.0, true, 1281),
                        (0.0, 5.0, false, 3),
                    ] {
                        let mut bad = o;
                        if negative {
                            bad.xtol_abs = -1.0;
                        } else if status == 3 {
                            bad.max_evals = 3;
                        }
                        let error =
                            core(|x: $t| (x - 2.0) * (x - 2.0) + 1.0, a, b, &options_of(&bad))
                                .err();
                        out = marker;
                        // SAFETY: pointers name live objects and parabola does not use ctx.
                        assert_eq!(
                            unsafe {
                                export(
                                    Some(parabola),
                                    ptr::null_mut(),
                                    a,
                                    b,
                                    &raw const bad,
                                    &raw mut out,
                                    &raw mut detail,
                                )
                            },
                            status
                        );
                        assert_eq!(out, marker);
                        let expected = detail_of(error.as_ref());
                        assert_eq!(
                            (
                                detail.x.to_bits(),
                                detail.value.to_bits(),
                                detail.iterations,
                                detail.evaluations,
                                detail.column
                            ),
                            (
                                expected.x.to_bits(),
                                expected.value.to_bits(),
                                expected.iterations,
                                expected.evaluations,
                                expected.column
                            )
                        );
                    }
                    for (f, options, output, status) in [
                        (None, &raw const o, &raw mut out, 261),
                        (callback, ptr::null(), &raw mut out, 1285),
                        (callback, &raw const o, ptr::null_mut(), 1541),
                    ] {
                        out = marker;
                        // SAFETY: null pointers are rejected; other pointers are live.
                        assert_eq!(
                            unsafe {
                                export(
                                    f,
                                    ptr::null_mut(),
                                    0.0,
                                    5.0,
                                    options,
                                    output,
                                    &raw mut detail,
                                )
                            },
                            status
                        );
                        assert_eq!(out, marker);
                        assert!(detail.x.is_nan() && detail.value.is_nan());
                        assert_eq!(
                            (detail.iterations, detail.evaluations, detail.column),
                            (0, 0, u64::MAX)
                        );
                    }
                    // SAFETY: null ctx and detail are optional; other arguments are valid.
                    assert_eq!(
                        unsafe {
                            export(
                                Some(parabola),
                                ptr::null_mut(),
                                0.0,
                                5.0,
                                &raw const o,
                                &raw mut out,
                                ptr::null_mut(),
                            )
                        },
                        0
                    );
                }
                let error = ricemath_optim_small::golden::golden(
                    |_: $t| <$t>::NAN,
                    0.0,
                    5.0,
                    &options_of(&o),
                )
                .err();
                out = marker;
                // SAFETY: the callback and all required pointers are valid.
                assert_eq!(
                    unsafe {
                        $golden(
                            Some(nan_fn),
                            ptr::null_mut(),
                            0.0,
                            5.0,
                            &raw const o,
                            &raw mut out,
                            &raw mut detail,
                        )
                    },
                    2
                );
                assert_eq!(out, marker);
                assert_eq!(detail.evaluations, detail_of(error.as_ref()).evaluations);
                let expected = bracket_of(&ricemath_optim_small::bracket::bracket_min(
                    |x: $t| (x - 2.0) * (x - 2.0) + 1.0,
                    0.0,
                    1.0,
                    &options_of(&o),
                )?);
                let mut bracket = expected;
                let mut count = 0_u32;
                // SAFETY: pointers are live and counted receives a unique counter.
                assert_eq!(
                    unsafe {
                        $bracket(
                            Some(counted),
                            (&raw mut count).cast(),
                            0.0,
                            1.0,
                            &raw const o,
                            &raw mut bracket,
                            &raw mut detail,
                        )
                    },
                    0
                );
                assert_eq!(
                    (
                        bracket.a.to_bits(),
                        bracket.b.to_bits(),
                        bracket.c.to_bits(),
                        bracket.fa.to_bits(),
                        bracket.fb.to_bits(),
                        bracket.fc.to_bits(),
                        bracket.evaluations
                    ),
                    (
                        expected.a.to_bits(),
                        expected.b.to_bits(),
                        expected.c.to_bits(),
                        expected.fa.to_bits(),
                        expected.fb.to_bits(),
                        expected.fc.to_bits(),
                        expected.evaluations
                    )
                );
                assert_eq!(count, bracket.evaluations);
                assert!(detail.x.is_nan() && detail.value.is_nan());
                assert_eq!(
                    (detail.iterations, detail.evaluations, detail.column),
                    (0, 0, u64::MAX)
                );
                let e = Error::<$t>::NotPositiveDefinite { column: 1 };
                assert_eq!(error_code(&e, &[]), 4);
                assert_eq!(detail_of(Some(&e)).column, 1);
                Ok(())
            }
        };
    }
    precision!(
        double,
        f64,
        rm_optimsmall_options_default,
        rm_optimsmall_golden,
        rm_optimsmall_brent_min,
        rm_optimsmall_bracket_min
    );
    precision!(
        single,
        f32,
        rm_optimsmall_options_default_f32,
        rm_optimsmall_golden_f32,
        rm_optimsmall_brent_min_f32,
        rm_optimsmall_bracket_min_f32
    );
    #[test]
    fn names_and_stops() {
        for (s, c) in [
            (Stop::Tolerance, 0),
            (Stop::Gradient, 1),
            (Stop::SmallStep, 2),
            (Stop::NoProgress, 3),
        ] {
            assert_eq!(stop_code(s), c);
        }
        assert_eq!(rm_optimsmall_error_kind(1281), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"non_finite_value"),
            (3, c"iteration_limit"),
            (4, c"not_positive_definite"),
            (5, c"null_pointer"),
            (6, c"panic"),
            (7, c"unknown_error"),
            (99, c"unknown"),
        ] {
            // SAFETY: the function returns a static terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_optimsmall_error_kind_name(code)) },
                name
            );
        }
        // SAFETY: the function returns a static terminated version string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_optimsmall_version()) }.to_bytes(),
            ricemath_optim_small::VERSION.as_bytes()
        );
    }
    #[test]
    fn layouts() {
        macro_rules! layout { ($s:ty,$size:expr,$($f:ident:$offset:expr),+) => { assert_eq!(size_of::<$s>(),$size); $(assert_eq!(offset_of!($s,$f),$offset);)+ }; }
        layout!(RmOptimsmallOptions<f64>,48,max_iter:40,max_evals:44);
        layout!(RmOptimsmallOptions<f32>,28,max_iter:20,max_evals:24);
        layout!(RmOptimsmallScalar<f64>,48,iterations:32,evaluations:36,stop:40);
        layout!(RmOptimsmallScalar<f32>,28,iterations:16,evaluations:20,stop:24);
        layout!(RmOptimsmallBracket<f64>,56,evaluations:48);
        layout!(RmOptimsmallBracket<f32>,28,evaluations:24);
        layout!(RmOptimsmallDetail<f64>,32,iterations:16,evaluations:20,column:24);
        layout!(RmOptimsmallDetail<f32>,24,iterations:8,evaluations:12,column:16);
    }
}
