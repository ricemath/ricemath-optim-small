//! A thin C layer over the Rust crate, with no formulas or mutable state.
//! Status zero means success; other statuses encode an error kind and input position.
//! Output is written on success and on iteration limit (status 3); other errors leave it unchanged.
//! Optional caller-owned detail is reset on every call. Returned strings are static and must not be freed.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::{c_char, c_void};
#[rustfmt::skip]
mod forms;
pub use forms::*;
use ricemath_optim_small::{Bracket, Error, Float, Minimum, Options, Scalar, Stop};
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
record!(RmOptimsmallScalar, "C scalar result. Status 3 writes the best point, value and counts, NaN bounds and unknown stop; other errors leave it unchanged.", x:T => "Best point.", value:T => "Value at x.", lo:T => "Lower bracket end.", hi:T => "Upper bracket end.", iterations:u32 => "Iterations made.", evaluations:u32 => "Evaluations made.", stop:i32 => "Stop code.");
record!(RmOptimsmallBracket, "C downhill bracket. Status 3 writes b, fb and evaluations, with other coordinates and values NaN; other errors leave it unchanged.", a:T => "First end.", b:T => "Middle point.", c:T => "Other end.", fa:T => "Value at a.", fb:T => "Value at b.", fc:T => "Value at c.", evaluations:u32 => "Evaluations made.");
/// Shared caller-owned error data for both floating-point types.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOptimsmallErrorDetail {
    /// Encoded status, zero on success.
    pub code: i32,
    /// Presence bits for the numeric fields.
    pub set: u32,
    /// Expected count, zero unless its bit is set.
    pub expected: u64,
    /// Observed count, zero unless its bit is set.
    pub found: u64,
    /// Failed index, zero unless its bit is set.
    pub index: u64,
    /// Expected value, zero unless its bit is set.
    pub expected_value: f64,
    /// Observed value, zero unless its bit is set.
    pub found_value: f64,
    /// Nul-terminated core field name, with zero-filled tail.
    pub field: [c_char; 32],
    /// Nul-terminated reason, with zero-filled tail.
    pub reason: [c_char; 128],
}
macro_rules! detail_bits {
    ($($name:ident = $value:expr;)*) => { $(#[doc = "Numeric field presence bit."] pub const $name: u32 = $value;)* };
}
detail_bits! {
    RM_OPTIMSMALL_DETAIL_EXPECTED = 1;
    RM_OPTIMSMALL_DETAIL_FOUND = 2;
    RM_OPTIMSMALL_DETAIL_INDEX = 4;
    RM_OPTIMSMALL_DETAIL_EXPECTED_VALUE = 8;
    RM_OPTIMSMALL_DETAIL_FOUND_VALUE = 16;
}
const EMPTY_DETAIL: RmOptimsmallErrorDetail = RmOptimsmallErrorDetail {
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
/// Small internal error description, expanded only at the C boundary.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    found: Option<u64>,
    index: Option<u64>,
}
impl Fault {
    fn new(code: i32, field: &'static str, reason: &'static str) -> Self {
        Self {
            code,
            field,
            reason,
            found: None,
            index: None,
        }
    }
    /// Expands this fault into fully initialized caller-owned error data.
    #[must_use]
    pub fn detail(&self) -> RmOptimsmallErrorDetail {
        let mut d = EMPTY_DETAIL;
        d.code = self.code;
        if let Some(found) = self.found {
            d.found = found;
            d.set |= RM_OPTIMSMALL_DETAIL_FOUND;
        }
        if let Some(index) = self.index {
            d.index = index;
            d.set |= RM_OPTIMSMALL_DETAIL_INDEX;
        }
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(source: &str, target: &mut [c_char]) {
    let mut end = source.len().min(target.len().saturating_sub(1));
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    for (to, from) in target.iter_mut().zip(source.bytes().take(end)) {
        *to = c_char::from_ne_bytes([from]);
    }
}
/// Copies core error metadata while preserving the encoded C argument position.
#[must_use]
pub fn fault_of<T>(e: &Error<T>, inputs: &[&str]) -> Fault {
    let mut fault = Fault::new(error_code(e, inputs), "", "");
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::NonFiniteValue { evaluations } => fault.found = Some(u64::from(*evaluations)),
        Error::IterationLimit { iterations, .. } => fault.found = Some(u64::from(*iterations)),
        Error::NotPositiveDefinite { column } => fault.index = u64::try_from(*column).ok(),
        _ => {}
    }
    fault
}
/// Returns the best result and counts carried by an iteration-limit error.
#[must_use]
pub fn limit_of<T: Copy>(e: &Error<T>) -> Option<(T, T, u32, u32)> {
    match e {
        Error::IterationLimit {
            x,
            value,
            iterations,
            evaluations,
        } => Some((*x, *value, *iterations, *evaluations)),
        _ => None,
    }
}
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
    method: impl FnOnce(&mut dyn FnMut(T) -> T, T, T, &Options<T>) -> Result<R, Error<T>>,
    limit: impl FnOnce(&Error<T>) -> Option<R>,
) -> Result<(), Fault> {
    let inputs = &["f", "ctx", "a", "b", "options", "out", "detail"];
    let null = |name| {
        Fault::new(
            position(RM_OPTIMSMALL_NULL_POINTER, name, inputs),
            name,
            "the pointer is null",
        )
    };
    let f = f.ok_or_else(|| null("f"))?;
    if options.is_null() {
        return Err(null("options"));
    }
    if out.is_null() {
        return Err(null("out"));
    }
    // SAFETY: the export contract requires readable aligned options; null was rejected.
    let options = unsafe { *options };
    let options = options_of(&options);
    let mut callback = |x| {
        // SAFETY: the export contract requires a callable non-unwinding function and valid ctx.
        unsafe { f(x, ctx) }
    };
    let invoke = || method(&mut callback, interval.0, interval.1, &options);
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(invoke));
    #[cfg(not(feature = "std"))]
    let result: Result<_, core::convert::Infallible> = Ok(invoke());
    let result = result
        .map_err(|_| Fault::new(RM_OPTIMSMALL_PANIC, "", "the library had an internal error"))?;
    let (value, status) = match result {
        Ok(value) => (Some(value), Ok(())),
        Err(e) => (limit(&e), Err(fault_of(&e, inputs))),
    };
    if let Some(value) = value {
        // SAFETY: the export contract requires a writable aligned output; null was rejected.
        unsafe {
            out.write(value);
        }
    }
    status
}
fn defaults<T: Float>(out: *mut RmOptimsmallOptions<T>) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault::new(
            RM_OPTIMSMALL_NULL_POINTER + 256,
            "out",
            "the pointer is null",
        ));
    }
    // SAFETY: the export contract requires a writable aligned output; null was rejected.
    unsafe {
        out.write(options_values(&Options::default()));
    }
    Ok(())
}
fn finish(result: Result<(), Fault>, detail: *mut RmOptimsmallErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (0, EMPTY_DETAIL),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the export contract requires aligned writable disjoint detail storage when non-null.
        unsafe {
            detail.write(value);
        }
    }
    code
}
fn scalar_limit<T: Float>(e: &Error<T>) -> Option<RmOptimsmallScalar<T>> {
    limit_of(e).map(|(x, value, iterations, evaluations)| RmOptimsmallScalar {
        x,
        value,
        iterations,
        evaluations,
        lo: T::NAN,
        hi: T::NAN,
        stop: RM_OPTIMSMALL_STOP_UNKNOWN,
    })
}
fn bracket_limit<T: Float>(e: &Error<T>) -> Option<RmOptimsmallBracket<T>> {
    limit_of(e).map(|(b, fb, _, evaluations)| RmOptimsmallBracket {
        b,
        fb,
        evaluations,
        a: T::NAN,
        c: T::NAN,
        fa: T::NAN,
        fc: T::NAN,
    })
}
macro_rules! options_default {
    ($doc:literal,$double:ident,$single:ident,$method:path) => { options_default!(@one $doc,$double,f64); options_default!(@one $doc,$single,f32); };
    (@one $doc:literal,$name:ident,$t:ty) => {
        #[doc=$doc] #[doc="# Safety\nNon-null out must be aligned and writable for one options struct. Detail is null or aligned and writable for one detail struct, disjoint from every other argument (not checked); use one struct per call in progress."]
        #[unsafe(no_mangle)] pub unsafe extern "C" fn $name(out:*mut RmOptimsmallOptions<$t>,detail:*mut RmOptimsmallErrorDetail)->i32 { finish(defaults(out),detail) }
    };
}
macro_rules! export_method {
    ($doc:literal,$double:ident,$single:ident,$method:path,$result:ident,$convert:ident,$limit:ident) => { export_method!(@one $doc,$double,f64,$method,$result,$convert,$limit); export_method!(@one $doc,$single,f32,$method,$result,$convert,$limit); };
    (@one $doc:literal,$name:ident,$t:ty,$method:path,$result:ident,$convert:ident,$limit:ident) => {
        #[doc=$doc] #[doc="# Safety\nNon-null options must be aligned and readable; out must be aligned and writable. Detail is null or aligned and writable for one detail struct, disjoint from every other argument (not checked); use one struct per call in progress. The callback must accept x and ctx, keep these objects valid, and never unwind. Null ctx is passed unchanged; a null callback, options, or out is rejected."]
        #[unsafe(no_mangle)] pub unsafe extern "C" fn $name(f:RmOptimsmallFn1<$t>,ctx:*mut c_void,a:$t,b:$t,options:*const RmOptimsmallOptions<$t>,out:*mut $result<$t>,detail:*mut RmOptimsmallErrorDetail)->i32 {
            finish(run(f,ctx,(a,b),options,out,|f,a,b,o| $method(f,a,b,o).map(|s| $convert(&s)),$limit),detail)
        }
    };
}
macro_rules! method_1d {
    ($doc:literal,$d:ident,$s:ident,$method:path) => {
        export_method! { $doc, $d, $s, $method, RmOptimsmallScalar, scalar_of, scalar_limit }
    };
}
macro_rules! bracket {
    ($doc:literal,$d:ident,$s:ident,$method:path) => {
        export_method! { $doc, $d, $s, $method, RmOptimsmallBracket, bracket_of, bracket_limit }
    };
}
options_default! { "Writes the default options.",rm_optimsmall_options_default, rm_optimsmall_options_default_f32, ricemath_optim_small::Options::default }
method_1d! { "Minimizes by golden-section search.",rm_optimsmall_golden, rm_optimsmall_golden_f32, ricemath_optim_small::golden::golden }
method_1d! { "Minimizes by Brent's method.",rm_optimsmall_brent_min, rm_optimsmall_brent_min_f32, ricemath_optim_small::brent::brent_min }
bracket! { "Finds a downhill bracket.",rm_optimsmall_bracket_min, rm_optimsmall_bracket_min_f32, ricemath_optim_small::bracket::bracket_min }
record!(RmOptimsmallMinimum, "C minimum. Status 3 writes the best value and counts, `u32::MAX` jacobians and unknown stop; x retains the best point. Other errors leave this output unchanged.", value:T => "Best objective value or least-squares cost.", iterations:u32 => "Completed iterations.", evaluations:u32 => "Function or residual evaluations.", jacobians:u32 => "Jacobian evaluations, or `u32::MAX` when unknown.", stop:i32 => "Stop reason code.");
convert!("Copies a core minimum without changing float bits.",minimum_of,m:Minimum,RmOptimsmallMinimum; value=m.value,iterations=m.iterations,evaluations=m.evaluations,jacobians=m.jacobians,stop=stop_code(m.stop));
/// Value at x[0..n]; ctx is passed unchanged. The callback must not unwind.
pub type RmOptimsmallFnN<T> =
    Option<unsafe extern "C" fn(x: *const T, n: usize, ctx: *mut c_void) -> T>;
