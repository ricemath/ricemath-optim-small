//! Numbered calls over the core API; see docs/wasm.md for the memory protocol.
use core::cell::RefCell;
use core::ffi::CStr;
use core_api::calibration as cal;
use ricemath_optim_small::{self as core_api, Float, Options};
use ricemath_optim_small_capi as c;
const MAX: usize = 16_777_216;
/// Malformed wire call status.
pub const RM_OPTIMSMALL_WASM_BAD_CALL: i32 = 100;
/// A malformed list or the unchanged C description of a core error.
#[derive(Debug)]
pub enum Fault {
    /// The wire list does not match the function schema.
    BadCall(&'static str),
    /// The core rejected an input or reached a limit.
    Core(c::Fault),
    /// A batch call failed at a row (`None`: a length error before any row).
    Batch(c::Fault, Option<usize>),
}
macro_rules! helpers { ($($name:ident [$($generic:tt)*] ($($args:tt)*) -> $ret:ty $body:block)*) => { $(fn $name<$($generic)*>($($args)*) -> $ret $body)* }; }
helpers! { exact [] (found: usize, expected: usize) -> Result<(), Fault> { if found == expected { Ok(()) } else { Err(bad()) } } }
helpers! { bad [] () -> Fault { Fault::BadCall("invalid argument list") } }

struct Reader<'a>(&'a [f64]);
impl Reader<'_> {
    helpers! {
    value [T: Float] (&mut self) -> Result<T, Fault> { Ok(T::from_f64(self.raw()?)) }
    raw [] (&mut self) -> Result<f64, Fault> { let (v, rest) = self.0.split_first().ok_or_else(bad)?; self.0 = rest; Ok(*v) }
    uint [] (&mut self) -> Result<u32, Fault> { self.raw()?.to_string().parse().map_err(|_| bad()) }
    len [] (&mut self) -> Result<usize, Fault> { usize::try_from(self.uint()?).map_err(|_| bad()) }
    rest [T: Float] (&mut self) -> Vec<T> { let values = self.0.iter().copied().map(T::from_f64).collect(); self.0 = &[]; values }
    slice [T: Float] (&mut self) -> Result<Vec<T>, Fault> { let n = self.len()?; let (v, rest) = self.0.split_at_checked(n).ok_or_else(bad)?; self.0 = rest; Ok(v.iter().copied().map(T::from_f64).collect()) }
    end [] (&self) -> Result<(), Fault> { if self.0.is_empty() { Ok(()) } else { Err(bad()) } }
    options [T: Float] (&mut self) -> Result<Options<T>, Fault> { let mut o = Options::default(); o.xtol_abs = self.value()?; o.xtol_rel = self.value()?; o.ftol_abs = self.value()?; o.ftol_rel = self.value()?; o.gtol = self.value()?; o.max_iter = self.uint()?; o.max_evals = self.uint()?; Ok(o) }
    }
}

