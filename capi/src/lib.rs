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
record!(RmOptimsmallDetail, "Optional error data.", x:T => "Best point, otherwise NaN.", value:T => "Best value, otherwise NaN.", iterations:u32 => "Iterations made, otherwise zero.", evaluations:u32 => "Evaluations made, otherwise zero.", column:u64 => "Failed pivot column, otherwise `u64::MAX`.");
/// Function value at `x`; `ctx` is passed unchanged. The callback must not unwind.
pub type RmOptimsmallFn1<T> = Option<unsafe extern "C" fn(x: T, ctx: *mut c_void) -> T>;
fn position(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    let k = inputs.iter().position(|&s| s == name);
    k.and_then(|k| {
        i32::try_from(k)
            .ok()?
            .checked_add(1)?
            .checked_mul(256)?
            .checked_add(kind)
    })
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
macro_rules! convert {
    ($doc:literal,$name:ident,$s:ident:$from:ident,$to:ident; $($field:ident=$value:expr),+) => {
        #[doc=$doc] pub fn $name<T:Float>($s:&$from<T>)->$to<T> { $to { $($field:$value,)+ } }
    };
    ($doc:literal,$name:ident; $($field:ident),+) => {
        #[doc=$doc] pub fn $name<T:Float>(o:&RmOptimsmallOptions<T>)->Options<T> {
            let mut result = Options::default(); $(result.$field = o.$field;)+ result
        }
    };
}
convert!("Copies C option fields into core defaults; the solver validates them.",options_of; xtol_abs,xtol_rel,ftol_abs,ftol_rel,gtol,max_iter,max_evals);
convert!("Copies core options into the C layout.",options_values,o:Options,RmOptimsmallOptions; xtol_abs=o.xtol_abs,xtol_rel=o.xtol_rel,ftol_abs=o.ftol_abs,ftol_rel=o.ftol_rel,gtol=o.gtol,max_iter=o.max_iter,max_evals=o.max_evals);
convert!("Copies scalar result fields without changing float bits.",scalar_of,s:Scalar,RmOptimsmallScalar; x=s.x,value=s.value,lo=s.bracket.0,hi=s.bracket.1,iterations=s.iterations,evaluations=s.evaluations,stop=stop_code(s.stop));
convert!("Copies bracket result fields without changing float bits.",bracket_of,b:Bracket,RmOptimsmallBracket; a=b.a,b=b.b,c=b.c,fa=b.fa,fb=b.fb,fc=b.fc,evaluations=b.evaluations);
macro_rules! stops {
    ($($variant:ident => $code:ident = $value:expr, $doc:literal;)*) => {
        $(#[doc=$doc] pub const $code:i32 = $value;)*
        /// Converts a core stop reason to its C code.
        #[must_use] pub fn stop_code(s:Stop)->i32 { match s { $(Stop::$variant => $code,)* _ => RM_OPTIMSMALL_STOP_UNKNOWN } }
    };
}
/// An unrecognized stop reason.
pub const RM_OPTIMSMALL_STOP_UNKNOWN: i32 = 4;
stops! {
    Tolerance => RM_OPTIMSMALL_STOP_TOLERANCE = 0, "The method tolerance was met.";
    Gradient => RM_OPTIMSMALL_STOP_GRADIENT = 1, "The gradient tolerance was met.";
    SmallStep => RM_OPTIMSMALL_STOP_SMALL_STEP = 2, "The step was small.";
    NoProgress => RM_OPTIMSMALL_STOP_NO_PROGRESS = 3, "No new point could be made.";
}
macro_rules! copy_detail {
    ($e:expr,$d:ident; $($variant:ident { $($field:ident),+ }),+) => {
        match $e { $(Some(Error::$variant { $($field),+ }) => { $($d.$field = *$field;)+ })+ _ => {} }
    };
}
/// Initializes detail and copies any data carried by the core error.
#[must_use]
pub fn detail_of<T: Float>(e: Option<&Error<T>>) -> RmOptimsmallDetail<T> {
    let mut d = RmOptimsmallDetail {
        x: T::NAN,
        value: T::NAN,
        iterations: 0,
        evaluations: 0,
        column: u64::MAX,
    };
    copy_detail!(e,d; IterationLimit { x,value,iterations,evaluations },NonFiniteValue { evaluations });
    if let Some(Error::NotPositiveDefinite { column }) = e {
        d.column = u64::try_from(*column).unwrap_or(u64::MAX);
    }
    d
}
macro_rules! kind_names {
    ($($code:literal => $name:literal),+) => {
        /// Returns the low byte of a status.
        #[unsafe(no_mangle)] pub extern "C" fn rm_optimsmall_error_kind(code:i32)->i32 { code & 255 }
        /// Returns a static, nul-terminated error kind name.
        #[unsafe(no_mangle)] pub extern "C" fn rm_optimsmall_error_kind_name(code:i32)->*const c_char {
            match rm_optimsmall_error_kind(code) { $($code => $name,)+ _ => c"unknown" }.as_ptr()
        }
    };
}
kind_names!(0=>c"ok",1=>c"invalid_input",2=>c"non_finite_value",3=>c"iteration_limit",4=>c"not_positive_definite",5=>c"null_pointer",6=>c"panic",7=>c"unknown_error");
/// Returns the static, nul-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_version() -> *const c_char {
    static VERSION: [u8; ricemath_optim_small::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_optim_small::VERSION.len() + 1];
        let mut source = ricemath_optim_small::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut bytes;
        while let ([byte, rest @ ..], [out, tail @ ..]) = (source, target) {
            *out = *byte;
            source = rest;
            target = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
fn run<T: Float, R>(
    f: RmOptimsmallFn1<T>,
    ctx: *mut c_void,
    interval: (T, T),
    options: *const RmOptimsmallOptions<T>,
    out: *mut R,
    detail_out: *mut RmOptimsmallDetail<T>,
    method: impl FnOnce(&mut dyn FnMut(T) -> T, T, T, &Options<T>) -> Result<R, Error<T>>,
) -> i32 {
    let mut detail = detail_of(None);
    let status = match f {
        None => RM_OPTIMSMALL_NULL_POINTER + 256,
        Some(_) if options.is_null() => RM_OPTIMSMALL_NULL_POINTER + 256 * 5,
        Some(_) if out.is_null() => RM_OPTIMSMALL_NULL_POINTER + 256 * 6,
        Some(f) => {
            // SAFETY: the export contract requires readable aligned options; null was rejected.
            let options = unsafe { *options };
            let mut callback = |x| {
                // SAFETY: the export contract requires a callable non-unwinding function and valid ctx.
                unsafe { f(x, ctx) }
            };
            let invoke = || method(&mut callback, interval.0, interval.1, &options_of(&options));
            #[cfg(feature = "std")]
            let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(invoke));
            #[cfg(not(feature = "std"))]
            let result: Result<_, core::convert::Infallible> = Ok(invoke());
            match result {
                Ok(Ok(value)) => {
                    // SAFETY: the export contract requires a writable aligned output; null was rejected.
                    unsafe {
                        out.write(value);
                    }
                    RM_OPTIMSMALL_OK
                }
                Ok(Err(e)) => {
                    detail = detail_of(Some(&e));
                    error_code(&e, &["f", "ctx", "a", "b", "options", "out", "detail"])
                }
                Err(_) => RM_OPTIMSMALL_PANIC,
            }
        }
    };
    if !detail_out.is_null() {
        // SAFETY: the export contract requires a writable aligned detail when non-null.
        unsafe {
            detail_out.write(detail);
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
            run(f,ctx,(a,b),options,out,detail,|f,a,b,o| $method(f,a,b,o).map(|s| $convert(&s)))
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
options_default! { "Writes the default options.",rm_optimsmall_options_default, rm_optimsmall_options_default_f32, ricemath_optim_small::Options::default }
method_1d! { "Minimizes by golden-section search.",rm_optimsmall_golden, rm_optimsmall_golden_f32, ricemath_optim_small::golden::golden }
method_1d! { "Minimizes by Brent's method.",rm_optimsmall_brent_min, rm_optimsmall_brent_min_f32, ricemath_optim_small::brent::brent_min }
bracket! { "Finds a downhill bracket.",rm_optimsmall_bracket_min, rm_optimsmall_bracket_min_f32, ricemath_optim_small::bracket::bracket_min }
#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem, ptr};
    macro_rules! call {
        ($f:expr; $($arg:expr),*) => {{
            // SAFETY: tests provide live aligned objects or explicitly supported nulls and valid callbacks.
            unsafe { $f($($arg),*) }
        }};
    }
    macro_rules! same { ($a:expr,$b:expr; $($f:ident),+) => { $(assert_eq!($a.$f,$b.$f);)+ }; }
    macro_rules! bits { ($a:expr,$b:expr; $($f:ident),+) => { $(assert_eq!($a.$f.to_bits(),$b.$f.to_bits());)+ }; }
    macro_rules! precision {
        ($test:ident,$t:ty,$default:ident,$golden:ident,$brent:ident,$bracket:ident) => { mod $test {
            use super::*;
            #[test]
            fn names_and_stops() {
                for (s,c) in [(Stop::Tolerance,0),(Stop::Gradient,1),(Stop::SmallStep,2),(Stop::NoProgress,3)] { assert_eq!(stop_code(s),c); }
                assert_eq!(rm_optimsmall_error_kind(1281),1);
                for (code,name) in [(0,c"ok"),(1,c"invalid_input"),(2,c"non_finite_value"),(3,c"iteration_limit"),(4,c"not_positive_definite"),(5,c"null_pointer"),(6,c"panic"),(7,c"unknown_error"),(99,c"unknown")] {
                    // SAFETY: the function returns a static terminated string.
                    let actual = unsafe { CStr::from_ptr(rm_optimsmall_error_kind_name(code)) };
                    assert_eq!(actual,name);
                }
                // SAFETY: the function returns a static terminated version string.
                let version = unsafe { CStr::from_ptr(rm_optimsmall_version()) };
                assert_eq!(version.to_bytes(),ricemath_optim_small::VERSION.as_bytes());
            }
            type Export = unsafe extern "C" fn(RmOptimsmallFn1<$t>,*mut c_void,$t,$t,*const RmOptimsmallOptions<$t>,*mut RmOptimsmallScalar<$t>,*mut RmOptimsmallDetail<$t>)->i32;
            type Solver = fn(fn($t)->$t,$t,$t,&Options<$t>)->Result<Scalar<$t>,Error<$t>>;
            const METHODS: [(Export,Solver);2] = [($golden,ricemath_optim_small::golden::golden),($brent,ricemath_optim_small::brent::brent_min)];
            fn parabola(x:$t)->$t { (x-2.0)*(x-2.0)+1.0 }
            pub(super) unsafe extern "C" fn callback(x:$t,_:*mut c_void)->$t { parabola(x) }
            unsafe extern "C" fn nan_fn(_:$t,_:*mut c_void)->$t { <$t>::NAN }
            unsafe extern "C" fn counted(x:$t,ctx:*mut c_void)->$t {
                // SAFETY: tests supply a unique live u32 counter.
                unsafe { *ctx.cast::<u32>() += 1; }
                parabola(x)
            }
            pub(super) fn marker()->RmOptimsmallScalar<$t> { RmOptimsmallScalar { x:-9.0,value:-8.0,lo:-7.0,hi:-6.0,iterations:9,evaluations:8,stop:-1 } }
            fn check_detail(d:RmOptimsmallDetail<$t>,e:Option<&Error<$t>>) {
                let expected = detail_of(e);
                bits!(d,expected; x,value);
                same!(d,expected; iterations,evaluations,column);
            }
            #[test]
            fn scalar_results()->Result<(),Error<$t>> {
                let o = options_values(&Options::<$t>::default());
                for (export,solver) in METHODS {
                    let (mut out,mut d,mut count) = (marker(),detail_of(Some(&Error::NotPositiveDefinite { column:1 })),0_u32);
                    let expected = scalar_of(&solver(parabola,0.0,5.0,&options_of(&o))?);
                    assert_eq!(call!(export; Some(counted),(&raw mut count).cast(),0.0,5.0,&raw const o,&raw mut out,&raw mut d),0);
                    bits!(out,expected; x,value,lo,hi);
                    same!(out,expected; iterations,evaluations,stop);
                    assert_eq!(count,out.evaluations);
                    check_detail(d,None);
                    assert_eq!(call!(export; Some(callback),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,ptr::null_mut()),0);
                }
                Ok(())
            }
            #[test]
            fn errors() {
                let o = options_values(&Options::<$t>::default());
                for (export,solver) in METHODS {
                    let (mut out,mut d) = (marker(),detail_of(None));
                    for (a,b,negative,status) in [(<$t>::NAN,5.0,false,769),(1.0,1.0,false,1025),(0.0,5.0,true,1281),(0.0,5.0,false,3)] {
                        let mut bad = o;
                        if negative { bad.xtol_abs = -1.0; } else if status == 3 { bad.max_evals = 3; }
                        let error = solver(parabola,a,b,&options_of(&bad)).err();
                        assert!(error.is_some());
                        assert_eq!(call!(export; Some(callback),ptr::null_mut(),a,b,&raw const bad,&raw mut out,&raw mut d),status);
                        assert_eq!(out,marker());
                        check_detail(d,error.as_ref());
                    }
                    let f: RmOptimsmallFn1<$t> = Some(callback);
                    for (f,options,output,status) in [(None,&raw const o,&raw mut out,261),(f,ptr::null(),&raw mut out,1285),(f,&raw const o,ptr::null_mut(),1541)] {
                        assert_eq!(call!(export; f,ptr::null_mut(),0.0,5.0,options,output,&raw mut d),status);
                        assert_eq!(out,marker());
                        check_detail(d,None);
                    }
                }
                let (mut out,mut d) = (marker(),detail_of(None));
                let error = ricemath_optim_small::golden::golden(|_: $t| <$t>::NAN,0.0,5.0,&options_of(&o)).err();
                assert_eq!(call!($golden; Some(nan_fn),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,&raw mut d),2);
                assert_eq!(out,marker());
                check_detail(d,error.as_ref());
            }
            #[test]
            fn bracket_and_options()->Result<(),Error<$t>> {
                let mut o = options_values(&Options::<$t>::default());
                o.max_iter = 1;
                assert_eq!(call!($default; &raw mut o),0);
                assert_eq!(o,options_values(&Options::<$t>::default()));
                assert_eq!(options_values(&options_of(&o)),o);
                assert_eq!(call!($default; ptr::null_mut()),261);
                let expected = bracket_of(&ricemath_optim_small::bracket::bracket_min(parabola,0.0,1.0,&options_of(&o))?);
                let (mut out,mut d,mut count) = (RmOptimsmallBracket { a:-9.0,b:-8.0,c:-7.0,fa:-6.0,fb:-5.0,fc:-4.0,evaluations:99 },detail_of(Some(&Error::NotPositiveDefinite { column:1 })),0_u32);
                assert_eq!(call!($bracket; Some(counted),(&raw mut count).cast(),0.0,1.0,&raw const o,&raw mut out,&raw mut d),0);
                bits!(out,expected; a,b,c,fa,fb,fc);
                same!(out,expected; evaluations);
                assert_eq!(count,out.evaluations);
                check_detail(d,None);
                let e = Error::<$t>::NotPositiveDefinite { column:1 };
                assert_eq!(error_code(&e,&[]),4);
                assert_eq!(detail_of(Some(&e)).column,1);
                Ok(())
            }
        }};
    }
    precision! { double,f64, rm_optimsmall_options_default, rm_optimsmall_golden, rm_optimsmall_brent_min, rm_optimsmall_bracket_min }
    precision! { single,f32, rm_optimsmall_options_default_f32, rm_optimsmall_golden_f32, rm_optimsmall_brent_min_f32, rm_optimsmall_bracket_min_f32 }
    macro_rules! layout {
        ($test:ident,$s:ty,$size:expr,$($f:ident:$offset:expr),+) => {
            #[test] fn $test() { assert_eq!(mem::size_of::<$s>(),$size); $(assert_eq!(mem::offset_of!($s,$f),$offset);)+ }
        };
    }
    layout!(options64,RmOptimsmallOptions<f64>,48,max_iter:40,max_evals:44);
    layout!(options32,RmOptimsmallOptions<f32>,28,max_iter:20,max_evals:24);
    layout!(scalar64,RmOptimsmallScalar<f64>,48,iterations:32,evaluations:36,stop:40);
    layout!(scalar32,RmOptimsmallScalar<f32>,28,iterations:16,evaluations:20,stop:24);
    layout!(bracket64,RmOptimsmallBracket<f64>,56,evaluations:48);
    layout!(bracket32,RmOptimsmallBracket<f32>,28,evaluations:24);
    layout!(error_detail,RmOptimsmallErrorDetail,208,code:0,set:4,expected:8,found:16,index:24,expected_value:32,found_value:40,field:48,reason:80);
    fn text<const N: usize>(bytes: &[c_char; N], expected: &str) {
        let bytes = bytes.map(|b| b.to_ne_bytes()[0]);
        let end = bytes.iter().position(|&b| b == 0).unwrap();
        assert_eq!(core::str::from_utf8(&bytes[..end]).unwrap(), expected);
        assert!(bytes[end..].iter().all(|&b| b == 0));
    }
    fn used_detail() -> RmOptimsmallErrorDetail {
        RmOptimsmallErrorDetail { code: 99, set: 31, expected: 9, found: 8, index: 7,
            expected_value: 6.0, found_value: 5.0, field: [1;32], reason: [1;128] }
    }
    #[test]
    fn fault_numbers_and_limits() {
        for column in [0,1] {
            let e = Error::<f64>::NotPositiveDefinite { column };
            let d = fault_of(&e,&[]).detail();
            assert_eq!((d.code,d.set,d.index),(4,4,u64::try_from(column).unwrap()));
            assert_eq!(limit_of(&e),None);
        }
        let e = Error::<f32>::NonFiniteValue { evaluations:0 };
        let d = fault_of(&e,&[]).detail();
        assert_eq!((d.code,d.set,d.found),(2,2,0));
        assert_eq!(limit_of(&e),None);
        let e = Error::IterationLimit { x:2.0,value:1.0,iterations:7,evaluations:9 };
        assert_eq!(limit_of(&e),Some((2.0,1.0,7,9)));
        let d = fault_of(&e,&[]).detail();
        assert_eq!((d.code,d.set,d.found),(3,2,7));
        text(&d.field, ""); text(&d.reason, "");
        let e = Error::<f64>::InvalidInput { name:"a",reason:"bad" };
        assert_eq!(limit_of(&e),None);
    }
    #[test]
    fn utf8_text_boundaries() {
        for (input,expected) in [("1234567890123456789012345678901","1234567890123456789012345678901"),
            ("12345678901234567890123456789012","1234567890123456789012345678901"),
            ("1234567890123456789012345678901234567890","1234567890123456789012345678901"),
            ("12345678901234567890123456789é","12345678901234567890123456789é"),
            ("123456789012345678901234567890é","123456789012345678901234567890")] {
            let d = fault_of(&Error::<f64>::InvalidInput { name:input,reason:input },&[]).detail();
            text(&d.field,expected); text(&d.reason,input);
        }
    }
    #[cfg(feature="std")]
    #[test]
    fn panic_detail() {
        let o = options_values(&Options::<f64>::default());
        let mut out = 0;
        let result = run(Some(double::callback),ptr::null_mut(),(0.0,5.0),&raw const o,&raw mut out,
            |_,_,_,_| -> Result<i32,Error<f64>> { panic!("test panic") }, |_| None);
        let mut d = used_detail();
        assert_eq!(finish(result,&raw mut d),6);
        assert_eq!(out,0); assert_eq!(d.code,6); assert_eq!(d.set,0);
        text(&d.field,""); text(&d.reason,"the library had an internal error");
    }
    #[cfg(feature="std")]
    #[test]
    fn independent_calls() {
        std::thread::scope(|scope| {
            for (a,b,negative,code,field) in [(f64::NAN,5.0,false,769,"a"),(1.0,1.0,false,1025,"b"),
                (0.0,5.0,true,1281,"xtol_abs"),(0.0,5.0,false,1541,"out")] {
                scope.spawn(move || {
                    let mut o = options_values(&Options::<f64>::default());
                    if negative { o.xtol_abs = -1.0; }
                    let mut out = double::marker(); let mut d = used_detail();
                    let output = if code == 1541 { ptr::null_mut() } else { &raw mut out };
                    assert_eq!(call!(rm_optimsmall_golden; Some(double::callback),ptr::null_mut(),a,b,&raw const o,output,&raw mut d),code);
                    assert_eq!(d.code,code); text(&d.field,field);
                });
            }
        });
    }
}