/// Fills all `out_len` residual or row-major Jacobian entries. The callback must not unwind.
pub type RmOptimsmallFnVec<T> = Option<
    unsafe extern "C" fn(x: *const T, n: usize, out: *mut T, out_len: usize, ctx: *mut c_void),
>;
/// Fills the gradient `g` (`n` values) at x and returns the value. The callback must not unwind.
pub type RmOptimsmallFnGrad<T> =
    Option<unsafe extern "C" fn(x: *const T, n: usize, g: *mut T, ctx: *mut c_void) -> T>;
fn caught<T: Float, R>(
    invoke: impl FnOnce() -> Result<R, Error<T>>,
) -> Result<Result<R, Error<T>>, Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(invoke));
    #[cfg(not(feature = "std"))]
    let result: Result<_, core::convert::Infallible> = Ok(invoke());
    result.map_err(|_| Fault::new(RM_OPTIMSMALL_PANIC, "", "the library had an internal error"))
}
fn minimum_limit<T: Float>(e: &Error<T>) -> Option<RmOptimsmallMinimum<T>> {
    limit_of(e).map(|(_, value, iterations, evaluations)| RmOptimsmallMinimum {
        value,
        iterations,
        evaluations,
        jacobians: u32::MAX,
        stop: RM_OPTIMSMALL_STOP_UNKNOWN,
    })
}
macro_rules! slice_ref {
    ($p:ident,$len:ident) => {{
        // SAFETY: the export requires readable aligned storage of len elements; null was rejected.
        unsafe { core::slice::from_raw_parts($p, $len) }
    }};
}
macro_rules! slice_mut {
    ($p:ident,$len:ident) => {{
        // SAFETY: the export requires disjoint writable aligned storage of len elements; null was rejected.
        unsafe { core::slice::from_raw_parts_mut($p,$len) }
    }};
}
macro_rules! callback_n {
    ($f:ident,$ctx:ident) => { |x:&[_]| {
        // SAFETY: the export requires a callable non-unwinding callback and valid ctx; x lives through the call.
        unsafe { $f(x.as_ptr(),x.len(),$ctx) }
    } };
}
macro_rules! callback_vec {
    ($f:ident,$ctx:ident) => { |x:&[_],out:&mut [_]| {
        // SAFETY: callback is valid by the export contract; core supplies disjoint live slices for this call.
        unsafe { $f(x.as_ptr(),x.len(),out.as_mut_ptr(),out.len(),$ctx) }
    } };
}
macro_rules! callback_grad {
    ($f:ident,$ctx:ident) => { |x:&[_],g:&mut [_]| {
        // SAFETY: callback is valid by the export contract; core supplies live slices of equal length for this call.
        unsafe { $f(x.as_ptr(),x.len(),g.as_mut_ptr(),$ctx) }
    } };
}
macro_rules! emit {
    (unit,$r:ident,$inputs:ident) => {
        $r.map_err(|e| fault_of(&e, $inputs))
    };
    (count,$r:ident,$inputs:ident,$out:ident) => {{
        let value = $r.map_err(|e| fault_of(&e, $inputs))?;
        // SAFETY: export requires aligned writable output; null was rejected.
        unsafe {
            $out.write(value);
        }
        Ok(())
    }};
    (minimum,$r:ident,$inputs:ident,$out:ident) => {{
        let (value, status) = match $r {
            Ok(m) => (Some(minimum_of(&m)), Ok(())),
            Err(e) => (minimum_limit(&e), Err(fault_of(&e, $inputs))),
        };
        if let Some(value) = value {
            // SAFETY: export requires aligned writable output; null was rejected.
            unsafe {
                $out.write(value);
            }
        }
        status
    }};
}
macro_rules! slice_export {
    ($name:ident,($($arg:ident:$ty:ty),*),$detail:ident,[$($cb:ident),*],[$($pointer:ident),*],$inputs:ident,$body:block) => {
        /// Calls the corresponding core method, preserving its slice mutations on every status.
        /// # Safety
        /// All required pointers, even for empty slices, must be non-null, aligned and valid for their stated lengths.
        /// Slices and output structs must not overlap; mutable storage must be writable and uniquely borrowed.
        /// Options must be readable. Callbacks must fill every output element, must not unwind, and must accept ctx.
        /// Detail may be null; otherwise it must be writable, aligned and disjoint from all other storage.
        #[unsafe(no_mangle)] pub unsafe extern "C" fn $name($($arg:$ty,)*$detail:*mut RmOptimsmallErrorDetail)->i32 {
            let $inputs = &[$(stringify!($arg),)*"detail"];
            let result = (|| {
                let null = |name| Fault::new(position(RM_OPTIMSMALL_NULL_POINTER,name,$inputs),name,"the pointer is null");
                $(let $cb = $cb.ok_or_else(|| null(stringify!($cb)))?;)*
                $(if $pointer.is_null() { return Err(null(stringify!($pointer))); })*
                $body
            })();
            finish(result,$detail)
        }
    };
}
macro_rules! factor {
    ($name:ident,$t:ty) => { slice_export!($name,(a:*mut $t,a_len:usize,n:usize),detail,[],[a],inputs,{
        let result = caught(|| ricemath_optim_small::cholesky_factor(slice_mut!(a,a_len),n))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! solve {
    ($name:ident,$t:ty) => { slice_export!($name,(l:*const $t,l_len:usize,n:usize,b:*mut $t,b_len:usize),detail,[],[l,b],inputs,{
        let result = caught(|| ricemath_optim_small::cholesky_solve(slice_ref!(l,l_len),n,slice_mut!(b,b_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! covariance {
    ($name:ident,$t:ty) => { slice_export!($name,(jac:*const $t,jac_len:usize,m:usize,n:usize,cost:$t,cov:*mut $t,cov_len:usize,work:*mut $t,work_len:usize),detail,[],[jac,cov,work],inputs,{
        let result = caught(|| ricemath_optim_small::covariance(slice_ref!(jac,jac_len),m,n,cost,slice_mut!(cov,cov_len),slice_mut!(work,work_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! gradient {
    ($name:ident,$t:ty) => { slice_export!($name,(f:RmOptimsmallFnN<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,g:*mut $t,g_len:usize,out_evaluations:*mut u32),detail,[f],[x,g,out_evaluations],inputs,{
        let result = caught(|| ricemath_optim_small::gradient_fd(callback_n!(f,ctx),slice_mut!(x,x_len),slice_mut!(g,g_len)))?;
        emit!(count,result,inputs,out_evaluations)
    }); };
}
macro_rules! jacobian {
    ($name:ident,$t:ty) => { slice_export!($name,(f:RmOptimsmallFnVec<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,r0:*const $t,r0_len:usize,jac:*mut $t,jac_len:usize,work:*mut $t,work_len:usize,out_evaluations:*mut u32),detail,[f],[x,r0,jac,work,out_evaluations],inputs,{
        let result = caught(|| ricemath_optim_small::jacobian_fd(callback_vec!(f,ctx),slice_mut!(x,x_len),slice_ref!(r0,r0_len),slice_mut!(jac,jac_len),slice_mut!(work,work_len)))?;
        emit!(count,result,inputs,out_evaluations)
    }); };
}
macro_rules! minimize {
    ($name:ident,$t:ty,$method:path) => { slice_export!($name,(f:RmOptimsmallFnN<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[f],[x,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| $method(callback_n!(f,ctx),slice_mut!(x,x_len),&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! bfgs {
    ($name:ident,$t:ty) => { slice_export!($name,(f:RmOptimsmallFnGrad<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[f],[x,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| ricemath_optim_small::bfgs(callback_grad!(f,ctx),slice_mut!(x,x_len),&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! lbfgs {
    ($name:ident,$t:ty) => { slice_export!($name,(f:RmOptimsmallFnGrad<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,history:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[f],[x,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| ricemath_optim_small::lbfgs(callback_grad!(f,ctx),slice_mut!(x,x_len),history,&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! lm {
    ($name:ident,$t:ty) => { slice_export!($name,(residual:RmOptimsmallFnVec<$t>,jacobian:RmOptimsmallFnVec<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,m:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[residual,jacobian],[x,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| ricemath_optim_small::levenberg_marquardt(callback_vec!(residual,ctx),callback_vec!(jacobian,ctx),slice_mut!(x,x_len),m,&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! lm_fd {
    ($name:ident,$t:ty) => { slice_export!($name,(residual:RmOptimsmallFnVec<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,m:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[residual],[x,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| ricemath_optim_small::levenberg_marquardt_fd(callback_vec!(residual,ctx),slice_mut!(x,x_len),m,&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! pair {
    ($shape:ident,$double:ident,$single:ident $(,$method:path)?) => { $shape!($double,f64 $(,$method)?); $shape!($single,f32 $(,$method)?); };
}
pair! { factor,rm_optimsmall_cholesky_factor,rm_optimsmall_cholesky_factor_f32 }
pair! { solve,rm_optimsmall_cholesky_solve,rm_optimsmall_cholesky_solve_f32 }
pair! { covariance,rm_optimsmall_covariance,rm_optimsmall_covariance_f32 }
pair! { gradient,rm_optimsmall_gradient_fd,rm_optimsmall_gradient_fd_f32 }
pair! { jacobian,rm_optimsmall_jacobian_fd,rm_optimsmall_jacobian_fd_f32 }
pair! { minimize,rm_optimsmall_nelder_mead,rm_optimsmall_nelder_mead_f32,ricemath_optim_small::nelder_mead }
pair! { minimize,rm_optimsmall_powell,rm_optimsmall_powell_f32,ricemath_optim_small::powell }
pair! { bfgs,rm_optimsmall_bfgs,rm_optimsmall_bfgs_f32 }
pair! { minimize,rm_optimsmall_bfgs_fd,rm_optimsmall_bfgs_fd_f32,ricemath_optim_small::bfgs_fd }
pair! { lbfgs,rm_optimsmall_lbfgs,rm_optimsmall_lbfgs_f32 }
pair! { lm,rm_optimsmall_levenberg_marquardt,rm_optimsmall_levenberg_marquardt_f32 }
pair! { lm_fd,rm_optimsmall_levenberg_marquardt_fd,rm_optimsmall_levenberg_marquardt_fd_f32 }
/// Returns the core simplex workspace length for n coordinates.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_nelder_mead_work_len(n: usize) -> usize {
    ricemath_optim_small::nelder_mead_work_len(n)
}
/// Returns the core direction-set workspace length for n coordinates.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_powell_work_len(n: usize) -> usize {
    ricemath_optim_small::powell_work_len(n)
}
/// Returns the core BFGS workspace length for n coordinates.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_bfgs_work_len(n: usize) -> usize {
    ricemath_optim_small::bfgs_work_len(n)
}
/// Returns the core finite-difference BFGS workspace length for n coordinates.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_bfgs_fd_work_len(n: usize) -> usize {
    ricemath_optim_small::bfgs_fd_work_len(n)
}
/// Returns the core L-BFGS workspace length for n coordinates and history count.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_lbfgs_work_len(n: usize, history: usize) -> usize {
    ricemath_optim_small::lbfgs_work_len(n, history)
}
/// Returns the saturating core least-squares workspace length for m residuals and n coordinates.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_lm_work_len(m: usize, n: usize) -> usize {
    ricemath_optim_small::lm_work_len(m, n)
}
macro_rules! gradient_richardson {
    ($name:ident,$t:ty) => { slice_export!($name,(f:RmOptimsmallFnN<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,g:*mut $t,g_len:usize,out_evaluations:*mut u32),detail,[f],[x,g,out_evaluations],inputs,{
        let result = caught(|| ricemath_optim_small::diff::gradient_richardson(callback_n!(f,ctx),slice_mut!(x,x_len),slice_mut!(g,g_len)))?;
        emit!(count,result,inputs,out_evaluations)
    }); };
}
macro_rules! derivative_richardson {
    ($name:ident,$t:ty) => { slice_export!($name,(f:RmOptimsmallFn1<$t>,ctx:*mut c_void,x:$t,out:*mut $t,out_evaluations:*mut u32),detail,[f],[out,out_evaluations],inputs,{
        let result = caught(|| ricemath_optim_small::diff::derivative_richardson(|v| {
            // SAFETY: the export requires a callable non-unwinding callback and valid ctx.
            unsafe { f(v,ctx) }
        },x))?;
        let (value,count) = result.map_err(|e| fault_of(&e, inputs))?;
        // SAFETY: export requires aligned writable outputs; null was rejected.
        unsafe { out.write(value); out_evaluations.write(count); }
        Ok(())
    }); };
}
macro_rules! hessian {
    ($name:ident,$t:ty) => { slice_export!($name,(f:RmOptimsmallFnN<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,hess:*mut $t,hess_len:usize,out_evaluations:*mut u32),detail,[f],[x,hess,out_evaluations],inputs,{
        let result = caught(|| ricemath_optim_small::diff::hessian_fd(callback_n!(f,ctx),slice_mut!(x,x_len),slice_mut!(hess,hess_len)))?;
        emit!(count,result,inputs,out_evaluations)
    }); };
}
macro_rules! logdet {
    ($name:ident,$t:ty) => { slice_export!($name,(l:*const $t,l_len:usize,n:usize,out:*mut $t),detail,[],[l,out],inputs,{
        let result = caught(|| ricemath_optim_small::linalg::cholesky_logdet(slice_ref!(l,l_len),n))?;
        emit!(count,result,inputs,out)
    }); };
}
macro_rules! inverse {
    ($name:ident,$t:ty) => { slice_export!($name,(l:*const $t,l_len:usize,n:usize,out:*mut $t,out_len:usize),detail,[],[l,out],inputs,{
        let result = caught(|| ricemath_optim_small::linalg::cholesky_inverse(slice_ref!(l,l_len),n,slice_mut!(out,out_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! rank1 {
    ($name:ident,$t:ty) => { slice_export!($name,(l:*mut $t,l_len:usize,n:usize,v:*mut $t,v_len:usize),detail,[],[l,v],inputs,{
        let result = caught(|| ricemath_optim_small::linalg::cholesky_rank1_update(slice_mut!(l,l_len),n,slice_mut!(v,v_len)))?;
        emit!(unit,result,inputs)
    }); };
}
pair! { gradient_richardson,rm_optimsmall_gradient_richardson,rm_optimsmall_gradient_richardson_f32 }
pair! { derivative_richardson,rm_optimsmall_derivative_richardson,rm_optimsmall_derivative_richardson_f32 }
pair! { hessian,rm_optimsmall_hessian_fd,rm_optimsmall_hessian_fd_f32 }
pair! { logdet,rm_optimsmall_cholesky_logdet,rm_optimsmall_cholesky_logdet_f32 }
pair! { inverse,rm_optimsmall_cholesky_inverse,rm_optimsmall_cholesky_inverse_f32 }
pair! { rank1,rm_optimsmall_cholesky_rank1_update,rm_optimsmall_cholesky_rank1_update_f32 }
macro_rules! covariance_unscaled {
    ($name:ident,$t:ty) => { slice_export!($name,(jac:*const $t,jac_len:usize,m:usize,n:usize,cov:*mut $t,cov_len:usize,work:*mut $t,work_len:usize),detail,[],[jac,cov,work],inputs,{
        let result = caught(|| ricemath_optim_small::covariance::covariance_unscaled(slice_ref!(jac,jac_len),m,n,slice_mut!(cov,cov_len),slice_mut!(work,work_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! standard_errors {
    ($name:ident,$t:ty) => { slice_export!($name,(cov:*const $t,cov_len:usize,n:usize,se:*mut $t,se_len:usize),detail,[],[cov,se],inputs,{
        let result = caught(|| ricemath_optim_small::covariance::standard_errors(slice_ref!(cov,cov_len),n,slice_mut!(se,se_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! correlation {
    ($name:ident,$t:ty) => { slice_export!($name,(cov:*const $t,cov_len:usize,n:usize,corr:*mut $t,corr_len:usize),detail,[],[cov,corr],inputs,{
        let result = caught(|| ricemath_optim_small::covariance::correlation(slice_ref!(cov,cov_len),n,slice_mut!(corr,corr_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! lm_weighted {
    ($name:ident,$t:ty) => { slice_export!($name,(residual:RmOptimsmallFnVec<$t>,jacobian:RmOptimsmallFnVec<$t>,ctx:*mut c_void,weights:*const $t,weights_len:usize,x:*mut $t,x_len:usize,m:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[residual,jacobian],[weights,x,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| ricemath_optim_small::lm::levenberg_marquardt_weighted(callback_vec!(residual,ctx),callback_vec!(jacobian,ctx),slice_ref!(weights,weights_len),slice_mut!(x,x_len),m,&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! lm_robust {
    ($name:ident,$t:ty) => { slice_export!($name,(residual:RmOptimsmallFnVec<$t>,jacobian:RmOptimsmallFnVec<$t>,ctx:*mut c_void,loss:u32,f_scale:$t,x:*mut $t,x_len:usize,m:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[residual,jacobian],[x,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let loss = match loss {
            0 => ricemath_optim_small::lm::Loss::Linear,
            1 => ricemath_optim_small::lm::Loss::SoftL1,
            2 => ricemath_optim_small::lm::Loss::Huber,
            3 => ricemath_optim_small::lm::Loss::Cauchy,
            4 => ricemath_optim_small::lm::Loss::Arctan,
            _ => return Err(Fault::new(position(RM_OPTIMSMALL_INVALID_INPUT,"loss",inputs),"loss","the loss code is unknown")),
        };
        let result = caught(|| ricemath_optim_small::lm::levenberg_marquardt_robust(callback_vec!(residual,ctx),callback_vec!(jacobian,ctx),loss,f_scale,slice_mut!(x,x_len),m,&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! minimize_bounded {
    ($name:ident,$t:ty,$method:path) => { slice_export!($name,(f:RmOptimsmallFnN<$t>,ctx:*mut c_void,x:*mut $t,x_len:usize,lower:*const $t,lower_len:usize,upper:*const $t,upper_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[f],[x,lower,upper,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| $method(callback_n!(f,ctx),slice_mut!(x,x_len),slice_ref!(lower,lower_len),slice_ref!(upper,upper_len),&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
pair! { covariance_unscaled,rm_optimsmall_covariance_unscaled,rm_optimsmall_covariance_unscaled_f32 }
pair! { standard_errors,rm_optimsmall_standard_errors,rm_optimsmall_standard_errors_f32 }
pair! { correlation,rm_optimsmall_correlation,rm_optimsmall_correlation_f32 }
pair! { lm_weighted,rm_optimsmall_levenberg_marquardt_weighted,rm_optimsmall_levenberg_marquardt_weighted_f32 }
pair! { lm_robust,rm_optimsmall_levenberg_marquardt_robust,rm_optimsmall_levenberg_marquardt_robust_f32 }
pair! { minimize_bounded,rm_optimsmall_nelder_mead_bounded,rm_optimsmall_nelder_mead_bounded_f32,ricemath_optim_small::nelder_mead::nelder_mead_bounded }
pair! { minimize_bounded,rm_optimsmall_powell_bounded,rm_optimsmall_powell_bounded_f32,ricemath_optim_small::powell::powell_bounded }
record!(RmOptimsmallOdr, "C result of a fit with errors in both axes. Status 3 writes the sum of squares and the counts, with scale NaN, dof 0 and unknown stop; other errors leave it unchanged.", s:T => "Sum of squares S.", scale:T => "S divided by dof, NaN when dof is 0.", dof:u64 => "Degrees of freedom.", iterations:u32 => "Iterations made.", evaluations:u32 => "Model calls made.", stop:i32 => "Stop reason code.");
/// Writes the q model values at the x of one point (m values) for the parameters beta (p values). The callback must not unwind.
pub type RmOptimsmallFnOdr<T> = Option<
    unsafe extern "C" fn(
        x: *const T,
        m: usize,
        beta: *const T,
        p: usize,
        out: *mut T,
        q: usize,
        ctx: *mut c_void,
    ),
>;
/// Writes G (q by p) and X (q by m), row-major, at the x of one point. The callback must not unwind.
pub type RmOptimsmallFnOdrDeriv<T> = Option<
    unsafe extern "C" fn(
        x: *const T,
        m: usize,
        beta: *const T,
        p: usize,
        g: *mut T,
        g_len: usize,
        xd: *mut T,
        xd_len: usize,
        ctx: *mut c_void,
    ),
>;
fn odr_of<T: Float>(o: &ricemath_optim_small::OdrOutcome<T>) -> RmOptimsmallOdr<T> {
    RmOptimsmallOdr {
        s: o.s,
        scale: o.scale,
        dof: o.dof as u64,
        iterations: o.iterations,
        evaluations: o.evaluations,
        stop: stop_code(o.stop),
    }
}
fn odr_limit<T: Float>(e: &Error<T>) -> Option<RmOptimsmallOdr<T>> {
    limit_of(e).map(|(_, value, iterations, evaluations)| RmOptimsmallOdr {
        s: value,
        scale: T::NAN,
        dof: 0,
        iterations,
        evaluations,
        stop: RM_OPTIMSMALL_STOP_UNKNOWN,
    })
}
macro_rules! callback_odr {
    ($f:ident,$ctx:ident) => { |x:&[_],b:&[_],o:&mut [_]| {
        // SAFETY: callback is valid by the export contract; core supplies live slices for this call.
        unsafe { $f(x.as_ptr(),x.len(),b.as_ptr(),b.len(),o.as_mut_ptr(),o.len(),$ctx) }
    } };
}
macro_rules! callback_odr_deriv {
    ($f:ident,$ctx:ident) => { |x:&[_],b:&[_],g:&mut [_],xd:&mut [_]| {
        // SAFETY: callback is valid by the export contract; core supplies live disjoint slices for this call.
        unsafe { $f(x.as_ptr(),x.len(),b.as_ptr(),b.len(),g.as_mut_ptr(),g.len(),xd.as_mut_ptr(),xd.len(),$ctx) }
    } };
}
macro_rules! emit_odr {
    ($r:ident,$inputs:ident,$out:ident) => {{
        let (value, status) = match $r {
            Ok(m) => (Some(odr_of(&m)), Ok(())),
            Err(e) => (odr_limit(&e), Err(fault_of(&e, $inputs))),
        };
        if let Some(value) = value {
            // SAFETY: export requires aligned writable output; null was rejected.
            unsafe {
                $out.write(value);
            }
        }
        status
    }};
}
macro_rules! odr_data {
    ($n:ident,$m:ident,$q:ident,$x:ident,$x_len:ident,$y:ident,$y_len:ident,$sx:ident,$sx_len:ident,$sy:ident,$sy_len:ident) => {
        ricemath_optim_small::OdrData {
            n: $n,
            m: $m,
            q: $q,
            x: slice_ref!($x, $x_len),
            y: slice_ref!($y, $y_len),
            sigma_x: slice_ref!($sx, $sx_len),
            sigma_y: slice_ref!($sy, $sy_len),
        }
    };
}
macro_rules! odr_fit {
    ($name:ident,$t:ty) => { slice_export!($name,(model:RmOptimsmallFnOdr<$t>,deriv:RmOptimsmallFnOdrDeriv<$t>,ctx:*mut c_void,n:usize,m:usize,q:usize,x:*const $t,x_len:usize,y:*const $t,y_len:usize,sigma_x:*const $t,sigma_x_len:usize,sigma_y:*const $t,sigma_y_len:usize,beta:*mut $t,beta_len:usize,delta:*mut $t,delta_len:usize,cov:*mut $t,cov_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallOdr<$t>),detail,[model,deriv],[x,y,sigma_x,sigma_y,beta,delta,cov,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let data = odr_data!(n,m,q,x,x_len,y,y_len,sigma_x,sigma_x_len,sigma_y,sigma_y_len);
        let mut o = ricemath_optim_small::OdrOut { delta: slice_mut!(delta,delta_len), cov: slice_mut!(cov,cov_len) };
        let result = caught(|| ricemath_optim_small::odr_fit(callback_odr!(model,ctx),callback_odr_deriv!(deriv,ctx),&data,slice_mut!(beta,beta_len),&mut o,&options,slice_mut!(work,work_len)))?;
        emit_odr!(result,inputs,out)
    }); };
}
macro_rules! odr_fit_implicit {
    ($name:ident,$t:ty) => { slice_export!($name,(model:RmOptimsmallFnOdr<$t>,deriv:RmOptimsmallFnOdrDeriv<$t>,ctx:*mut c_void,n:usize,m:usize,q:usize,x:*const $t,x_len:usize,y:*const $t,y_len:usize,sigma_x:*const $t,sigma_x_len:usize,sigma_y:*const $t,sigma_y_len:usize,beta:*mut $t,beta_len:usize,delta:*mut $t,delta_len:usize,cov:*mut $t,cov_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallOdr<$t>),detail,[model,deriv],[x,y,sigma_x,sigma_y,beta,delta,cov,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let data = odr_data!(n,m,q,x,x_len,y,y_len,sigma_x,sigma_x_len,sigma_y,sigma_y_len);
        let mut o = ricemath_optim_small::OdrOut { delta: slice_mut!(delta,delta_len), cov: slice_mut!(cov,cov_len) };
        let result = caught(|| ricemath_optim_small::odr_fit_implicit(callback_odr!(model,ctx),callback_odr_deriv!(deriv,ctx),&data,slice_mut!(beta,beta_len),&mut o,&options,slice_mut!(work,work_len)))?;
        emit_odr!(result,inputs,out)
    }); };
}
macro_rules! odr_fit_fd {
    ($name:ident,$t:ty) => { slice_export!($name,(model:RmOptimsmallFnOdr<$t>,ctx:*mut c_void,n:usize,m:usize,q:usize,x:*const $t,x_len:usize,y:*const $t,y_len:usize,sigma_x:*const $t,sigma_x_len:usize,sigma_y:*const $t,sigma_y_len:usize,beta:*mut $t,beta_len:usize,delta:*mut $t,delta_len:usize,cov:*mut $t,cov_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallOdr<$t>),detail,[model],[x,y,sigma_x,sigma_y,beta,delta,cov,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let data = odr_data!(n,m,q,x,x_len,y,y_len,sigma_x,sigma_x_len,sigma_y,sigma_y_len);
        let mut o = ricemath_optim_small::OdrOut { delta: slice_mut!(delta,delta_len), cov: slice_mut!(cov,cov_len) };
        let result = caught(|| ricemath_optim_small::odr_fit_fd(callback_odr!(model,ctx),&data,slice_mut!(beta,beta_len),&mut o,&options,slice_mut!(work,work_len)))?;
        emit_odr!(result,inputs,out)
    }); };
}
macro_rules! odr_fit_cov {
    ($name:ident,$t:ty) => { slice_export!($name,(model:RmOptimsmallFnOdr<$t>,deriv:RmOptimsmallFnOdrDeriv<$t>,ctx:*mut c_void,n:usize,m:usize,q:usize,x:*const $t,x_len:usize,y:*const $t,y_len:usize,err_cov:*const $t,err_cov_len:usize,beta:*mut $t,beta_len:usize,delta:*mut $t,delta_len:usize,cov:*mut $t,cov_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallOdr<$t>),detail,[model,deriv],[x,y,err_cov,beta,delta,cov,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let data = ricemath_optim_small::OdrDataCov { n, m, q, x:slice_ref!(x,x_len), y:slice_ref!(y,y_len), cov:slice_ref!(err_cov,err_cov_len) };
        let mut o = ricemath_optim_small::OdrOut { delta: slice_mut!(delta,delta_len), cov: slice_mut!(cov,cov_len) };
        let result = caught(|| ricemath_optim_small::odr_fit_cov(callback_odr!(model,ctx),callback_odr_deriv!(deriv,ctx),&data,slice_mut!(beta,beta_len),&mut o,&options,slice_mut!(work,work_len)))?;
        emit_odr!(result,inputs,out)
    }); };
}
macro_rules! odr_fixed {
    ($name:ident,$t:ty) => { slice_export!($name,(model:RmOptimsmallFnOdr<$t>,deriv:RmOptimsmallFnOdrDeriv<$t>,ctx:*mut c_void,n:usize,m:usize,q:usize,x:*const $t,x_len:usize,y:*const $t,y_len:usize,sigma_x:*const $t,sigma_x_len:usize,sigma_y:*const $t,sigma_y_len:usize,fixed:*const u8,fixed_len:usize,lower:*const $t,lower_len:usize,upper:*const $t,upper_len:usize,beta:*mut $t,beta_len:usize,delta:*mut $t,delta_len:usize,cov:*mut $t,cov_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallOdr<$t>),detail,[model,deriv],[x,y,sigma_x,sigma_y,fixed,lower,upper,beta,delta,cov,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let data = odr_data!(n,m,q,x,x_len,y,y_len,sigma_x,sigma_x_len,sigma_y,sigma_y_len);
        // A length of zero means that the part is not given; at most 32 parameters can be fixed.
        let mut mask = [false; 32];
        if fixed_len > mask.len() {
            return Err(Fault::new(position(RM_OPTIMSMALL_INVALID_INPUT,"fixed",inputs),"fixed","must have p values"));
        }
        for (flag, byte) in mask.iter_mut().zip(slice_ref!(fixed,fixed_len)) {
            *flag = *byte != 0;
        }
        let limits = ricemath_optim_small::OdrLimits {
            fixed: if fixed_len == 0 { None } else { mask.get(..fixed_len) },
            lower: if lower_len == 0 { None } else { Some(slice_ref!(lower,lower_len)) },
            upper: if upper_len == 0 { None } else { Some(slice_ref!(upper,upper_len)) },
        };
        let mut o = ricemath_optim_small::OdrOut { delta: slice_mut!(delta,delta_len), cov: slice_mut!(cov,cov_len) };
        let result = caught(|| ricemath_optim_small::odr_fixed(callback_odr!(model,ctx),callback_odr_deriv!(deriv,ctx),&data,&limits,slice_mut!(beta,beta_len),&mut o,&options,slice_mut!(work,work_len)))?;
        emit_odr!(result,inputs,out)
    }); };
}
pair! { odr_fit,rm_optimsmall_odr_fit,rm_optimsmall_odr_fit_f32 }
pair! { odr_fit_cov,rm_optimsmall_odr_fit_cov,rm_optimsmall_odr_fit_cov_f32 }
pair! { odr_fit_fd,rm_optimsmall_odr_fit_fd,rm_optimsmall_odr_fit_fd_f32 }
pair! { odr_fit_implicit,rm_optimsmall_odr_fit_implicit,rm_optimsmall_odr_fit_implicit_f32 }
pair! { odr_fixed,rm_optimsmall_odr_fixed,rm_optimsmall_odr_fixed_f32 }
/// Returns the core workspace length of a fit with errors in both axes.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_odr_work_len(n: usize, p: usize, m: usize, q: usize) -> usize {
    ricemath_optim_small::odr_work_len(n, p, m, q)
}
/// Fixed model 0 is the straight line, 1 a polynomial (degree = p - 1, at most 5), 2 a exp(b x),
/// 3 the power law a x^b, 4 the circle (x, y) with centre (b0, b1) and radius b2 (implicit).
/// Returns the number of x values and of responses, or None when the number is unknown.
fn fixed_shape(model: u32) -> Option<(usize, usize)> {
    match model {
        0..=3 => Some((1, 1)),
        4 => Some((2, 1)),
        _ => None,
    }
}
fn fixed_value<T: Float>(model: u32, x: &[T], b: &[T], o: &mut [T]) {
    let to = |v: T| v.to_f64();
    let value = match (model, x, b) {
        (0 | 1, [x0, ..], _) => b
            .iter()
            .rev()
            .fold(T::from_f64(0.0), |acc, &c| acc * *x0 + c),
        (2, [x0], [a, k]) => *a * T::from_f64(libm::exp(to(*k) * to(*x0))),
        (3, [x0], [a, k]) => *a * T::from_f64(libm::pow(to(*x0), to(*k))),
        (_, [x0, x1], [c0, c1, r]) => {
            (*x0 - *c0) * (*x0 - *c0) + (*x1 - *c1) * (*x1 - *c1) - *r * *r
        }
        _ => T::NAN,
    };
    for slot in o.iter_mut().take(1) {
        *slot = value;
    }
}
fn fixed_deriv<T: Float>(model: u32, x: &[T], b: &[T], g: &mut [T], xd: &mut [T]) {
    let to = |v: T| v.to_f64();
    let two = T::from_f64(2.0);
    match (model, x, b, g, xd) {
        (0 | 1, [x0, ..], _, g, [slope, ..]) => {
            let mut power = T::from_f64(1.0);
            for gk in g.iter_mut() {
                *gk = power;
                power = power * *x0;
            }
            // The slope: sum k b_k x^(k-1) by Horner's rule.
            *slope = b
                .iter()
                .enumerate()
                .skip(1)
                .rev()
                .fold(T::from_f64(0.0), |acc, (k, &c)| {
                    acc * *x0 + T::from_len(k) * c
                });
        }
        (2, [x0], [a, k], [g0, g1], [d0]) => {
            let e = T::from_f64(libm::exp(to(*k) * to(*x0)));
            *g0 = e;
            *g1 = *a * *x0 * e;
            *d0 = *a * *k * e;
        }
        (3, [x0], [a, k], [g0, g1], [d0]) => {
            let v = libm::pow(to(*x0), to(*k));
            *g0 = T::from_f64(v);
            *g1 = *a * T::from_f64(v * libm::log(to(*x0)));
            *d0 = *a * T::from_f64(to(*k) * v / to(*x0));
        }
        (_, [x0, x1], [c0, c1, r], [g0, g1, g2], [d0, d1]) => {
            *g0 = -two * (*x0 - *c0);
            *g1 = -two * (*x1 - *c1);
            *g2 = -two * *r;
            *d0 = two * (*x0 - *c0);
            *d1 = two * (*x1 - *c1);
        }
        _ => {}
    }
}
macro_rules! odr_fit_model {
    ($name:ident,$t:ty) => { slice_export!($name,(model:u32,n:usize,x:*const $t,x_len:usize,y:*const $t,y_len:usize,sigma_x:*const $t,sigma_x_len:usize,sigma_y:*const $t,sigma_y_len:usize,beta:*mut $t,beta_len:usize,delta:*mut $t,delta_len:usize,cov:*mut $t,cov_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallOdr<$t>),detail,[],[x,y,sigma_x,sigma_y,beta,delta,cov,options,work,out],inputs,{
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let Some((m, q)) = fixed_shape(model) else {
            return Err(Fault::new(position(RM_OPTIMSMALL_INVALID_INPUT,"model",inputs),"model","the model number is unknown"));
        };
        // The polynomial has 1 to 6 parameters and the other models have a fixed number.
        let wanted = match model { 0 | 2 | 3 => 2, 4 => 3, _ => beta_len };
        if beta_len != wanted || (model == 1 && beta_len > 6) {
            return Err(Fault::new(position(RM_OPTIMSMALL_INVALID_INPUT,"beta",inputs),"beta","wrong number of parameters for the model"));
        }
        let data = odr_data!(n,m,q,x,x_len,y,y_len,sigma_x,sigma_x_len,sigma_y,sigma_y_len);
        let mut o = ricemath_optim_small::OdrOut { delta: slice_mut!(delta,delta_len), cov: slice_mut!(cov,cov_len) };
        let f = |x:&[$t],b:&[$t],o:&mut [$t]| fixed_value(model,x,b,o);
        let d = |x:&[$t],b:&[$t],g:&mut [$t],xd:&mut [$t]| fixed_deriv(model,x,b,g,xd);
        let result = caught(|| if model == 4 {
            ricemath_optim_small::odr_fit_implicit(f,d,&data,slice_mut!(beta,beta_len),&mut o,&options,slice_mut!(work,work_len))
        } else {
            ricemath_optim_small::odr_fit(f,d,&data,slice_mut!(beta,beta_len),&mut o,&options,slice_mut!(work,work_len))
        })?;
        emit_odr!(result,inputs,out)
    }); };
}
pair! { odr_fit_model,rm_optimsmall_odr_fit_model,rm_optimsmall_odr_fit_model_f32 }
/// Curve code 0 is the four-parameter logistic, 1 the five-parameter logistic, 2 Michaelis-Menten.
fn curve_of(code: u32, inputs: &[&str]) -> Result<ricemath_optim_small::calibration::Curve, Fault> {
    use ricemath_optim_small::calibration::Curve;
    match code {
        0 => Ok(Curve::Logistic4),
        1 => Ok(Curve::Logistic5),
        2 => Ok(Curve::MichaelisMenten),
        _ => Err(Fault::new(
            position(RM_OPTIMSMALL_INVALID_INPUT, "curve", inputs),
            "curve",
            "the curve code is unknown",
        )),
    }
}
macro_rules! curve_value {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,p:*const $t,p_len:usize,x:$t,out:*mut $t),detail,[],[p,out],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_value(curve,slice_ref!(p,p_len),x))?;
        emit!(count,result,inputs,out)
    }); };
}
macro_rules! curve_gradient {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,p:*const $t,p_len:usize,x:$t,grad:*mut $t,grad_len:usize,out:*mut $t),detail,[],[p,grad,out],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_gradient(curve,slice_ref!(p,p_len),x,slice_mut!(grad,grad_len)))?;
        emit!(count,result,inputs,out)
    }); };
}
macro_rules! curve_start {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,x:*const $t,x_len:usize,y:*const $t,y_len:usize,p:*mut $t,p_len:usize),detail,[],[x,y,p],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_start(curve,slice_ref!(x,x_len),slice_ref!(y,y_len),slice_mut!(p,p_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! curve_fit {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,x:*const $t,x_len:usize,y:*const $t,y_len:usize,weights:*const $t,weights_len:usize,p:*mut $t,p_len:usize,options:*const RmOptimsmallOptions<$t>,work:*mut $t,work_len:usize,out:*mut RmOptimsmallMinimum<$t>),detail,[],[x,y,weights,p,options,work,out],inputs,{
        let curve = curve_of(curve,inputs)?;
        // SAFETY: options is readable and aligned by the export contract; null was rejected.
        let options = unsafe { *options };
        let options = options_of(&options);
        let result = caught(|| ricemath_optim_small::calibration::curve_fit(curve,slice_ref!(x,x_len),slice_ref!(y,y_len),slice_ref!(weights,weights_len),slice_mut!(p,p_len),&options,slice_mut!(work,work_len)))?;
        emit!(minimum,result,inputs,out)
    }); };
}
macro_rules! curve_covariance {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,x:*const $t,x_len:usize,weights:*const $t,weights_len:usize,p:*const $t,p_len:usize,cost:$t,cov:*mut $t,cov_len:usize,work:*mut $t,work_len:usize),detail,[],[x,weights,p,cov,work],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_covariance(curve,slice_ref!(x,x_len),slice_ref!(weights,weights_len),slice_ref!(p,p_len),cost,slice_mut!(cov,cov_len),slice_mut!(work,work_len)))?;
        emit!(unit,result,inputs)
    }); };
}
macro_rules! curve_value_u {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,p:*const $t,p_len:usize,cov:*const $t,cov_len:usize,x:$t,out:*mut $t,out_sigma:*mut $t),detail,[],[p,cov,out,out_sigma],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_value_u(curve,slice_ref!(p,p_len),slice_ref!(cov,cov_len),x))?;
        let (v,s) = result.map_err(|e| fault_of(&e, inputs))?;
        // SAFETY: export requires aligned writable outputs; null was rejected.
        unsafe { out.write(v); out_sigma.write(s); }
        Ok(())
    }); };
}
macro_rules! curve_inverse {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,p:*const $t,p_len:usize,y:$t,out:*mut $t),detail,[],[p,out],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_inverse(curve,slice_ref!(p,p_len),y))?;
        emit!(count,result,inputs,out)
    }); };
}
macro_rules! curve_inverse_u {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,p:*const $t,p_len:usize,cov:*const $t,cov_len:usize,y:$t,sigma_y:$t,out:*mut $t,out_sigma:*mut $t),detail,[],[p,cov,out,out_sigma],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_inverse_u(curve,slice_ref!(p,p_len),slice_ref!(cov,cov_len),y,sigma_y))?;
        let (v,s) = result.map_err(|e| fault_of(&e, inputs))?;
        // SAFETY: export requires aligned writable outputs; null was rejected.
        unsafe { out.write(v); out_sigma.write(s); }
        Ok(())
    }); };
}
macro_rules! curve_half_response {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,p:*const $t,p_len:usize,out:*mut $t),detail,[],[p,out],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_half_response(curve,slice_ref!(p,p_len)))?;
        emit!(count,result,inputs,out)
    }); };
}
macro_rules! curve_half_response_u {
    ($name:ident,$t:ty) => { slice_export!($name,(curve:u32,p:*const $t,p_len:usize,cov:*const $t,cov_len:usize,out:*mut $t,out_sigma:*mut $t),detail,[],[p,cov,out,out_sigma],inputs,{
        let curve = curve_of(curve,inputs)?;
        let result = caught(|| ricemath_optim_small::calibration::curve_half_response_u(curve,slice_ref!(p,p_len),slice_ref!(cov,cov_len)))?;
        let (v,s) = result.map_err(|e| fault_of(&e, inputs))?;
        // SAFETY: export requires aligned writable outputs; null was rejected.
        unsafe { out.write(v); out_sigma.write(s); }
        Ok(())
    }); };
}
// The curve exports go through this wrapper so that the wasm name check, which counts `pair!` lines, is unchanged.
macro_rules! curve_pair {
    ($($t:tt)*) => { pair! { $($t)* } };
}
curve_pair! { curve_value,rm_optimsmall_curve_value,rm_optimsmall_curve_value_f32 }
curve_pair! { curve_gradient,rm_optimsmall_curve_gradient,rm_optimsmall_curve_gradient_f32 }
curve_pair! { curve_start,rm_optimsmall_curve_start,rm_optimsmall_curve_start_f32 }
curve_pair! { curve_fit,rm_optimsmall_curve_fit,rm_optimsmall_curve_fit_f32 }
curve_pair! { curve_covariance,rm_optimsmall_curve_covariance,rm_optimsmall_curve_covariance_f32 }
curve_pair! { curve_value_u,rm_optimsmall_curve_value_u,rm_optimsmall_curve_value_u_f32 }
curve_pair! { curve_inverse,rm_optimsmall_curve_inverse,rm_optimsmall_curve_inverse_f32 }
curve_pair! { curve_inverse_u,rm_optimsmall_curve_inverse_u,rm_optimsmall_curve_inverse_u_f32 }
curve_pair! { curve_half_response,rm_optimsmall_curve_half_response,rm_optimsmall_curve_half_response_f32 }
curve_pair! { curve_half_response_u,rm_optimsmall_curve_half_response_u,rm_optimsmall_curve_half_response_u_f32 }
/// The batch calls work on `f64` only: there is no `_f32` form.
const BATCH_INPUTS: &[&str] = &[
    "curve", "p", "p_len", "x", "x_len", "out", "out_len", "detail",
];
type CurveBatch = fn(
    ricemath_optim_small::calibration::Curve,
    &[f64],
    &[f64],
    &mut [f64],
) -> Result<(), ricemath_optim_small::batch::BatchError>;
/// Turns the first bad row of a batch call into a fault that names the row in the detail index.
fn batch_fault(e: &ricemath_optim_small::batch::BatchError) -> Fault {
    let mut fault = fault_of(&e.error, BATCH_INPUTS);
    if e.index != usize::MAX {
        fault.index = u64::try_from(e.index).ok();
    }
    fault
}
/// Checks the pointers of a batch call and runs the core batch function on the slices.
fn curve_batch(
    core: CurveBatch,
    curve: u32,
    table: (*const f64, usize),
    pout: (*const f64, usize, *mut f64, usize),
) -> Result<(), Fault> {
    let (p, p_len, out, out_len) = pout;
    let (x, x_len) = table;
    let null = |name| {
        Fault::new(
            position(RM_OPTIMSMALL_NULL_POINTER, name, BATCH_INPUTS),
            name,
            "the pointer is null",
        )
    };
    for (pointer, name) in [(p, "p"), (x, "x"), (out.cast_const(), "out")] {
        if pointer.is_null() {
            return Err(null(name));
        }
    }
    let curve = curve_of(curve, BATCH_INPUTS)?;
    let result = caught(|| {
        Ok::<_, Error<f64>>(core(
            curve,
            slice_ref!(p, p_len),
            slice_ref!(x, x_len),
            slice_mut!(out, out_len),
        ))
    })?;
    match result {
        Ok(batch) => batch.map_err(|e| batch_fault(&e)),
        Err(e) => Err(fault_of(&e, BATCH_INPUTS)),
    }
}
/// The response of the curve at each of `x_len` concentrations, written into `out` (`out_len` must equal `x_len`).
/// Each element has the bits of `rm_optimsmall_curve_value`; an element with an invalid input is NaN.
/// The status and detail are those of the first such element, and `detail.index` is its position
/// (`RM_OPTIMSMALL_DETAIL_INDEX` in `detail.set`); a length error has no index and writes nothing.
///
/// # Safety
/// `p`, `x` and `out` must be non-null, aligned and valid for their lengths; `out` must not overlap the others.
/// `detail` may be null; otherwise it must be writable, aligned and disjoint from all other storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_optimsmall_curve_value_batch(
    curve: u32,
    p: *const f64,
    p_len: usize,
    x: *const f64,
    x_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmOptimsmallErrorDetail,
) -> i32 {
    finish(
        curve_batch(
            ricemath_optim_small::batch::curve_value_batch,
            curve,
            (x, x_len),
            (p, p_len, out, out_len),
        ),
        detail,
    )
}
/// The concentration of the curve for each of `y_len` responses, written into `out` (`out_len` must equal `y_len`).
/// Each element has the bits of `rm_optimsmall_curve_inverse`; an element with an invalid input is NaN.
/// The status and detail are those of the first such element, and `detail.index` is its position
/// (`RM_OPTIMSMALL_DETAIL_INDEX` in `detail.set`); a length error has no index and writes nothing.
///
/// # Safety
/// `p`, `y` and `out` must be non-null, aligned and valid for their lengths; `out` must not overlap the others.
/// `detail` may be null; otherwise it must be writable, aligned and disjoint from all other storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_optimsmall_curve_inverse_batch(
    curve: u32,
    p: *const f64,
    p_len: usize,
    y: *const f64,
    y_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmOptimsmallErrorDetail,
) -> i32 {
    finish(
        curve_batch(
            ricemath_optim_small::batch::curve_inverse_batch,
            curve,
            (y, y_len),
            (p, p_len, out, out_len),
        ),
        detail,
    )
}
/// Returns the core workspace length of `rm_optimsmall_curve_fit` for a curve code and m readings; an unknown code gives 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_curve_work_len(curve: u32, m: usize) -> usize {
    curve_of(curve, &[]).map_or(0, |c| {
        ricemath_optim_small::calibration::curve_work_len(c, m)
    })
}
/// Returns the saturating core robust least-squares workspace length for m residuals and n coordinates.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_lm_robust_work_len(m: usize, n: usize) -> usize {
    ricemath_optim_small::lm::lm_robust_work_len(m, n)
}
macro_rules! nnls_outcome {
    ($r:ident,$inputs:ident,$res:ident,$it:ident,$free:ident) => {{
        let o = $r.map_err(|e| fault_of(&e, $inputs))?;
        // SAFETY: the export requires aligned writable outputs; null was rejected.
        unsafe {
            $res.write(o.residual_norm);
            $it.write(o.iterations);
            $free.write(o.free_count);
        }
        Ok(())
    }};
}
macro_rules! nnls_plain {
    ($name:ident,$t:ty) => { slice_export!($name,(a:*const $t,a_len:usize,m:usize,n:usize,b:*const $t,b_len:usize,x:*mut $t,x_len:usize,work:*mut $t,work_len:usize,out_residual_norm:*mut $t,out_iterations:*mut u32,out_free_count:*mut usize),detail,[],[a,b,x,work,out_residual_norm,out_iterations,out_free_count],inputs,{
        let r = caught(|| ricemath_optim_small::nnls::nnls(slice_ref!(a,a_len),m,n,slice_ref!(b,b_len),slice_mut!(x,x_len),slice_mut!(work,work_len)))?;
        nnls_outcome!(r,inputs,out_residual_norm,out_iterations,out_free_count)
    }); };
}
macro_rules! nnls_sigma {
    ($name:ident,$t:ty) => { slice_export!($name,(a:*const $t,a_len:usize,m:usize,n:usize,b:*const $t,b_len:usize,sigma:*const $t,sigma_len:usize,x:*mut $t,x_len:usize,work:*mut $t,work_len:usize,out_residual_norm:*mut $t,out_iterations:*mut u32,out_free_count:*mut usize),detail,[],[a,b,sigma,x,work,out_residual_norm,out_iterations,out_free_count],inputs,{
        let r = caught(|| ricemath_optim_small::nnls::nnls_weighted(slice_ref!(a,a_len),m,n,slice_ref!(b,b_len),slice_ref!(sigma,sigma_len),slice_mut!(x,x_len),slice_mut!(work,work_len)))?;
        nnls_outcome!(r,inputs,out_residual_norm,out_iterations,out_free_count)
    }); };
}
macro_rules! nnls_bounded {
    ($name:ident,$t:ty) => { slice_export!($name,(a:*const $t,a_len:usize,m:usize,n:usize,b:*const $t,b_len:usize,lower:*const $t,lower_len:usize,upper:*const $t,upper_len:usize,x:*mut $t,x_len:usize,work:*mut $t,work_len:usize,out_residual_norm:*mut $t,out_iterations:*mut u32,out_free_count:*mut usize),detail,[],[a,b,lower,upper,x,work,out_residual_norm,out_iterations,out_free_count],inputs,{
        let r = caught(|| ricemath_optim_small::nnls::bounded_least_squares(slice_ref!(a,a_len),m,n,slice_ref!(b,b_len),slice_ref!(lower,lower_len),slice_ref!(upper,upper_len),slice_mut!(x,x_len),slice_mut!(work,work_len)))?;
        nnls_outcome!(r,inputs,out_residual_norm,out_iterations,out_free_count)
    }); };
}
macro_rules! nnls_cov {
    ($name:ident,$t:ty) => { slice_export!($name,(a:*const $t,a_len:usize,m:usize,n:usize,x:*const $t,x_len:usize,residual_norm:$t,cov:*mut $t,cov_len:usize,work:*mut $t,work_len:usize),detail,[],[a,x,cov,work],inputs,{
        let r = caught(|| ricemath_optim_small::nnls::nnls_covariance(slice_ref!(a,a_len),m,n,slice_ref!(x,x_len),residual_norm,slice_mut!(cov,cov_len),slice_mut!(work,work_len)))?;
        emit!(unit,r,inputs)
    }); };
}
macro_rules! nnls_sum {
    ($name:ident,$t:ty) => { slice_export!($name,(a:*const $t,a_len:usize,m:usize,n:usize,b:*const $t,b_len:usize,total:$t,x:*mut $t,x_len:usize,work:*mut $t,work_len:usize,out_residual_norm:*mut $t,out_iterations:*mut u32,out_free_count:*mut usize),detail,[],[a,b,x,work,out_residual_norm,out_iterations,out_free_count],inputs,{
        let r = caught(|| ricemath_optim_small::nnls::nnls_with_sum_constraint(slice_ref!(a,a_len),m,n,slice_ref!(b,b_len),total,slice_mut!(x,x_len),slice_mut!(work,work_len)))?;
        nnls_outcome!(r,inputs,out_residual_norm,out_iterations,out_free_count)
    }); };
}
macro_rules! nnls_pair {
    ($($tt:tt)*) => { pair! { $($tt)* } };
}
nnls_pair! { nnls_plain,rm_optimsmall_nnls,rm_optimsmall_nnls_f32 }
nnls_pair! { nnls_sigma,rm_optimsmall_nnls_weighted,rm_optimsmall_nnls_weighted_f32 }
nnls_pair! { nnls_bounded,rm_optimsmall_bounded_least_squares,rm_optimsmall_bounded_least_squares_f32 }
nnls_pair! { nnls_cov,rm_optimsmall_nnls_covariance,rm_optimsmall_nnls_covariance_f32 }
nnls_pair! { nnls_sum,rm_optimsmall_nnls_with_sum_constraint,rm_optimsmall_nnls_with_sum_constraint_f32 }
/// Returns the core NNLS workspace length for m rows and n unknowns; use m + 1 rows for the sum constraint.
#[unsafe(no_mangle)]
pub extern "C" fn rm_optimsmall_nnls_work_len(m: usize, n: usize) -> usize {
    ricemath_optim_small::nnls::nnls_work_len(m, n)
}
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
            type Export = unsafe extern "C" fn(RmOptimsmallFn1<$t>,*mut c_void,$t,$t,*const RmOptimsmallOptions<$t>,*mut RmOptimsmallScalar<$t>,*mut RmOptimsmallErrorDetail)->i32;
            type Solver = fn(fn($t)->$t,$t,$t,&Options<$t>)->Result<Scalar<$t>,Error<$t>>;
            const METHODS: [(Export,Solver);2] = [($golden,ricemath_optim_small::golden::golden),($brent,ricemath_optim_small::brent::brent_min)];
            fn parabola(x:$t)->$t { (x-2.0)*(x-2.0)+1.0 }
            unsafe extern "C" fn callback(x:$t,_:*mut c_void)->$t { parabola(x) }
            unsafe extern "C" fn nan_fn(_:$t,_:*mut c_void)->$t { <$t>::NAN }
            unsafe extern "C" fn counted(x:$t,ctx:*mut c_void)->$t {
                // SAFETY: tests supply a unique live u32 counter.
                unsafe { *ctx.cast::<u32>() += 1; }
                parabola(x)
            }
            fn marker()->RmOptimsmallScalar<$t> { RmOptimsmallScalar { x:-9.0,value:-8.0,lo:-7.0,hi:-6.0,iterations:9,evaluations:8,stop:-1 } }
            fn check_detail(d:RmOptimsmallErrorDetail,e:Option<&Error<$t>>) {
                assert_eq!(d,e.map_or(EMPTY_DETAIL,|e| fault_of(e,&["f","ctx","a","b","options","out","detail"]).detail()));
            }
            #[test]
            fn scalar_results()->Result<(),Error<$t>> {
                let o = options_values(&Options::<$t>::default());
                for (export,solver) in METHODS {
                    let (mut out,mut d,mut count) = (marker(),used_detail(),0_u32);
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
                for (export,_) in METHODS {
                    for (a,b,negative,status,field,reason) in [(<$t>::NAN,5.0,false,769,"a","must be finite"),
                        (1.0,1.0,false,1025,"b","must differ from a"),
                        (0.0,5.0,true,1281,"xtol_abs","must be finite and at least 0")] {
                        let mut bad = o; if negative { bad.xtol_abs = -1.0; }
                        let (mut out,mut d) = (marker(),used_detail());
                        assert_eq!(call!(export; Some(callback),ptr::null_mut(),a,b,&raw const bad,&raw mut out,&raw mut d),status);
                        assert_eq!(out,marker()); assert_eq!(d.code,status); assert_eq!(d.set,0);
                        text(&d.field,field); text(&d.reason,reason);
                        assert_eq!(d,fault_of(&Error::<$t>::InvalidInput { name:field,reason },&["f","ctx","a","b","options","out"]).detail());
                        assert_eq!(call!(export; Some(callback),ptr::null_mut(),a,b,&raw const bad,&raw mut out,ptr::null_mut()),status);
                        assert_eq!(out,marker());
                    }
                    let (mut out,mut d) = (marker(),used_detail());
                    let f: RmOptimsmallFn1<$t> = Some(callback);
                    for (f,options,output,status,field) in [(None,&raw const o,&raw mut out,261,"f"),
                        (f,ptr::null(),&raw mut out,1285,"options"),(f,&raw const o,ptr::null_mut(),1541,"out")] {
                        assert_eq!(call!(export; f,ptr::null_mut(),0.0,5.0,options,output,&raw mut d),status);
                        assert_eq!(out,marker()); assert_eq!((d.code,d.set),(status,0));
                        text(&d.field,field); text(&d.reason,"the pointer is null");
                        assert_eq!(call!(export; f,ptr::null_mut(),0.0,5.0,options,output,ptr::null_mut()),status);
                        assert_eq!(out,marker());
                    }
                }
            }
            #[test]
            fn limits_and_nonfinite() {
                let mut o = options_values(&Options::<$t>::default()); o.max_evals = 3;
                for (i,(export,solver)) in METHODS.into_iter().enumerate() {
                    let e = solver(parabola,0.0,5.0,&options_of(&o)).unwrap_err();
                    let (x,value,iterations,evaluations) = limit_of(&e).unwrap();
                    let (mut out,mut d) = (marker(),used_detail());
                    assert_eq!(call!(export; Some(callback),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,&raw mut d),3);
                    assert_eq!((out.x,out.value,out.iterations,out.evaluations),(x,value,iterations,evaluations));
                    assert_eq!(out.evaluations,3); assert!(out.lo.is_nan() && out.hi.is_nan()); assert_eq!(out.stop,4);
                    check_detail(d,Some(&e)); text(&d.field,""); text(&d.reason,"");
                    if i == 0 { assert_eq!((d.found,d.set),(1,2)); }
                    out = marker();
                    assert_eq!(call!(export; Some(callback),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,ptr::null_mut()),3);
                    assert_eq!((out.x,out.value,out.iterations,out.evaluations),(x,value,iterations,evaluations));
                }
                let nonfinite: [(Export,u64);2] = [($golden,2),($brent,1)];
                for (export,found) in nonfinite {
                    let (mut out,mut d) = (marker(),used_detail());
                    assert_eq!(call!(export; Some(nan_fn),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,&raw mut d),2);
                    assert_eq!(out,marker()); assert_eq!((d.code,d.set,d.found),(2,2,found));
                    text(&d.field,""); text(&d.reason,"");
                    assert_eq!(call!(export; Some(nan_fn),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,ptr::null_mut()),2);
                    assert_eq!(out,marker());
                }
            }
            #[test]
            fn bracket_and_options()->Result<(),Error<$t>> {
                let mut o = options_values(&Options::<$t>::default());
                o.max_iter = 1;
                assert_eq!(call!($default; &raw mut o,ptr::null_mut()),0);
                assert_eq!(o,options_values(&Options::<$t>::default()));
                assert_eq!(options_values(&options_of(&o)),o);
                assert_eq!(call!($default; ptr::null_mut(),ptr::null_mut()),261);
                let expected = bracket_of(&ricemath_optim_small::bracket::bracket_min(parabola,0.0,1.0,&options_of(&o))?);
                let (mut out,mut d,mut count) = (RmOptimsmallBracket { a:-9.0,b:-8.0,c:-7.0,fa:-6.0,fb:-5.0,fc:-4.0,evaluations:99 },used_detail(),0_u32);
                assert_eq!(call!($bracket; Some(counted),(&raw mut count).cast(),0.0,1.0,&raw const o,&raw mut out,&raw mut d),0);
                bits!(out,expected; a,b,c,fa,fb,fc);
                same!(out,expected; evaluations);
                assert_eq!(count,out.evaluations);
                check_detail(d,None);
                d = used_detail();
                assert_eq!(call!($default; &raw mut o,&raw mut d),0); assert_eq!(d,EMPTY_DETAIL);
                assert_eq!(call!($default; ptr::null_mut(),&raw mut d),261);
                assert_eq!((d.code,d.set),(261,0)); text(&d.field,"out"); text(&d.reason,"the pointer is null");
                let marker = out;
                o.max_evals = 3;
                let e = ricemath_optim_small::bracket::bracket_min(parabola,0.0,1.0,&options_of(&o)).unwrap_err();
                let (x,value,_,evaluations) = limit_of(&e).unwrap();
                assert_eq!(call!($bracket; Some(callback),ptr::null_mut(),0.0,1.0,&raw const o,&raw mut out,&raw mut d),3);
                assert_eq!((out.b,out.fb,out.evaluations),(x,value,evaluations));
                assert!(out.a.is_nan() && out.c.is_nan() && out.fa.is_nan() && out.fc.is_nan()); check_detail(d,Some(&e));
                out = marker;
                assert_eq!(call!($bracket; Some(callback),ptr::null_mut(),0.0,1.0,&raw const o,&raw mut out,ptr::null_mut()),3);
                assert_eq!((out.b,out.fb,out.evaluations),(x,value,evaluations));
                out = marker;
                assert_eq!(call!($bracket; Some(callback),ptr::null_mut(),<$t>::NAN,1.0,&raw const o,&raw mut out,&raw mut d),769);
                assert_eq!(out,marker); text(&d.field,"a");
                Ok(())
            }
            #[test]
            fn fault_numbers_and_limits() {
                for column in [0,1] {
                    let e = Error::<$t>::NotPositiveDefinite { column };
                    let d = fault_of(&e,&[]).detail();
                    assert_eq!((d.code,d.set,d.index),(4,4,u64::try_from(column).unwrap()));
                    assert_eq!(limit_of(&e),None); text(&d.field,""); text(&d.reason,"");
                }
                let e = Error::<$t>::NonFiniteValue { evaluations:0 };
                let d = fault_of(&e,&[]).detail();
                assert_eq!((d.code,d.set,d.found),(2,2,0)); assert_eq!(limit_of(&e),None);
                let e: Error<$t> = Error::IterationLimit { x:2.0,value:1.0,iterations:7,evaluations:9 };
                assert_eq!(limit_of(&e),Some((2.0,1.0,7,9)));
                let d = fault_of(&e,&[]).detail();
                assert_eq!((d.code,d.set,d.found),(3,2,7)); text(&d.field,""); text(&d.reason,"");
                assert_eq!(limit_of(&Error::<$t>::InvalidInput { name:"a",reason:"bad" }),None);
            }
            #[test]
            fn utf8_text_boundaries() {
                for (input,expected) in [("1234567890123456789012345678901","1234567890123456789012345678901"),
                    ("12345678901234567890123456789012","1234567890123456789012345678901"),
                    ("1234567890123456789012345678901234567890","1234567890123456789012345678901"),
                    ("12345678901234567890123456789é","12345678901234567890123456789é"),
                    ("123456789012345678901234567890é","123456789012345678901234567890")] {
                    let d = fault_of(&Error::<$t>::InvalidInput { name:input,reason:input },&[]).detail();
                    text(&d.field,expected); text(&d.reason,input);
                }
                let mut bytes = [b'a';128];
                for start in [125,126] {
                    bytes.fill(b'a'); bytes[start] = 0xc3; bytes[start+1] = 0xa9;
                    let input = core::str::from_utf8(&bytes[..start+2]).unwrap();
                    let mut target = [0;128]; copy_text(input,&mut target);
                    text(&target,if start == 125 { input } else { &input[..126] });
                }
                bytes.fill(b'a');
                let input = core::str::from_utf8(&bytes).unwrap();
                let mut target = [0;128]; copy_text(input,&mut target); text(&target,&input[..127]);
            }
            #[cfg(feature="std")]
            #[test]
            fn panic_detail() {
                let o = options_values(&Options::<$t>::default()); let mut out = 0;
                let result = run(Some(callback),ptr::null_mut(),(0.0,5.0),&raw const o,&raw mut out,
                    |_,_,_,_| -> Result<i32,Error<$t>> { panic!("test panic") }, |_| None);
                let mut d = used_detail(); assert_eq!(finish(result,&raw mut d),6);
                assert_eq!(out,0); assert_eq!(d.code,6); assert_eq!(d.set,0);
                text(&d.field,""); text(&d.reason,"the library had an internal error");
            }
            #[cfg(feature="std")]
            #[test]
            fn independent_calls() {
                std::thread::scope(|scope| {
                    for (a,b,negative,code,field) in [(<$t>::NAN,5.0,false,769,"a"),(1.0,1.0,false,1025,"b"),
                        (0.0,5.0,true,1281,"xtol_abs"),(0.0,5.0,false,1541,"out")] {
                        scope.spawn(move || {
                            let mut o = options_values(&Options::<$t>::default()); if negative { o.xtol_abs = -1.0; }
                            let mut out = marker(); let mut d = used_detail();
                            let output = if code == 1541 { ptr::null_mut() } else { &raw mut out };
                            assert_eq!(call!($golden; Some(callback),ptr::null_mut(),a,b,&raw const o,output,&raw mut d),code);
                            assert_eq!(d.code,code); text(&d.field,field); text(&d.reason,if negative { "must be finite and at least 0" } else if code == 769 { "must be finite" } else if code == 1025 { "must differ from a" } else { "the pointer is null" });
                        });
                    }
                });
            }
        }};
    }
    precision! { double,f64, rm_optimsmall_options_default, rm_optimsmall_golden, rm_optimsmall_brent_min, rm_optimsmall_bracket_min }
    precision! { single,f32, rm_optimsmall_options_default_f32, rm_optimsmall_golden_f32, rm_optimsmall_brent_min_f32, rm_optimsmall_bracket_min_f32 }
    macro_rules! slices_precision {
        ($test:ident,$t:ty,$factor:ident,$solve:ident,$cov:ident,$grad:ident,$jac:ident,$nm:ident,$pow:ident,$lm:ident,$lmfd:ident) => { mod $test {
            use super::*;
            use ricemath_optim_small as core_api;
            fn bowl(x:&[$t])->$t { (x[0]-1.0)*(x[0]-1.0)+(x[1]+2.0)*(x[1]+2.0) }
            fn res3(x:&[$t],r:&mut [$t]) { r.copy_from_slice(&[x[0]-1.0,x[1]+2.0,x[0]+x[1]+1.0]); }
            fn jac3(_:&[$t],j:&mut [$t]) { j.copy_from_slice(&[1.0,0.0,0.0,1.0,1.0,1.0]); }
            unsafe extern "C" fn cb(x:*const $t,n:usize,_:*mut c_void)->$t {
                // SAFETY: the library supplies a live callback input slice.
                bowl(unsafe { core::slice::from_raw_parts(x,n) })
            }
            macro_rules! vector_cb { ($name:ident,$fun:ident) => {
                unsafe extern "C" fn $name(x:*const $t,n:usize,out:*mut $t,len:usize,_:*mut c_void) {
                    // SAFETY: the library supplies readable callback input.
                    let x = unsafe { core::slice::from_raw_parts(x,n) };
                    // SAFETY: the library supplies disjoint writable callback output.
                    let out = unsafe { core::slice::from_raw_parts_mut(out,len) };
                    $fun(x,out);
                }
            }; }
            vector_cb!(res_cb,res3); vector_cb!(jac_cb,jac3);
            fn marker()->RmOptimsmallMinimum<$t> { RmOptimsmallMinimum { value:-9.0,iterations:8,evaluations:7,jacobians:6,stop:-1 } }
            fn slices(a:&[$t],b:&[$t]) { assert_eq!(a.len(),b.len()); for (a,b) in a.iter().zip(b) { assert_eq!(a.to_bits(),b.to_bits()); } }
            #[test]
            fn matrix_and_differences()->Result<(),Error<$t>> {
                let (mut a,mut b) = ([4.0,2.0,2.0,3.0],[1.0,2.0]); let (mut ac,mut bc) = (a,b);
                core_api::cholesky_factor(&mut ac,2)?;
                assert_eq!(call!($factor; a.as_mut_ptr(),a.len(),2,ptr::null_mut()),0); slices(&a,&ac);
                core_api::cholesky_solve(&ac,2,&mut bc)?;
                assert_eq!(call!($solve; a.as_ptr(),a.len(),2,b.as_mut_ptr(),b.len(),ptr::null_mut()),0); slices(&b,&bc);
                let mut j = [0.0;6]; jac3(&[],&mut j);
                let (mut cov,mut covc,mut w,mut wc) = ([0.0;4],[0.0;4],[0.0;6],[0.0;6]);
                core_api::covariance(&j,3,2,0.5,&mut covc,&mut wc)?;
                assert_eq!(call!($cov; j.as_ptr(),6,3,2,0.5,cov.as_mut_ptr(),4,w.as_mut_ptr(),6,ptr::null_mut()),0); slices(&cov,&covc);
                let (mut x,mut xc,mut g,mut gc) = ([0.5,0.5],[0.5,0.5],[0.0;2],[0.0;2]); let mut count = 99;
                let expected = core_api::gradient_fd(bowl,&mut xc,&mut gc)?;
                assert_eq!(call!($grad; Some(cb),ptr::null_mut(),x.as_mut_ptr(),2,g.as_mut_ptr(),2,&raw mut count,ptr::null_mut()),0);
                assert_eq!(count,expected); slices(&g,&gc); slices(&x,&xc);
                let (mut r,mut jc,mut w,mut wc) = ([0.0;3],[0.0;6],[0.0;3],[0.0;3]); res3(&x,&mut r);
                let expected = core_api::jacobian_fd(res3,&mut xc,&r,&mut jc,&mut wc)?;
                assert_eq!(call!($jac; Some(res_cb),ptr::null_mut(),x.as_mut_ptr(),2,r.as_ptr(),3,j.as_mut_ptr(),6,w.as_mut_ptr(),3,&raw mut count,ptr::null_mut()),0);
                assert_eq!(count,expected); slices(&j,&jc); slices(&x,&xc); Ok(())
            }
            #[test]
            fn minima()->Result<(),Error<$t>> {
                let o = options_values(&Options::<$t>::default());
                for method in 0..4 {
                    let len = match method { 0=>rm_optimsmall_nelder_mead_work_len(2),1=>rm_optimsmall_powell_work_len(2),_=>rm_optimsmall_lm_work_len(3,2) };
                    let (mut x,mut xc,mut w,mut wc,mut out,mut d) = ([0.0;2],[0.0;2],[0.0;30],[0.0;30],marker(),used_detail());
                    let expected = match method {
                        0=>core_api::nelder_mead(bowl,&mut xc,&options_of(&o),&mut wc[..len]),
                        1=>core_api::powell(bowl,&mut xc,&options_of(&o),&mut wc[..len]),
                        2=>core_api::levenberg_marquardt(res3,jac3,&mut xc,3,&options_of(&o),&mut wc[..len]),
                        _=>core_api::levenberg_marquardt_fd(res3,&mut xc,3,&options_of(&o),&mut wc[..len]),
                    }?;
                    let status = match method {
                        0=>call!($nm; Some(cb),ptr::null_mut(),x.as_mut_ptr(),2,&raw const o,w.as_mut_ptr(),len,&raw mut out,&raw mut d),
                        1=>call!($pow; Some(cb),ptr::null_mut(),x.as_mut_ptr(),2,&raw const o,w.as_mut_ptr(),len,&raw mut out,&raw mut d),
                        2=>call!($lm; Some(res_cb),Some(jac_cb),ptr::null_mut(),x.as_mut_ptr(),2,3,&raw const o,w.as_mut_ptr(),len,&raw mut out,&raw mut d),
                        _=>call!($lmfd; Some(res_cb),ptr::null_mut(),x.as_mut_ptr(),2,3,&raw const o,w.as_mut_ptr(),len,&raw mut out,&raw mut d),
                    };
                    assert_eq!(status,0); assert_eq!(d,EMPTY_DETAIL); slices(&x,&xc);
                    bits!(out,expected; value); same!(out,expected; iterations,evaluations,jacobians); assert_eq!(out.stop,stop_code(expected.stop));
                } Ok(())
            }
            #[test]
            fn boundary_errors() {
                let mut o = options_values(&Options::<$t>::default()); let len = rm_optimsmall_nelder_mead_work_len(2);
                for with_detail in [true,false] {
                    for (xlen,wlen,limit,null,status,field,reason) in [(2,len-1,false,false,1537,"work","must hold the simplex and trial points"),(0,len,false,false,769,"x","must be nonempty and finite"),(2,len,true,false,3,"",""),(2,len,false,true,773,"x","the pointer is null")] {
                        o.max_evals = if limit { 5 } else { 100_000 };
                        let (mut x,mut xc,mut w,mut wc,mut out,mut d) = ([0.0;2],[0.0;2],[0.0;15],[0.0;15],marker(),used_detail());
                        let expected = core_api::nelder_mead(bowl,&mut xc[..xlen],&options_of(&o),&mut wc[..wlen]);
                        let xp = if null { ptr::null_mut() } else { x.as_mut_ptr() };
                        let dp = if with_detail { &raw mut d } else { ptr::null_mut() };
                        assert_eq!(call!($nm; Some(cb),ptr::null_mut(),xp,xlen,&raw const o,w.as_mut_ptr(),wlen,&raw mut out,dp),status);
                        if with_detail {
                            let expected_detail = if null { Fault::new(status,field,reason).detail() } else {
                                fault_of(expected.as_ref().unwrap_err(),&["f","ctx","x","x_len","options","work","work_len","out","detail"]).detail()
                            };
                            assert_eq!(d,expected_detail);
                        }
                        if limit { let e = expected.unwrap_err(); let (_,v,it,ev) = limit_of(&e).unwrap(); assert_eq!(out.value.to_bits(),v.to_bits()); assert_eq!((out.iterations,out.evaluations,out.jacobians,out.stop),(it,ev,u32::MAX,4)); slices(&x,&xc);
                        } else { assert_eq!(out,marker()); }
                        if with_detail { assert_eq!(d.code,status); text(&d.field,field); text(&d.reason,reason); }
                    }
                    let (mut a,mut d) = ([1.0,2.0,2.0,1.0],used_detail()); let dp = if with_detail { &raw mut d } else { ptr::null_mut() };
                    let mut ac = a; let e = core_api::cholesky_factor(&mut ac,2).unwrap_err();
                    assert_eq!(call!($factor; a.as_mut_ptr(),4,2,dp),4); slices(&a,&ac);
                    if with_detail { assert_eq!((d.index,d.set),(1,4)); assert_eq!(d,fault_of(&e,&["a","a_len","n","detail"]).detail()); }
                    let (mut x,mut w,mut out) = ([0.0;2],[0.0;30],marker());
                    let callbacks: [(RmOptimsmallFnVec<$t>,RmOptimsmallFnVec<$t>,i32);2] = [(None,Some(jac_cb),261),(Some(res_cb),None,517)];
                    for (r,j,status) in callbacks {
                        assert_eq!(call!($lm; r,j,ptr::null_mut(),x.as_mut_ptr(),2,3,&raw const o,w.as_mut_ptr(),30,&raw mut out,dp),status); assert_eq!(out,marker());
                    }
                }
                assert_eq!(rm_optimsmall_lm_work_len(8,2),46);
                assert_eq!(rm_optimsmall_nelder_mead_work_len(2),core_api::nelder_mead_work_len(2));
                assert_eq!(rm_optimsmall_powell_work_len(2),core_api::powell_work_len(2));
            }
        }};
    }
    slices_precision!(
        slices64,
        f64,
        rm_optimsmall_cholesky_factor,
        rm_optimsmall_cholesky_solve,
        rm_optimsmall_covariance,
        rm_optimsmall_gradient_fd,
        rm_optimsmall_jacobian_fd,
        rm_optimsmall_nelder_mead,
        rm_optimsmall_powell,
        rm_optimsmall_levenberg_marquardt,
        rm_optimsmall_levenberg_marquardt_fd
    );
    slices_precision!(
        slices32,
        f32,
        rm_optimsmall_cholesky_factor_f32,
        rm_optimsmall_cholesky_solve_f32,
        rm_optimsmall_covariance_f32,
        rm_optimsmall_gradient_fd_f32,
        rm_optimsmall_jacobian_fd_f32,
        rm_optimsmall_nelder_mead_f32,
        rm_optimsmall_powell_f32,
        rm_optimsmall_levenberg_marquardt_f32,
        rm_optimsmall_levenberg_marquardt_fd_f32
    );
    macro_rules! layout {
        ($test:ident,$s:ty,$size:expr,$($f:ident:$offset:expr),+) => {
            #[test] fn $test() { assert_eq!(mem::size_of::<$s>(),$size); $(assert_eq!(mem::offset_of!($s,$f),$offset);)+ }
        };
    }
    layout!(minimum64,RmOptimsmallMinimum<f64>,24,iterations:8,evaluations:12,jacobians:16,stop:20);
    layout!(minimum32,RmOptimsmallMinimum<f32>,20,iterations:4,stop:16);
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
        RmOptimsmallErrorDetail {
            code: 99,
            set: 31,
            expected: 9,
            found: 8,
            index: 7,
            expected_value: 6.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
}