helpers! { zeros [T: Float] (n: usize) -> Result<Vec<T>, Fault> { if n > MAX { Err(bad()) } else { Ok(vec![T::ZERO; n]) } } }
helpers! { square [] (n: usize) -> Result<usize, Fault> { n.checked_mul(n).filter(|&v| v <= MAX).ok_or_else(bad) } }
helpers! { append [T: Float] (out: &mut Vec<f64>, values: &[T]) -> () { out.extend(values.iter().map(|v| v.to_f64())); } }
/// The host callback: the module imports it from `env` on wasm32. A native build has no import, so the
/// caller registers the function once with `set_native_host`.
#[cfg(target_arch = "wasm32")]
mod import {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        fn rm_optimsmall_host_call(slot: u32, x: f64) -> f64;
    }
    pub(super) fn host(slot: u32, x: f64) -> f64 {
        // SAFETY: the host must return synchronously without throwing or retaining memory.
        unsafe { rm_optimsmall_host_call(slot, x) }
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod import {
    /// Signature of the host callback.
    pub type HostFn = extern "C" fn(u32, f64) -> f64;
    static HOST: std::sync::OnceLock<HostFn> = std::sync::OnceLock::new();
    /// Register the host callback of a native build (the first call wins).
    pub fn set_native_host(f: HostFn) {
        let _ = HOST.set(f);
    }
    pub(super) fn host(slot: u32, x: f64) -> f64 {
        HOST.get().map_or(f64::NAN, |f| f(slot, x))
    }
}
use import::host;
#[cfg(not(target_arch = "wasm32"))]
pub use import::{HostFn, set_native_host};

fn vector<T: Float>(slot: u32, x: &[T], y: &mut [T]) -> T {
    let mut frame = vec![
        f64::from(u32::try_from(x.len()).unwrap_or(0)),
        f64::from(u32::try_from(y.len()).unwrap_or(0)),
    ];
    append(&mut frame, x);
    frame.resize(2 + x.len() + y.len(), 0.0);
    let result = host(
        slot,
        f64::from_bits(u64::try_from(frame.as_mut_ptr() as usize).unwrap_or(0)),
    );
    for (to, from) in y.iter_mut().zip(frame.iter().skip(2 + x.len())) {
        *to = T::from_f64(*from);
    }
    T::from_f64(result)
}
macro_rules! floats { ($out:expr; $($v:expr),* $(,)?) => {{ $out.extend([$($v.to_f64()),*]); }}; }
macro_rules! counts { ($out:expr; $($v:expr),* $(,)?) => {{ $out.extend([$(f64::from($v)),*]); }}; }
macro_rules! pack {
    (scalar,$r:expr,$out:expr) => {{ let r = $r; floats!($out; r.x,r.value,r.bracket.0,r.bracket.1); counts!($out; r.iterations,r.evaluations,c::stop_code(r.stop)); }};
    (bracket,$r:expr,$out:expr) => {{ let r = $r; floats!($out; r.a,r.b,r.c,r.fa,r.fb,r.fc); counts!($out; r.evaluations); }};
    (minimum,$r:expr,$out:expr) => {{ let r = $r; floats!($out; r.value); counts!($out; r.iterations,r.evaluations,r.jacobians,c::stop_code(r.stop)); }};
    (value,$r:expr,$out:expr) => { floats!($out; $r) };
    (count,$r:expr,$out:expr) => { counts!($out; $r) };
    (pair,$r:expr,$out:expr) => {{ let (v,n) = $r; floats!($out; v); counts!($out; n); }};
    (pairf,$r:expr,$out:expr) => {{ let (v,s) = $r; floats!($out; v,s); }};
    (outcome,$r:expr,$out:expr) => {{ let r = $r; floats!($out; r.residual_norm); counts!($out; r.iterations, u32::try_from(r.free_count).unwrap_or(0)); }};
    (unit,$r:expr,$out:expr) => { $r };
}
macro_rules! limit {
    (scalar,$e:expr,$out:expr) => { if let Some((x,v,it,ev))=c::limit_of($e) { floats!($out; x,v,T::NAN,T::NAN); counts!($out; it,ev,4); } };
    (bracket,$e:expr,$out:expr) => { if let Some((x,v,_,ev))=c::limit_of($e) { floats!($out; T::NAN,x,T::NAN,T::NAN,v,T::NAN); counts!($out; ev); } };
    ($kind:ident,$e:expr,$out:expr) => {};
}
macro_rules! invoke {
    ($kind:ident,$result:expr,$inputs:expr,$out:expr) => {{
        match $result {
            Ok(r) => pack!($kind, r, $out),
            Err(e) => {
                limit!($kind, &e, $out);
                return Err(Fault::Core(c::fault_of(&e, $inputs)));
            }
        }
    }};
}
macro_rules! rows {
    ($p:ident,$out:ident,$inputs:ident; $($id:literal $name:literal [$($input:literal),*] $body:block $sample:expr => $direct:block;)*) => {
        /// Function numbers, preserving the existing C export order before the appended functions.
        pub const FUNCTION_NAMES: [&CStr; 60] = [$($name),*];
        fn dispatch<T: Float>(function: u32, args: &[f64], $out: &mut Vec<f64>) -> Result<(), Fault> {
            let mut $p = Reader(args); match function { $($id => { let $inputs: &[&str] = &[$($input),*]; let _ = $inputs; $body },)* _ => return Err(bad()) } Ok(())
        }
        #[cfg(test)]
        fn direct_cases<T: Float>() -> Result<(), Fault> {
            $(let direct = || -> Result<Vec<f64>, core_api::Error<T>> { $direct }; let expected = direct().map_err(|e| Fault::Core(c::fault_of(&e,&[])))?;
            tests::check::<T>($id, &$sample, &expected)?;)* Ok(())
        }
    };
}
rows! { p,out,inputs;
0 c"golden" ["f","ctx","a","b","options","out","detail"] { let slot=p.uint()?; let a=p.value()?; let b=p.value()?; let o=p.options()?; p.end()?; invoke!(scalar,core_api::golden(|x:T| T::from_f64(host(slot,x.to_f64())),a,b,&o),inputs,out); } [0.0,-1.0,2.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut v=Vec::new(); pack!(scalar,core_api::golden(|x:T| x*x,T::from_f64(-1.0),T::TWO,&o)?,v); Ok(v) };
1 c"brent_min" ["f","ctx","a","b","options","out","detail"] { let slot=p.uint()?; let a=p.value()?; let b=p.value()?; let o=p.options()?; p.end()?; invoke!(scalar,core_api::brent_min(|x:T| T::from_f64(host(slot,x.to_f64())),a,b,&o),inputs,out); } [0.0,-1.0,2.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut v=Vec::new(); pack!(scalar,core_api::brent_min(|x:T| x*x,T::from_f64(-1.0),T::TWO,&o)?,v); Ok(v) };
2 c"bracket_min" ["f","ctx","a","b","options","out","detail"] { let slot=p.uint()?; let a=p.value()?; let b=p.value()?; let o=p.options()?; p.end()?; invoke!(bracket,core_api::bracket_min(|x:T| T::from_f64(host(slot,x.to_f64())),a,b,&o),inputs,out); } [0.0,-1.0,2.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut v=Vec::new(); pack!(bracket,core_api::bracket_min(|x:T| x*x,T::from_f64(-1.0),T::TWO,&o)?,v); Ok(v) };
3 c"cholesky_factor" ["a","a_len","n"] { let n=p.len()?; let mut a=p.rest::<T>(); exact(a.len(),square(n)?)?; invoke!(unit,core_api::cholesky_factor(&mut a,n),inputs,out); append(out,&a); } [1.0,4.0] => { let mut a=[T::from_f64(4.0)]; core_api::cholesky_factor(&mut a,1)?; Ok(a.iter().map(|v| v.to_f64()).collect()) };
4 c"cholesky_solve" ["l","l_len","n","b","b_len"] { let n=p.len()?; let l=p.slice::<T>()?; let mut b=p.rest::<T>(); exact(l.len(),square(n)?)?; exact(b.len(),n)?; invoke!(unit,core_api::cholesky_solve(&l,n,&mut b),inputs,out); append(out,&b); } [1.0,1.0,2.0,4.0] => { let mut b=[T::from_f64(4.0)]; core_api::cholesky_solve(&[T::TWO],1,&mut b)?; Ok(b.iter().map(|v| v.to_f64()).collect()) };
5 c"covariance" ["jac","jac_len","m","n","cost","cov","cov_len","work","work_len"] { let m=p.len()?; let n=p.len()?; let cost=p.value()?; let jac=p.rest::<T>(); exact(jac.len(),m.checked_mul(n).ok_or_else(bad)?)?; let s=square(n)?; let mut cov=zeros(s)?; let mut work=zeros(s+n)?; invoke!(unit,core_api::covariance(&jac,m,n,cost,&mut cov,&mut work),inputs,out); append(out,&cov); } [2.0,1.0,1.0,1.0,2.0] => { let mut v=[T::ZERO]; core_api::covariance(&[T::ONE,T::TWO],2,1,T::ONE,&mut v,&mut [T::ZERO;2])?; Ok(v.iter().map(|v| v.to_f64()).collect()) };
6 c"gradient_fd" ["f","ctx","x","x_len","g","g_len","out_evaluations"] { let slot=p.uint()?; let mut x=p.rest::<T>(); let mut g=zeros(x.len())?; invoke!(count,core_api::diff::gradient_fd(|x:&[T]| vector(slot,x,&mut []),&mut x,&mut g),inputs,out); append(out,&g); } [1.0,1.0] => { let mut g=[T::ZERO]; let n=core_api::diff::gradient_fd(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut [T::ONE],&mut g)?; let mut v=vec![f64::from(n)]; append(&mut v,&g); Ok(v) };
7 c"jacobian_fd" ["f","ctx","x","x_len","r0","r0_len","jac","jac_len","work","work_len"] { let slot=p.uint()?; let mut x=p.slice::<T>()?; let r=p.rest::<T>(); let mut j=zeros(x.len().checked_mul(r.len()).ok_or_else(bad)?)?; let mut w=zeros(r.len())?; invoke!(count,core_api::jacobian_fd(|x,y| { vector(slot,x,y); },&mut x,&r,&mut j,&mut w),inputs,out); append(out,&j); } [2.0,1.0,1.0,1.0] => { let mut j=[T::ZERO]; let n=core_api::jacobian_fd(|x,y| { for (a,b) in y.iter_mut().zip(x) { *a = *b; } },&mut [T::ONE],&[T::ONE],&mut j,&mut [T::ZERO])?; let mut v=vec![f64::from(n)]; append(&mut v,&j); Ok(v) };
8 c"nelder_mead" ["f","ctx","x","x_len","options","work","work_len","out"] { let slot=p.uint()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::nelder_mead_work_len(x.len()))?; minimum(core_api::nelder_mead(|x:&[T]| vector(slot,x,&mut []),&mut x,&o,&mut w),&x,inputs,out)?; } [1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::nelder_mead_work_len(x.len())]; let r=core_api::nelder_mead(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut x,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
9 c"powell" ["f","ctx","x","x_len","options","work","work_len","out"] { let slot=p.uint()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::powell_work_len(x.len()))?; minimum(core_api::powell(|x:&[T]| vector(slot,x,&mut []),&mut x,&o,&mut w),&x,inputs,out)?; } [1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::powell_work_len(x.len())]; let r=core_api::powell(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut x,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
10 c"levenberg_marquardt" ["residual","jacobian","ctx","x","x_len","m","options","work","work_len","out"] { let slot=p.uint()?; let js=p.uint()?; let m=p.len()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::lm_work_len(m,x.len()))?; minimum(core_api::levenberg_marquardt(|x,y| { vector(slot,x,y); },|x,y| { vector(js,x,y); },&mut x,m,&o,&mut w),&x,inputs,out)?; } [2.0,3.0,1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::lm_work_len(1,x.len())]; let r=core_api::levenberg_marquardt(|x:&[T],y:&mut [T]| { for (a,b) in y.iter_mut().zip(x) { *a = *b; } },|_:&[T],y:&mut [T]| y.fill(T::ONE),&mut x,1,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
11 c"levenberg_marquardt_fd" ["residual","ctx","x","x_len","m","options","work","work_len","out"] { let slot=p.uint()?; let m=p.len()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::lm_work_len(m,x.len()))?; minimum(core_api::levenberg_marquardt_fd(|x,y| { vector(slot,x,y); },&mut x,m,&o,&mut w),&x,inputs,out)?; } [2.0,1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::lm_work_len(1,x.len())]; let r=core_api::levenberg_marquardt_fd(|x:&[T],y:&mut [T]| { for (a,b) in y.iter_mut().zip(x) { *a = *b; } },&mut x,1,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
12 c"nelder_mead_work_len" [] { let n=p.len()?; p.end()?; let v=core_api::nelder_mead_work_len(n); out.push(integer(v)); } [1.0] => { Ok(vec![integer(core_api::nelder_mead_work_len(1))]) };
13 c"powell_work_len" [] { let n=p.len()?; p.end()?; let v=core_api::powell_work_len(n); out.push(integer(v)); } [1.0] => { Ok(vec![integer(core_api::powell_work_len(1))]) };
14 c"lm_work_len" [] { let m=p.len()?; let n=p.len()?; p.end()?; let v=core_api::lm_work_len(m,n); out.push(integer(v)); } [2.0,1.0] => { Ok(vec![integer(core_api::lm_work_len(2,1))]) };
15 c"gradient_richardson" ["f","ctx","x","x_len","g","g_len","out_evaluations"] { let slot=p.uint()?; let mut x=p.rest::<T>(); let mut g=zeros(x.len())?; invoke!(count,core_api::diff::gradient_richardson(|x:&[T]| vector(slot,x,&mut []),&mut x,&mut g),inputs,out); append(out,&g); } [1.0,1.0] => { let mut g=[T::ZERO]; let n=core_api::diff::gradient_richardson(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut [T::ONE],&mut g)?; let mut v=vec![f64::from(n)]; append(&mut v,&g); Ok(v) };
16 c"derivative_richardson" ["f","ctx","x","out","out_evaluations"] { let slot=p.uint()?; let x=p.value()?; p.end()?; invoke!(pair,core_api::diff::derivative_richardson(|x:T| T::from_f64(host(slot,x.to_f64())),x),inputs,out); } [0.0,1.0] => { let mut v=Vec::new(); pack!(pair,core_api::diff::derivative_richardson(|x:T| x*x,T::ONE)?,v); Ok(v) };
17 c"hessian_fd" ["f","ctx","x","x_len","hess","hess_len","out_evaluations"] { let slot=p.uint()?; let mut x=p.rest::<T>(); let mut g=zeros(square(x.len())?)?; invoke!(count,core_api::diff::hessian_fd(|x:&[T]| vector(slot,x,&mut []),&mut x,&mut g),inputs,out); append(out,&g); } [1.0,1.0] => { let mut g=[T::ZERO]; let n=core_api::diff::hessian_fd(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut [T::ONE],&mut g)?; let mut v=vec![f64::from(n)]; append(&mut v,&g); Ok(v) };
18 c"cholesky_logdet" ["l","l_len","n"] { let n=p.len()?; let l=p.rest::<T>(); exact(l.len(),square(n)?)?; invoke!(value,core_api::linalg::cholesky_logdet(&l,n),inputs,out); } [1.0,2.0] => { Ok(vec![core_api::linalg::cholesky_logdet(&[T::TWO],1)?.to_f64()]) };
19 c"cholesky_inverse" ["l","l_len","n","out","out_len"] { let n=p.len()?; let l=p.rest::<T>(); exact(l.len(),square(n)?)?; let mut v=zeros(square(n)?)?; invoke!(unit,core_api::linalg::cholesky_inverse(&l,n,&mut v),inputs,out); append(out,&v); } [1.0,2.0] => { let mut v=[T::ZERO]; core_api::linalg::cholesky_inverse(&[T::TWO],1,&mut v)?; Ok(v.iter().map(|v| v.to_f64()).collect()) };
20 c"cholesky_rank1_update" ["l","l_len","n","v","v_len"] { let n=p.len()?; let mut l=p.slice::<T>()?; let mut v=p.rest::<T>(); exact(l.len(),square(n)?)?; exact(v.len(),n)?; invoke!(unit,core_api::linalg::cholesky_rank1_update(&mut l,n,&mut v),inputs,out); append(out,&l); append(out,&v); } [1.0,1.0,2.0,1.0] => { let mut l=[T::TWO]; let mut v=[T::ONE]; core_api::linalg::cholesky_rank1_update(&mut l,1,&mut v)?; let mut out=Vec::new(); append(&mut out,&l); append(&mut out,&v); Ok(out) };
21 c"covariance_unscaled" ["jac","jac_len","m","n","cov","cov_len","work","work_len"] { let m=p.len()?; let n=p.len()?; let jac=p.rest::<T>(); exact(jac.len(),m.checked_mul(n).ok_or_else(bad)?)?; let s=square(n)?; let mut cov=zeros(s)?; let mut work=zeros(s+n)?; invoke!(unit,core_api::covariance::covariance_unscaled(&jac,m,n,&mut cov,&mut work),inputs,out); append(out,&cov); } [2.0,1.0,1.0,2.0] => { let mut v=[T::ZERO]; core_api::covariance::covariance_unscaled(&[T::ONE,T::TWO],2,1,&mut v,&mut [T::ZERO;2])?; Ok(v.iter().map(|v| v.to_f64()).collect()) };
22 c"standard_errors" ["cov","cov_len","n","se","se_len"] { let n=p.len()?; let cov=p.rest::<T>(); exact(cov.len(),square(n)?)?; let mut v=zeros(n)?; invoke!(unit,core_api::covariance::standard_errors(&cov,n,&mut v),inputs,out); append(out,&v); } [1.0,4.0] => { let mut v=[T::ZERO]; core_api::covariance::standard_errors(&[T::from_f64(4.0)],1,&mut v)?; Ok(v.iter().map(|v| v.to_f64()).collect()) };
23 c"correlation" ["cov","cov_len","n","corr","corr_len"] { let n=p.len()?; let cov=p.rest::<T>(); exact(cov.len(),square(n)?)?; let mut v=zeros(square(n)?)?; invoke!(unit,core_api::covariance::correlation(&cov,n,&mut v),inputs,out); append(out,&v); } [1.0,4.0] => { let mut v=[T::ZERO]; core_api::covariance::correlation(&[T::from_f64(4.0)],1,&mut v)?; Ok(v.iter().map(|v| v.to_f64()).collect()) };
24 c"levenberg_marquardt_weighted" ["residual","jacobian","ctx","weights","weights_len","x","x_len","m","options","work","work_len","out"] { let slot=p.uint()?; let js=p.uint()?; let m=p.len()?; let weights=p.slice::<T>()?; exact(weights.len(),m)?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::lm_work_len(m,x.len()))?; minimum(core_api::lm::levenberg_marquardt_weighted(|x,y| { vector(slot,x,y); },|x,y| { vector(js,x,y); },&weights,&mut x,m,&o,&mut w),&x,inputs,out)?; } [2.0,3.0,1.0,1.0,1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::lm_work_len(1,x.len())]; let r=core_api::lm::levenberg_marquardt_weighted(|x:&[T],y:&mut [T]| { for (a,b) in y.iter_mut().zip(x) { *a = *b; } },|_:&[T],y:&mut [T]| y.fill(T::ONE),&[T::ONE],&mut x,1,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
25 c"lm_robust_work_len" [] { let m=p.len()?; let n=p.len()?; p.end()?; let v=core_api::lm::lm_robust_work_len(m,n); out.push(integer(v)); } [2.0,1.0] => { Ok(vec![integer(core_api::lm::lm_robust_work_len(2,1))]) };
26 c"levenberg_marquardt_robust" ["residual","jacobian","ctx","loss","f_scale","x","x_len","m","options","work","work_len","out"] { let slot=p.uint()?; let js=p.uint()?; let m=p.len()?; let loss=match p.uint()? { 0=>core_api::lm::Loss::Linear,1=>core_api::lm::Loss::SoftL1,2=>core_api::lm::Loss::Huber,3=>core_api::lm::Loss::Cauchy,4=>core_api::lm::Loss::Arctan,_=>return Err(bad()) }; let scale=p.value()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::lm::lm_robust_work_len(m,x.len()))?; minimum(core_api::lm::levenberg_marquardt_robust(|x,y| { vector(slot,x,y); },|x,y| { vector(js,x,y); },loss,scale,&mut x,m,&o,&mut w),&x,inputs,out)?; } [2.0,3.0,1.0,1.0,1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::lm::lm_robust_work_len(1,x.len())]; let r=core_api::lm::levenberg_marquardt_robust(|x:&[T],y:&mut [T]| { for (a,b) in y.iter_mut().zip(x) { *a = *b; } },|_:&[T],y:&mut [T]| y.fill(T::ONE),core_api::lm::Loss::SoftL1,T::ONE,&mut x,1,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
27 c"nelder_mead_bounded" ["f","ctx","x","x_len","lower","lower_len","upper","upper_len","options","work","work_len","out"] { let slot=p.uint()?; let o=p.options()?; let mut x=p.slice::<T>()?; let lower=p.slice::<T>()?; let upper=p.rest::<T>(); exact(lower.len(),x.len())?; exact(upper.len(),x.len())?; let mut w=zeros(core_api::nelder_mead_work_len(x.len()))?; minimum(core_api::nelder_mead::nelder_mead_bounded(|x:&[T]| vector(slot,x,&mut []),&mut x,&lower,&upper,&o,&mut w),&x,inputs,out)?; } [1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0,1.0,1.0,-2.0,2.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::nelder_mead_work_len(x.len())]; let r=core_api::nelder_mead::nelder_mead_bounded(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut x,&[T::from_f64(-2.0)],&[T::TWO],&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
28 c"powell_bounded" ["f","ctx","x","x_len","lower","lower_len","upper","upper_len","options","work","work_len","out"] { let slot=p.uint()?; let o=p.options()?; let mut x=p.slice::<T>()?; let lower=p.slice::<T>()?; let upper=p.rest::<T>(); exact(lower.len(),x.len())?; exact(upper.len(),x.len())?; let mut w=zeros(core_api::powell_work_len(x.len()))?; minimum(core_api::powell::powell_bounded(|x:&[T]| vector(slot,x,&mut []),&mut x,&lower,&upper,&o,&mut w),&x,inputs,out)?; } [1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0,1.0,1.0,-2.0,2.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::powell_work_len(x.len())]; let r=core_api::powell::powell_bounded(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut x,&[T::from_f64(-2.0)],&[T::TWO],&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
29 c"curve_value" ["curve","p","p_len","x"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let x=p.value()?; p.end()?; invoke!(value,cal::curve_value(c,&q,x),inputs,out); } [0.0,4.0,0.1,1.3,0.7,4.0,2.5] => { Ok(vec![cal::curve_value(cal::Curve::Logistic4,&[0.1,1.3,0.7,4.0].map(T::from_f64),T::from_f64(2.5))?.to_f64()]) };
30 c"curve_gradient" ["curve","p","p_len","x"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let x=p.value()?; p.end()?; let mut g=zeros(c.param_count())?; invoke!(value,cal::curve_gradient(c,&q,x,&mut g),inputs,out); append(out,&g); } [0.0,4.0,0.1,1.3,0.7,4.0,2.5] => { let mut g=[T::ZERO;4]; let v=cal::curve_gradient(cal::Curve::Logistic4,&[0.1,1.3,0.7,4.0].map(T::from_f64),T::from_f64(2.5),&mut g)?; let mut o=vec![v.to_f64()]; o.extend(g.iter().map(|v| v.to_f64())); Ok(o) };
31 c"curve_start" ["curve","x","x_len","y","p"] { let c=curve(p.uint()?)?; let x=p.slice::<T>()?; let y=p.rest::<T>(); let mut q=zeros(c.param_count())?; invoke!(unit,cal::curve_start(c,&x,&y,&mut q),inputs,out); append(out,&q); } [0.0,4.0,0.1,1.0,10.0,100.0,0.2,0.6,2.5,3.9] => { let mut q=[T::ZERO;4]; cal::curve_start(cal::Curve::Logistic4,&[0.1,1.0,10.0,100.0].map(T::from_f64),&[0.2,0.6,2.5,3.9].map(T::from_f64),&mut q)?; Ok(q.iter().map(|v| v.to_f64()).collect()) };
32 c"curve_work_len" ["curve","m"] { let c=curve(p.uint()?)?; let m=p.len()?; p.end()?; out.push(integer(cal::curve_work_len(c,m))); } [0.0,8.0] => { Ok(vec![integer(cal::curve_work_len(cal::Curve::Logistic4,8))]) };
33 c"curve_fit" ["curve","x","x_len","y","y_len","weights","weights_len","options","p"] { let c=curve(p.uint()?)?; let x=p.slice::<T>()?; let y=p.slice::<T>()?; let w=p.slice::<T>()?; let o=p.options()?; let mut q=p.rest::<T>(); let mut work=zeros(cal::curve_work_len(c,x.len()))?; minimum(cal::curve_fit(c,&x,&y,&w,&mut q,&o,&mut work),&q,inputs,out)?; } [2.0,4.0,1.0,2.0,4.0,8.0,4.0,0.9,1.5,2.1,2.5,4.0,1.0,1.0,1.0,1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,3.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut q=[3.0,1.0].map(T::from_f64); let mut w=vec![T::ZERO;cal::curve_work_len(cal::Curve::MichaelisMenten,4)]; let r=cal::curve_fit(cal::Curve::MichaelisMenten,&[1.0,2.0,4.0,8.0].map(T::from_f64),&[0.9,1.5,2.1,2.5].map(T::from_f64),&[T::ONE;4],&mut q,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&q); Ok(v) };
34 c"curve_covariance" ["curve","x","x_len","weights","weights_len","cost","p"] { let c=curve(p.uint()?)?; let x=p.slice::<T>()?; let w=p.slice::<T>()?; let cost=p.value()?; let q=p.rest::<T>(); let mut cov=zeros(square(c.param_count())?)?; let mut work=zeros(cal::curve_work_len(c,x.len()))?; invoke!(unit,cal::curve_covariance(c,&x,&w,&q,cost,&mut cov,&mut work),inputs,out); append(out,&cov); } [2.0,4.0,1.0,2.0,4.0,8.0,4.0,1.0,1.0,1.0,1.0,0.01,3.2,1.0] => { let mut cov=[T::ZERO;4]; let mut w=vec![T::ZERO;cal::curve_work_len(cal::Curve::MichaelisMenten,4)]; cal::curve_covariance(cal::Curve::MichaelisMenten,&[1.0,2.0,4.0,8.0].map(T::from_f64),&[T::ONE;4],&[3.2,1.0].map(T::from_f64),T::from_f64(0.01),&mut cov,&mut w)?; Ok(cov.iter().map(|v| v.to_f64()).collect()) };
35 c"curve_value_u" ["curve","p","p_len","cov","cov_len","x"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let cov=p.slice::<T>()?; let x=p.value()?; p.end()?; invoke!(pairf,cal::curve_value_u(c,&q,&cov,x),inputs,out); } [0.0,4.0,0.1,1.3,0.7,4.0,16.0,0.01,0.0,0.0,0.0,0.0,0.01,0.0,0.0,0.0,0.0,0.01,0.0,0.0,0.0,0.0,0.01,2.5] => { let (v,s)=cal::curve_value_u(cal::Curve::Logistic4,&[0.1,1.3,0.7,4.0].map(T::from_f64),&DIAG.map(T::from_f64),T::from_f64(2.5))?; Ok(vec![v.to_f64(),s.to_f64()]) };
36 c"curve_inverse" ["curve","p","p_len","y"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let y=p.value()?; p.end()?; invoke!(value,cal::curve_inverse(c,&q,y),inputs,out); } [0.0,4.0,0.1,1.3,0.7,4.0,2.0] => { Ok(vec![cal::curve_inverse(cal::Curve::Logistic4,&[0.1,1.3,0.7,4.0].map(T::from_f64),T::from_f64(2.0))?.to_f64()]) };
37 c"curve_inverse_u" ["curve","p","p_len","cov","cov_len","y","sigma_y"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let cov=p.slice::<T>()?; let y=p.value()?; let s=p.value()?; p.end()?; invoke!(pairf,cal::curve_inverse_u(c,&q,&cov,y,s),inputs,out); } [0.0,4.0,0.1,1.3,0.7,4.0,16.0,0.01,0.0,0.0,0.0,0.0,0.01,0.0,0.0,0.0,0.0,0.01,0.0,0.0,0.0,0.0,0.01,2.0,0.01] => { let (v,s)=cal::curve_inverse_u(cal::Curve::Logistic4,&[0.1,1.3,0.7,4.0].map(T::from_f64),&DIAG.map(T::from_f64),T::from_f64(2.0),T::from_f64(0.01))?; Ok(vec![v.to_f64(),s.to_f64()]) };
38 c"curve_half_response" ["curve","p"] { let c=curve(p.uint()?)?; let q=p.rest::<T>(); invoke!(value,cal::curve_half_response(c,&q),inputs,out); } [0.0,0.1,1.3,0.7,4.0] => { Ok(vec![cal::curve_half_response(cal::Curve::Logistic4,&[0.1,1.3,0.7,4.0].map(T::from_f64))?.to_f64()]) };
39 c"curve_half_response_u" ["curve","p","p_len","cov"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let cov=p.rest::<T>(); invoke!(pairf,cal::curve_half_response_u(c,&q,&cov),inputs,out); } [0.0,4.0,0.1,1.3,0.7,4.0,0.01,0.0,0.0,0.0,0.0,0.01,0.0,0.0,0.0,0.0,0.01,0.0,0.0,0.0,0.0,0.01] => { let (v,s)=cal::curve_half_response_u(cal::Curve::Logistic4,&[0.1,1.3,0.7,4.0].map(T::from_f64),&DIAG.map(T::from_f64))?; Ok(vec![v.to_f64(),s.to_f64()]) };
40 c"nnls_work_len" ["m","n"] { let m=p.len()?; let n=p.len()?; p.end()?; out.push(integer(core_api::nnls::nnls_work_len(m,n))); } [3.0,2.0] => { Ok(vec![integer(core_api::nnls::nnls_work_len(3,2))]) };
41 c"nnls" ["m","n","a","a_len","b"] { let m=p.len()?; let n=p.len()?; let a=p.slice::<T>()?; let b=p.rest::<T>(); let mut x=zeros(n)?; let mut w=zeros(core_api::nnls::nnls_work_len(m,n))?; invoke!(outcome,core_api::nnls::nnls(&a,m,n,&b,&mut x,&mut w),inputs,out); append(out,&x); append(out,w.get(..n).unwrap_or(&[])); } [3.0,2.0,6.0,1.0,0.0,1.0,1.0,1.0,2.0,4.0,2.0,1.0] => { let a=[1.0,0.0,1.0,1.0,1.0,2.0].map(T::from_f64); let b=[4.0,2.0,1.0].map(T::from_f64); let mut x=[T::ZERO;2]; let mut w=[T::ZERO;20]; let o=core_api::nnls::nnls(&a,3,2,&b,&mut x,&mut w)?; Ok(vec![o.residual_norm.to_f64(),f64::from(o.iterations),f64::from(u32::try_from(o.free_count).unwrap_or(0)),x[0].to_f64(),x[1].to_f64(),w[0].to_f64(),w[1].to_f64()]) };
42 c"nnls_weighted" ["m","n","a","a_len","b","b_len","sigma"] { let m=p.len()?; let n=p.len()?; let a=p.slice::<T>()?; let b=p.slice::<T>()?; let sigma=p.rest::<T>(); let mut x=zeros(n)?; let mut w=zeros(core_api::nnls::nnls_work_len(m,n))?; invoke!(outcome,core_api::nnls::nnls_weighted(&a,m,n,&b,&sigma,&mut x,&mut w),inputs,out); append(out,&x); append(out,w.get(..n).unwrap_or(&[])); } [3.0,2.0,6.0,1.0,0.0,1.0,1.0,1.0,2.0,3.0,4.0,2.0,1.0,1.0,2.0,4.0] => { let a=[1.0,0.0,1.0,1.0,1.0,2.0].map(T::from_f64); let b=[4.0,2.0,1.0].map(T::from_f64); let s=[1.0,2.0,4.0].map(T::from_f64); let mut x=[T::ZERO;2]; let mut w=[T::ZERO;20]; let o=core_api::nnls::nnls_weighted(&a,3,2,&b,&s,&mut x,&mut w)?; Ok(vec![o.residual_norm.to_f64(),f64::from(o.iterations),f64::from(u32::try_from(o.free_count).unwrap_or(0)),x[0].to_f64(),x[1].to_f64(),w[0].to_f64(),w[1].to_f64()]) };
43 c"bounded_least_squares" ["m","n","a","a_len","b","b_len","lower","lower_len","upper"] { let m=p.len()?; let n=p.len()?; let a=p.slice::<T>()?; let b=p.slice::<T>()?; let lo=p.slice::<T>()?; let hi=p.rest::<T>(); let mut x=zeros(n)?; let mut w=zeros(core_api::nnls::nnls_work_len(m,n))?; invoke!(outcome,core_api::nnls::bounded_least_squares(&a,m,n,&b,&lo,&hi,&mut x,&mut w),inputs,out); append(out,&x); append(out,w.get(..n).unwrap_or(&[])); } [3.0,2.0,6.0,1.0,0.0,1.0,1.0,1.0,2.0,3.0,4.0,2.0,1.0,2.0,0.0,0.0,1.0,1.0] => { let a=[1.0,0.0,1.0,1.0,1.0,2.0].map(T::from_f64); let b=[4.0,2.0,1.0].map(T::from_f64); let lo=[T::ZERO;2]; let hi=[T::ONE;2]; let mut x=[T::ZERO;2]; let mut w=[T::ZERO;20]; let o=core_api::nnls::bounded_least_squares(&a,3,2,&b,&lo,&hi,&mut x,&mut w)?; Ok(vec![o.residual_norm.to_f64(),f64::from(o.iterations),f64::from(u32::try_from(o.free_count).unwrap_or(0)),x[0].to_f64(),x[1].to_f64(),w[0].to_f64(),w[1].to_f64()]) };
44 c"nnls_covariance" ["m","n","a","a_len","x","x_len","residual_norm"] { let m=p.len()?; let n=p.len()?; let a=p.slice::<T>()?; let x=p.slice::<T>()?; let rn=p.value()?; p.end()?; let mut cov=zeros(square(n)?)?; let mut w=zeros(square(n)?.saturating_mul(2))?; invoke!(unit,core_api::nnls::nnls_covariance(&a,m,n,&x,rn,&mut cov,&mut w),inputs,out); append(out,&cov); } [3.0,2.0,6.0,1.0,0.0,0.0,1.0,1.0,1.0,2.0,1.0,0.0,2.0] => { let a=[1.0,0.0,0.0,1.0,1.0,1.0].map(T::from_f64); let x=[1.0,0.0].map(T::from_f64); let mut cov=[T::ZERO;4]; let mut w=[T::ZERO;8]; core_api::nnls::nnls_covariance(&a,3,2,&x,T::from_f64(2.0),&mut cov,&mut w)?; Ok(cov.iter().map(|v| v.to_f64()).collect()) };
45 c"nnls_with_sum_constraint" ["m","n","a","a_len","b","b_len","total"] { let m=p.len()?; let n=p.len()?; let a=p.slice::<T>()?; let b=p.slice::<T>()?; let total=p.value()?; p.end()?; let mut x=zeros(n)?; let mut w=zeros(core_api::nnls::nnls_work_len(m.saturating_add(1),n))?; invoke!(outcome,core_api::nnls::nnls_with_sum_constraint(&a,m,n,&b,total,&mut x,&mut w),inputs,out); append(out,&x); append(out,w.get(..n).unwrap_or(&[])); } [3.0,2.0,6.0,1.0,0.0,0.0,1.0,1.0,1.0,3.0,0.9,0.5,1.2,1.0] => { let a=[1.0,0.0,0.0,1.0,1.0,1.0].map(T::from_f64); let b=[0.9,0.5,1.2].map(T::from_f64); let mut x=[T::ZERO;2]; let mut w=[T::ZERO;40]; let o=core_api::nnls::nnls_with_sum_constraint(&a,3,2,&b,T::ONE,&mut x,&mut w)?; Ok(vec![o.residual_norm.to_f64(),f64::from(o.iterations),f64::from(u32::try_from(o.free_count).unwrap_or(0)),x[0].to_f64(),x[1].to_f64(),w[0].to_f64(),w[1].to_f64()]) };
46 c"bfgs" ["f","ctx","x","x_len","options","work","work_len","out"] { let slot=p.uint()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::bfgs_work_len(x.len()))?; minimum(core_api::bfgs(|x:&[T],g:&mut [T]| vector(slot,x,g),&mut x,&o,&mut w),&x,inputs,out)?; } [2.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,0.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ZERO]; let mut w=vec![T::ZERO; core_api::bfgs_work_len(x.len())]; let r=core_api::bfgs(|x:&[T],g:&mut [T]| { g.fill(x[0]); x[0]*x[0] },&mut x,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
47 c"bfgs_fd" ["f","ctx","x","x_len","options","work","work_len","out"] { let slot=p.uint()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::bfgs_fd_work_len(x.len()))?; minimum(core_api::bfgs_fd(|x:&[T]| vector(slot,x,&mut []),&mut x,&o,&mut w),&x,inputs,out)?; } [1.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,1.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ONE]; let mut w=vec![T::ZERO; core_api::bfgs_fd_work_len(x.len())]; let r=core_api::bfgs_fd(|x:&[T]| x.iter().fold(T::ZERO,|a,v| a+*v**v),&mut x,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
48 c"lbfgs" ["f","ctx","history","x","x_len","options","work","work_len","out"] { let slot=p.uint()?; let history=p.len()?; let o=p.options()?; let mut x=p.rest::<T>(); let mut w=zeros(core_api::lbfgs_work_len(x.len(),history))?; minimum(core_api::lbfgs(|x:&[T],g:&mut [T]| vector(slot,x,g),&mut x,history,&o,&mut w),&x,inputs,out)?; } [2.0,3.0,0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0,0.0] => { let mut o = Options::<T>::default(); o.xtol_abs=T::from_f64(0.001); o.xtol_rel=T::from_f64(0.001); o.ftol_abs=T::from_f64(0.0001); o.ftol_rel=T::from_f64(0.0001); let mut x=[T::ZERO]; let mut w=vec![T::ZERO; core_api::lbfgs_work_len(x.len(),3)]; let r=core_api::lbfgs(|x:&[T],g:&mut [T]| { g.fill(x[0]); x[0]*x[0] },&mut x,3,&o,&mut w)?; let mut v=Vec::new(); pack!(minimum,r,v); append(&mut v,&x); Ok(v) };
49 c"bfgs_work_len" [] { let n=p.len()?; p.end()?; let v=core_api::bfgs_work_len(n); out.push(integer(v)); } [1.0] => { Ok(vec![integer(core_api::bfgs_work_len(1))]) };
50 c"bfgs_fd_work_len" [] { let n=p.len()?; p.end()?; let v=core_api::bfgs_fd_work_len(n); out.push(integer(v)); } [1.0] => { Ok(vec![integer(core_api::bfgs_fd_work_len(1))]) };
51 c"lbfgs_work_len" [] { let n=p.len()?; let m=p.len()?; p.end()?; let v=core_api::lbfgs_work_len(n,m); out.push(integer(v)); } [1.0,2.0] => { Ok(vec![integer(core_api::lbfgs_work_len(1,2))]) };
52 c"odr_fit" ["model","deriv","ctx","n","m","q","x","y","sigma_x","sigma_y","options","beta"] { odr_dispatch::<T>(0,&mut p,inputs,out)?; } odr_sample_args(0) => { odr_sample::<T>(0) };
53 c"odr_fit_cov" ["model","deriv","ctx","n","m","q","x","y","cov","options","beta"] { odr_dispatch::<T>(1,&mut p,inputs,out)?; } odr_sample_args(1) => { odr_sample::<T>(1) };
54 c"odr_fit_fd" ["model","ctx","n","m","q","x","y","sigma_x","sigma_y","options","beta"] { odr_dispatch::<T>(2,&mut p,inputs,out)?; } odr_sample_args(2) => { odr_sample::<T>(2) };
55 c"odr_fit_implicit" ["model","deriv","ctx","n","m","q","x","y","sigma_x","sigma_y","options","beta"] { odr_dispatch::<T>(3,&mut p,inputs,out)?; } odr_sample_args(3) => { odr_sample::<T>(3) };
56 c"odr_fixed" ["model","deriv","ctx","n","m","q","x","y","sigma_x","sigma_y","fixed","lower","upper","options","beta"] { odr_dispatch::<T>(4,&mut p,inputs,out)?; } odr_sample_args(4) => { odr_sample::<T>(4) };
57 c"odr_work_len" ["n","p","m","q"] { let (n,pp,m,q)=(p.len()?,p.len()?,p.len()?,p.len()?); p.end()?; out.push(integer(core_api::odr_work_len(n,pp,m,q))); } [3.0,1.0,1.0,1.0] => { Ok(vec![integer(core_api::odr_work_len(3,1,1,1))]) };
58 c"curve_value_batch" ["curve","p","p_len","x","x_len","out","out_len","detail"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let v=p.rest::<T>(); let mut r=zeros(v.len())?; match core_api::batch::curve_value_batch(c,&q,&v,&mut r) { Ok(())=>append(out,&r), Err((i,e))=>return Err(Fault::Batch(c::fault_of(&e,inputs),i)) } } [2.0,2.0,2.0,0.0,1.0,3.0] => { let mut r=[T::ZERO;2]; core_api::batch::curve_value_batch(cal::Curve::MichaelisMenten,&[2.0,0.0].map(T::from_f64),&[1.0,3.0].map(T::from_f64),&mut r).map_err(|(_,e)| e)?; Ok(r.iter().map(|v| v.to_f64()).collect()) };
59 c"curve_inverse_batch" ["curve","p","p_len","y","y_len","out","out_len","detail"] { let c=curve(p.uint()?)?; let q=p.slice::<T>()?; let v=p.rest::<T>(); let mut r=zeros(v.len())?; match core_api::batch::curve_inverse_batch(c,&q,&v,&mut r) { Ok(())=>append(out,&r), Err((i,e))=>return Err(Fault::Batch(c::fault_of(&e,inputs),i)) } } [2.0,2.0,2.0,0.0,0.5,1.0] => { let mut r=[T::ZERO;2]; core_api::batch::curve_inverse_batch(cal::Curve::MichaelisMenten,&[2.0,0.0].map(T::from_f64),&[0.5,1.0].map(T::from_f64),&mut r).map_err(|(_,e)| e)?; Ok(r.iter().map(|v| v.to_f64()).collect()) };
}
#[cfg(test)]
const DIAG: [f64; 16] = [
    0.01, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 0.01,
];
helpers! { curve [] (n: u32) -> Result<cal::Curve, Fault> { match n { 0 => Ok(cal::Curve::Logistic4), 1 => Ok(cal::Curve::Logistic5), 2 => Ok(cal::Curve::MichaelisMenten), _ => Err(bad()) } } }
helpers! { integer [](n: usize) -> f64 { let n=u64::try_from(n).unwrap_or(u64::MAX); if n <= (1_u64 << 53) { f64::from(u32::try_from(n >> 32).unwrap_or(0)) * 4_294_967_296.0 + f64::from(u32::try_from(n & 0xffff_ffff).unwrap_or(0)) } else { f64::from_bits(n) } } }
helpers! { minimum [T: Float] (r: Result<core_api::Minimum<T>, core_api::Error<T>>, x: &[T], inputs: &[&str], out: &mut Vec<f64>,) -> Result<(), Fault> { match r { Ok(r) => { pack!(minimum, r, out); append(out, x); Ok(()) } Err(e) => { if let Some((_, value, it, ev)) = c::limit_of(&e) { floats!(out; value); counts!(out; it,ev,u32::MAX,4); append(out, x); } Err(Fault::Core(c::fault_of(&e, inputs))) } } } }
/// Calls the host with a frame of two inputs and two outputs: `[la, lb, lo1, lo2, a.., b.., o1.., o2..]`.
fn pair_call<T: Float>(slot: u32, a: &[T], b: &[T], o1: &mut [T], o2: &mut [T]) {
    let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(0));
    let mut frame = vec![
        count(a.len()),
        count(b.len()),
        count(o1.len()),
        count(o2.len()),
    ];
    append(&mut frame, a);
    append(&mut frame, b);
    let start = frame.len();
    frame.resize(start + o1.len() + o2.len(), 0.0);
    host(
        slot,
        f64::from_bits(u64::try_from(frame.as_mut_ptr() as usize).unwrap_or(0)),
    );
    for (to, from) in o1
        .iter_mut()
        .chain(o2.iter_mut())
        .zip(frame.iter().skip(start))
    {
        *to = T::from_f64(*from);
    }
}
/// Writes the head and the three arrays of a fit result, or the partial result of a limit error.
fn odr_emit<T: Float>(
    result: Result<core_api::OdrOutcome<T>, core_api::Error<T>>,
    beta: &[T],
    delta: &[T],
    covb: &[T],
    inputs: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let head = |out: &mut Vec<f64>, s: f64, scale: f64, dof: u32, it: u32, ev: u32, stop: i32| {
        out.extend([s, scale]);
        counts!(out; dof, it, ev, stop, u32::try_from(beta.len()).unwrap_or(0), u32::try_from(delta.len()).unwrap_or(0));
    };
    match result {
        Ok(r) => head(
            out,
            r.s.to_f64(),
            r.scale.to_f64(),
            u32::try_from(r.dof).unwrap_or(0),
            r.iterations,
            r.evaluations,
            c::stop_code(r.stop),
        ),
        Err(e) => {
            if let Some((_, value, it, ev)) = c::limit_of(&e) {
                head(out, value.to_f64(), f64::NAN, 0, it, ev, 4);
                append(out, beta);
                append(out, delta);
                append(out, covb);
            }
            return Err(Fault::Core(c::fault_of(&e, inputs)));
        }
    }
    append(out, beta);
    append(out, delta);
    append(out, covb);
    Ok(())
}
/// Function numbers of the fits with errors in both axes: 0 fit, 1 fit with covariance, 2 finite
/// differences, 3 implicit, 4 fixed or bounded.
fn odr_dispatch<T: Float>(
    kind: u32,
    p: &mut Reader<'_>,
    inputs: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let model = p.uint()?;
    let deriv = if kind == 2 { 0 } else { p.uint()? };
    let (n, m, q) = (p.len()?, p.len()?, p.len()?);
    let (x, y) = (p.slice::<T>()?, p.slice::<T>()?);
    let (sx, sy) = if kind == 1 {
        (Vec::new(), Vec::new())
    } else {
        (p.slice::<T>()?, p.slice::<T>()?)
    };
    let cov = if kind == 1 {
        p.slice::<T>()?
    } else {
        Vec::new()
    };
    let (fixed, lower, upper) = if kind == 4 {
        (p.slice::<T>()?, p.slice::<T>()?, p.slice::<T>()?)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    let o = p.options::<T>()?;
    let mut beta = p.rest::<T>();
    let mut delta = zeros::<T>(n.checked_mul(m).ok_or_else(bad)?)?;
    let mut covb = zeros::<T>(square(beta.len())?)?;
    let mut work = zeros::<T>(core_api::odr_work_len(n, beta.len(), m, q))?;
    let data = core_api::OdrData {
        n,
        m,
        q,
        x: &x,
        y: &y,
        sigma_x: &sx,
        sigma_y: &sy,
    };
    let full = core_api::OdrDataCov {
        n,
        m,
        q,
        x: &x,
        y: &y,
        cov: &cov,
    };
    let mask: Vec<bool> = fixed.iter().map(|v| *v != T::ZERO).collect();
    let limits = core_api::OdrLimits {
        fixed: (!mask.is_empty()).then_some(&mask[..]),
        lower: (!lower.is_empty()).then_some(&lower[..]),
        upper: (!upper.is_empty()).then_some(&upper[..]),
    };
    let mut o_out = core_api::OdrOut {
        delta: &mut delta,
        cov: &mut covb,
    };
    let model_fn = |a: &[T], b: &[T], r: &mut [T]| pair_call(model, a, b, r, &mut []);
    let deriv_fn = |a: &[T], b: &[T], g: &mut [T], xd: &mut [T]| pair_call(deriv, a, b, g, xd);
    let result = match kind {
        0 => core_api::odr_fit(
            model_fn, deriv_fn, &data, &mut beta, &mut o_out, &o, &mut work,
        ),
        1 => core_api::odr_fit_cov(
            model_fn, deriv_fn, &full, &mut beta, &mut o_out, &o, &mut work,
        ),
        2 => core_api::odr_fit_fd(model_fn, &data, &mut beta, &mut o_out, &o, &mut work),
        3 => core_api::odr_fit_implicit(
            model_fn, deriv_fn, &data, &mut beta, &mut o_out, &o, &mut work,
        ),
        _ => core_api::odr_fixed(
            model_fn, deriv_fn, &data, &limits, &mut beta, &mut o_out, &o, &mut work,
        ),
    };
    odr_emit(result, &beta, &delta, &covb, inputs, out)?;
    Ok(())
}
/// Model of the sample fits, computed in f64 so that both precisions give the same bits as the host:
/// `b0 x0` (explicit) or `b0 x0 - x1` (implicit, two x values).
#[cfg(test)]
fn odr_sample_fn<T: Float>(x: &[T], b: &[T], o: &mut [T]) {
    let second = x.get(1).map_or(0.0, |v| v.to_f64());
    o[0] = T::from_f64(b[0].to_f64() * x[0].to_f64() - second);
}
#[cfg(test)]
fn odr_sample_deriv<T: Float>(x: &[T], b: &[T], g: &mut [T], xd: &mut [T]) {
    g[0] = x[0];
    xd[0] = b[0];
    if let Some(v) = xd.get_mut(1) {
        *v = T::from_f64(-1.0);
    }
}
/// Wire arguments of the sample fit of a kind (see `odr_dispatch`).
#[cfg(test)]
fn odr_sample_args(kind: u32) -> Vec<f64> {
    let implicit = kind == 3;
    let mut a = vec![4.0];
    if kind != 2 {
        a.push(5.0);
    }
    a.extend([3.0, if implicit { 2.0 } else { 1.0 }, 1.0]);
    let x: &[f64] = if implicit {
        &[1.0, 2.1, 2.0, 3.9, 3.0, 6.2]
    } else {
        &[1.0, 2.0, 3.0]
    };
    let y: &[f64] = if implicit {
        &[0.0, 0.0, 0.0]
    } else {
        &[2.1, 3.9, 6.2]
    };
    for list in [x, y] {
        a.push(integer(list.len()));
        a.extend(list);
    }
    if kind == 1 {
        a.extend([
            12.0, 0.01, 0.0, 0.0, 0.01, 0.01, 0.0, 0.0, 0.01, 0.01, 0.0, 0.0, 0.01,
        ]);
    } else {
        a.push(integer(x.len()));
        a.extend(x.iter().map(|_| 0.1));
        a.push(integer(y.len()));
        a.extend(y.iter().map(|_| 0.1));
    }
    if kind == 4 {
        a.extend([0.0, 1.0, 0.0, 1.0, 10.0]);
    }
    a.extend([0.001, 0.001, 0.0001, 0.0001, 0.0, 10_000.0, 100_000.0, 1.5]);
    a
}
#[cfg(test)]
fn odr_sample<T: Float>(kind: u32) -> Result<Vec<f64>, core_api::Error<T>> {
    let args = odr_sample_args(kind);
    let mut r = Reader(&args);
    let _ = r.uint();
    let _ = if kind == 2 { Ok(0) } else { r.uint() };
    let mut out = Vec::new();
    // The sample runs the same core call as the dispatcher, so the direct check only differs by the host frame.
    let (n, m, q) = (3, if kind == 3 { 2 } else { 1 }, 1);
    let t = |v: &[f64]| -> Vec<T> { v.iter().map(|a| T::from_f64(*a)).collect() };
    let (x, y) = if kind == 3 {
        (t(&[1.0, 2.1, 2.0, 3.9, 3.0, 6.2]), t(&[0.0; 3]))
    } else {
        (t(&[1.0, 2.0, 3.0]), t(&[2.1, 3.9, 6.2]))
    };
    let sx = t(&vec![0.1; x.len()]);
    let sy = t(&[0.1; 3]);
    let cov = t(&[
        0.01, 0.0, 0.0, 0.01, 0.01, 0.0, 0.0, 0.01, 0.01, 0.0, 0.0, 0.01,
    ]);
    let mut o = Options::<T>::default();
    o.xtol_abs = T::from_f64(0.001);
    o.xtol_rel = T::from_f64(0.001);
    o.ftol_abs = T::from_f64(0.0001);
    o.ftol_rel = T::from_f64(0.0001);
    o.gtol = T::ZERO;
    o.max_iter = 10_000;
    o.max_evals = 100_000;
    let mut beta = [T::from_f64(1.5)];
    let (mut delta, mut covb) = (vec![T::ZERO; n * m], [T::ZERO]);
    let mut work = vec![T::ZERO; core_api::odr_work_len(n, 1, m, q)];
    let data = core_api::OdrData {
        n,
        m,
        q,
        x: &x,
        y: &y,
        sigma_x: &sx,
        sigma_y: &sy,
    };
    let full = core_api::OdrDataCov {
        n,
        m,
        q,
        x: &x,
        y: &y,
        cov: &cov,
    };
    let (lo, hi) = ([T::ZERO], [T::from_f64(10.0)]);
    let limits = core_api::OdrLimits {
        fixed: None,
        lower: Some(&lo),
        upper: Some(&hi),
    };
    let mut oo = core_api::OdrOut {
        delta: &mut delta,
        cov: &mut covb,
    };
    let (mf, df) = (odr_sample_fn::<T>, odr_sample_deriv::<T>);
    let r = match kind {
        0 => core_api::odr_fit(mf, df, &data, &mut beta, &mut oo, &o, &mut work)?,
        1 => core_api::odr_fit_cov(mf, df, &full, &mut beta, &mut oo, &o, &mut work)?,
        2 => core_api::odr_fit_fd(mf, &data, &mut beta, &mut oo, &o, &mut work)?,
        3 => core_api::odr_fit_implicit(mf, df, &data, &mut beta, &mut oo, &o, &mut work)?,
        _ => core_api::odr_fixed(mf, df, &data, &limits, &mut beta, &mut oo, &o, &mut work)?,
    };
    out.extend([r.s.to_f64(), r.scale.to_f64()]);
    counts!(out; u32::try_from(r.dof).unwrap_or(0), r.iterations, r.evaluations, c::stop_code(r.stop), 1_u32, u32::try_from(n * m).unwrap_or(0));
    append(&mut out, &beta);
    append(&mut out, &delta);
    append(&mut out, &covb);
    Ok(out)
}
/// Dispatches one function. Float arguments round to T; integer slots retain their bits.
/// # Errors
/// Returns `BadCall` for an invalid list, otherwise the core C fault. Results clear on errors other than iteration limit.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX {
        return Err(bad());
    }
    let result = dispatch::<T>(function, args, out);
    if result
        .as_ref()
        .is_err_and(|e| !matches!(e,Fault::Core(c) if c.detail().code==3))
    {
        out.clear();
    }
    result
}
helpers! { empty [] () -> c::RmOptimsmallErrorDetail { c::fault_of( &core_api::Error::<f64>::InvalidInput { name: "", reason: "", }, &[], ) .detail() } }
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: c::RmOptimsmallErrorDetail,
    invalid: bool,
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: { let mut d=empty(); d.code=0; d }, invalid:false }); }
helpers! { run [T: Float] (function: u32) -> i32 { STATE.with(|state| { let Ok(mut s) = state.try_borrow_mut() else { return 100; }; let State { args, out, detail, invalid, } = &mut *s; let result = if *invalid { out.clear(); Err(bad()) } else { call::<T>(function, args, out) }; *detail = empty(); detail.code = 0; match result { Ok(()) => 0, Err(Fault::Core(e)) => { *detail = e.detail(); detail.code } Err(Fault::Batch(e, i)) => { *detail = e.detail(); if let Some(i) = i.and_then(|i| u64::try_from(i).ok()) { detail.index = i; detail.set |= c::RM_OPTIMSMALL_DETAIL_INDEX; } detail.code } Err(Fault::BadCall(reason)) => { detail.code = 100; for (to, from) in detail.reason.iter_mut().zip(reason.bytes()) { *to = core::ffi::c_char::from_ne_bytes([from]); } 100 } } }) } }
helpers! { address [T] (p: *const T) -> u32 { u32::try_from(p as usize).unwrap_or(0) } }
macro_rules! exports {
    ($($name:ident($($arg:ident:$ty:ty),*) -> $ret:ty $body:block)*) => { $(
        #[doc="WebAssembly ABI export; see docs/wasm.md for lifetime and call requirements."]
        #[unsafe(no_mangle)] pub extern "C" fn $name($($arg:$ty),*) -> $ret $body
    )* };
}
exports! {
    rm_optimsmall_wasm_args(count:u32)->u32 { STATE.with(|s| { let Ok(mut s)=s.try_borrow_mut() else { return 0; }; s.out.clear(); s.invalid=usize::try_from(count).map_or(true,|n| n>MAX); if s.invalid { s.args.clear(); return 0; } s.args.resize(usize::try_from(count).unwrap_or(0),0.0); address(s.args.as_ptr()) }) }
    rm_optimsmall_wasm_call(function:u32)->i32 { run::<f64>(function) }
    rm_optimsmall_wasm_call_f32(function:u32)->i32 { run::<f32>(function) }
    rm_optimsmall_wasm_result_ptr()->u32 { STATE.with(|s| s.try_borrow().map_or(0,|s| address(s.out.as_ptr()))) }
    rm_optimsmall_wasm_result_len()->u32 { STATE.with(|s| s.try_borrow().map_or(0,|s| u32::try_from(s.out.len()).unwrap_or(0))) }
    rm_optimsmall_wasm_error_ptr()->u32 { STATE.with(|s| s.try_borrow().map_or(0,|s| address(&raw const s.detail))) }
    rm_optimsmall_wasm_function_count()->u32 { 60 }
    rm_optimsmall_wasm_function_name(function:u32)->u32 { usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0,|s| address(s.as_ptr())) }
    rm_optimsmall_wasm_status_name(status:i32)->u32 { address(if status==100 { c"bad_call".as_ptr() } else { c::rm_optimsmall_error_kind_name(status) }) }
    rm_optimsmall_wasm_version()->u32 { address(c::rm_optimsmall_version()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    extern "C" fn rm_optimsmall_host_call(slot: u32, x: f64) -> f64 {
        if slot == 0 {
            return x * x;
        }
        if slot >= 4 {
            let base = usize::try_from(x.to_bits()).unwrap_or(0) as *mut f64;
            // SAFETY: pair_call() passes the address of a live frame of at least four values.
            let head = unsafe { core::slice::from_raw_parts(base, 4) };
            let sizes: Vec<usize> = head
                .iter()
                .map(|v| v.to_string().parse().unwrap_or(0))
                .collect();
            let total: usize = sizes.iter().sum();
            let tail = base.wrapping_add(4);
            // SAFETY: the frame holds the four head values and `total` more, uniquely borrowed by the caller.
            let frame = unsafe { core::slice::from_raw_parts_mut(tail, total) };
            let (a, rest) = frame.split_at_mut(sizes[0]);
            let (b, rest) = rest.split_at_mut(sizes[1]);
            let (o1, o2) = rest.split_at_mut(sizes[2]);
            if slot == 4 {
                o1[0] = b[0] * a[0] - a.get(1).copied().unwrap_or(0.0);
            } else {
                o1[0] = a[0];
                o2[0] = b[0];
                if let Some(v) = o2.get_mut(1) {
                    *v = -1.0;
                }
            }
            return 0.0;
        }
        // SAFETY: test vector callbacks receive the live, uniquely borrowed frame created by vector().
        let frame = unsafe {
            core::slice::from_raw_parts_mut(
                usize::try_from(x.to_bits()).unwrap_or(0) as *mut f64,
                if slot == 1 { 3 } else { 4 },
            )
        };
        let [_, _, v, y @ ..] = frame else {
            return f64::NAN;
        };
        if slot == 2 {
            y.fill(*v);
        } else if slot == 3 {
            y.fill(1.0);
        }
        *v * *v
    }
    fn bits(x: &[f64]) -> Vec<u64> {
        x.iter().map(|v| v.to_bits()).collect()
    }
    pub(super) fn check<T: Float>(id: u32, args: &[f64], expected: &[f64]) -> Result<(), Fault> {
        set_native_host(rm_optimsmall_host_call);
        let mut out = vec![999.0];
        call::<T>(id, args, &mut out)?;
        assert_eq!(bits(&out), bits(expected), "function {id}");
        Ok(())
    }
    #[test]
    fn all_core_bits() -> Result<(), Fault> {
        direct_cases::<f64>()?;
        direct_cases::<f32>()
    }
    #[test]
    fn malformed_calls_clear_results() {
        let mut out = vec![9.0];
        assert!(call::<f64>(u32::MAX, &[], &mut out).is_err());
        assert_eq!(out.len(), 0);
        STATE.with(|s| s.borrow_mut().args = vec![]);
        assert_eq!(run::<f64>(0), 100);
        STATE.with(|s| assert_eq!(s.borrow().out.len(), 0));
    }
    macro_rules! cases { ($($name:ident $body:block)*) => { $(#[test] fn $name() $body)* }; }
    cases! {
        c_errors_and_details {
            let o=[0.001,0.001,0.0001,0.0001,0.0,10_000.0,100_000.0];
            let scalar=[&[0.0,f64::NAN,2.0][..],&o].concat();
            let minimum=[&[1.0][..],&o,&[f64::NAN]].concat();
            let lm=[&[2.0,3.0,1.0][..],&o,&[f64::NAN]].concat();
            for (id,args,status,field) in [(0,scalar.clone(),769,"a"),(1,scalar.clone(),769,"a"),(2,scalar,769,"a"),(6,vec![1.0,f64::NAN],769,"x"),(3,vec![0.0],769,"n"),(5,vec![0.0,1.0,1.0],769,"m"),(10,lm,1025,"x"),(8,minimum.clone(),769,"x"),(9,minimum,769,"x")] {
                for single in [false,true] {
                    STATE.with(|s| { let mut s=s.borrow_mut(); s.args=args.clone(); s.invalid=false; });
                    assert_eq!(if single { run::<f32>(id) } else { run::<f64>(id) },status,"function {id}");
                    STATE.with(|s| { let s=s.borrow(); assert_eq!(s.detail.code,status); assert_eq!(s.out.len(),0); let text:Vec<_>=s.detail.field.iter().map(|v| v.to_ne_bytes()[0]).take_while(|v| *v!=0).collect(); assert_eq!(text,field.as_bytes()); });
                }
            }
        }
        names_follow_c_exports {
            let source=include_str!("../../capi/src/lib.rs");
            let exports:Vec<_>=source.lines().filter(|l| l.starts_with("method_1d! {") || l.starts_with("bracket! {") || l.starts_with("pair! {")).filter(|l| !l.contains("rm_optimsmall_odr_")).filter_map(|l| l.split("rm_optimsmall_").nth(1)).filter_map(|s| s.split(',').next()).collect();
            assert_eq!(exports.len()+3,31); assert_eq!(FUNCTION_NAMES.len(),60); for name in FUNCTION_NAMES.iter().skip(12).take(3) { assert!(source.contains(&format!("pub extern \"C\" fn rm_optimsmall_{}(",name.to_string_lossy()))); }
            for (name,expected) in FUNCTION_NAMES.iter().take(12).chain(FUNCTION_NAMES.iter().skip(15).take(6)).zip(exports.into_iter().filter(|e| !e.contains("bfgs"))) { assert_eq!(name.to_bytes(),expected.as_bytes()); }
            assert_eq!(rm_optimsmall_wasm_function_count(),60); assert_eq!(rm_optimsmall_wasm_function_name(60),0);
        }
        bad_counts_and_state_reset {
            for (id,args) in [(0,vec![]),(0,vec![0.0;11]),(3,vec![1.0]),(4,vec![1.0,9.0]),(3,vec![-1.0]),(3,vec![0.5]),(3,vec![f64::NAN]),(99,vec![])] {
                STATE.with(|s| { let mut s=s.borrow_mut(); s.args=args; s.out=vec![7.0]; s.invalid=false; });
                assert_eq!(rm_optimsmall_wasm_call(id),100); assert_eq!(rm_optimsmall_wasm_call_f32(id),100); assert_eq!(rm_optimsmall_wasm_result_len(),0);
            }
            assert_eq!(rm_optimsmall_wasm_args(16_777_217),0); assert_eq!(run::<f64>(3),100);
            rm_optimsmall_wasm_args(2); STATE.with(|s| s.borrow_mut().args=vec![1.0,4.0]);
            assert_eq!(rm_optimsmall_wasm_call(3),0); STATE.with(|s| { let s=s.borrow(); assert_eq!(s.detail.code,0); assert_eq!(s.detail.field,[0;32]); assert_eq!(s.detail.reason,[0;128]); });
        }
        iteration_limits_and_integer_slots {
            set_native_host(rm_optimsmall_host_call);
            for id in [0,1,8,9,10,11] {
                let mut args=if id<2 { vec![0.0,-1.0,2.0] } else if id<10 { vec![1.0] } else if id==10 { vec![2.0,3.0,1.0] } else { vec![2.0,1.0] };
                args.extend([0.0,0.0,0.0,0.0,0.0,1.0,1.0]); if id>=8 { args.push(1.0); }
                STATE.with(|s| { let mut s=s.borrow_mut(); s.args=args; s.invalid=false; }); assert_eq!(run::<f64>(id),3); assert!(rm_optimsmall_wasm_result_len()>0);
            }
            assert_eq!(integer(usize::try_from(1_u64<<32).unwrap_or(0)).to_bits(),4_294_967_296.0_f64.to_bits());
            if let Ok(n)=usize::try_from((1_u64<<53)+1) { assert_eq!(integer(n).to_bits(),(1_u64<<53)+1); }
        }
    }
}
