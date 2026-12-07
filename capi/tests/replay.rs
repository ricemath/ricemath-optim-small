//! Bitwise fixture replay through the C boundary and the core API.
#![cfg(test)]
#[path = "../../tests/common/problems.rs"]
mod problems;
use core::ffi::c_void;
use problems::Problem;
use ricemath_optim_small::{self as core_api, Error, Float, Options};
use ricemath_optim_small_capi::*;
use std::collections::{BTreeMap, BTreeSet};
type Check = Result<(), String>;
macro_rules! same {
    ($a:expr, $b:expr) => {
        if $a != $b {
            return Err(format!("{} != {}", stringify!($a), stringify!($b)));
        }
    };
}
struct Case<'a> {
    fields: BTreeMap<&'a str, &'a str>,
}
impl<'a> Case<'a> {
    fn get(&self, name: &str) -> &'a str {
        self.fields[name]
    }
    fn num<T: Float>(&self, name: &str) -> T {
        number(self.get(name))
    }
    fn options<T: Float>(&self) -> Options<T> {
        let mut o = Options::default();
        if self.get("xtol") != "-" {
            o.xtol_abs = self.num("xtol");
            o.xtol_rel = o.xtol_abs;
        }
        if self.get("ftol") != "-" {
            o.ftol_abs = self.num("ftol");
            o.ftol_rel = o.ftol_abs;
        }
        if self.get("max_evals") != "-" {
            o.max_evals = self.get("max_evals").parse().unwrap();
        }
        o
    }
    fn variant(&self, name: &str) -> usize {
        usize::from(self.get("variant") == name)
    }
    fn problem(&self) -> Problem {
        Problem::parse(self.get("problem")).unwrap()
    }
}
fn number<T: Float>(s: &str) -> T {
    T::from_f64(if s == "-" {
        f64::NAN
    } else {
        s.parse::<f64>().unwrap()
    })
}
fn list<T: Float>(s: &str) -> Vec<T> {
    if s == "-" || s.is_empty() {
        Vec::new()
    } else {
        s.split(',').map(number).collect()
    }
}

fn check<T: Float, R>(
    error: &str,
    result: &Result<R, Error<T>>,
    inputs: &[&str],
    mut call: impl FnMut(*mut RmOptimsmallErrorDetail) -> Result<i32, String>,
) -> Check {
    let zero = RmOptimsmallErrorDetail {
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
    let expected = result
        .as_ref()
        .err()
        .map_or(zero, |e| fault_of(e, inputs).detail());
    let mut detail = RmOptimsmallErrorDetail {
        code: -9,
        set: 99,
        expected: 77,
        found: 66,
        index: 55,
        expected_value: -3.0,
        found_value: -4.0,
        field: [42; 32],
        reason: [43; 128],
    };
    let code = call(&raw mut detail)?;
    same!(code, expected.code);
    same!(
        detail.expected_value.to_bits(),
        expected.expected_value.to_bits()
    );
    same!(detail.found_value.to_bits(), expected.found_value.to_bits());
    same!(detail, expected);
    let kind = match error.split(':').next().unwrap() {
        "-" => 0,
        "InvalidInput" => 1,
        "NonFiniteValue" => 2,
        "IterationLimit" => 3,
        "NotPositiveDefinite" => 4,
        other => return Err(format!("unknown error {other}")),
    };
    same!(rm_optimsmall_error_kind(code), kind);
    if let Some(name) = error.strip_prefix("InvalidInput:") {
        match result {
            Err(Error::InvalidInput { name: actual, .. }) => same!(*actual, name),
            _ => return Err("expected InvalidInput".into()),
        }
    }
    if result.is_err() {
        same!(call(core::ptr::null_mut())?, code);
    }
    Ok(())
}
macro_rules! table {
    ($emit:ident) => { $emit! {
        (scalar, "golden", core_api::golden, rm_optimsmall_golden, rm_optimsmall_golden_f32),
        (scalar, "brent_min", core_api::brent_min, rm_optimsmall_brent_min, rm_optimsmall_brent_min_f32),
        (bracket, "bracket_min", core_api::bracket_min, rm_optimsmall_bracket_min, rm_optimsmall_bracket_min_f32),
        (solve, "cholesky_solve", core_api::cholesky_solve, rm_optimsmall_cholesky_solve, rm_optimsmall_cholesky_solve_f32),
        (covariance, "covariance", core_api::covariance, rm_optimsmall_covariance, rm_optimsmall_covariance_f32),
        (gradient, "gradient_fd", core_api::gradient_fd, rm_optimsmall_gradient_fd, rm_optimsmall_gradient_fd_f32),
        (jacobian, "jacobian_fd", core_api::jacobian_fd, rm_optimsmall_jacobian_fd, rm_optimsmall_jacobian_fd_f32)
    } };
}
macro_rules! invoke {
    (scalar,$c:expr,$m:path,$e:ident) => {
        scalar($c, |f, a, b, o| $m(f, a, b, o), $e)
    };
    (bracket,$c:expr,$m:path,$e:ident) => {
        bracket($c, |f, a, b, o| $m(f, a, b, o), $e)
    };
    (solve,$c:expr,$m:path,$e:ident) => {
        solve($c, $m, $e)
    };
    (covariance,$c:expr,$m:path,$e:ident) => {
        covariance($c, $m, $e)
    };
    (gradient,$c:expr,$m:path,$e:ident) => {
        gradient($c, |f, x, g| $m(f, x, g), $e)
    };
    (jacobian,$c:expr,$m:path,$e:ident) => {
        jacobian($c, |f, x, r, j, w| $m(f, x, r, j, w), $e)
    };
}
macro_rules! precision {
    ($module:ident, $t:ty, $bits:ty, $factor:ident, $nd:ident, $pow:ident, $lm:ident, $fd:ident, $(($handler:ident, $name:literal, $method:path, $c:ident)),+) => {
    mod $module {
        use super::*;
        type T = $t;
        fn bits(s: &[T]) -> Vec<$bits> { s.iter().map(|x| x.to_bits()).collect() }
        unsafe extern "C" fn f1(x: T, ctx: *mut c_void) -> T {
            // SAFETY: replay passes a live Problem as ctx for this synchronous call.
            unsafe { (*ctx.cast::<Problem>()).f1(x) }
        }
        unsafe extern "C" fn f(x: *const T, n: usize, ctx: *mut c_void) -> T {
            // SAFETY: replay passes a live Problem as ctx.
            let p = unsafe { *ctx.cast::<Problem>() };
            // SAFETY: the C wrapper supplies a readable slice of n elements.
            p.f(unsafe { core::slice::from_raw_parts(x, n) })
        }
        unsafe extern "C" fn residual(x: *const T, n: usize, r: *mut T, m: usize, ctx: *mut c_void) {
            // SAFETY: replay passes a live Problem as ctx.
            let p = unsafe { *ctx.cast::<Problem>() };
            // SAFETY: the wrapper supplies readable x and disjoint writable r slices.
            let x = unsafe { core::slice::from_raw_parts(x, n) };
            // SAFETY: r is writable for m elements during this callback.
            p.residual(x, unsafe { core::slice::from_raw_parts_mut(r, m) });
        }
        fn context(p: &mut Problem) -> *mut c_void { core::ptr::from_mut(p).cast() }
        fn scalar(c: &Case<'_>, method: impl FnOnce(&mut dyn FnMut(T)->T,T,T,&Options<T>)->Result<core_api::Scalar<T>,Error<T>>, export: unsafe extern "C" fn(RmOptimsmallFn1<T>,*mut c_void,T,T,*const RmOptimsmallOptions<T>,*mut RmOptimsmallScalar<T>,*mut RmOptimsmallErrorDetail)->i32) -> Check {
            let mut p = c.problem(); let o = c.options(); let co = options_values(&o);
            let result = method(&mut |x| p.f1(x), c.num("a"), c.num("b"), &o);
            let marker = RmOptimsmallScalar { x: -9.0, value: -8.0, lo: -7.0, hi: -6.0, iterations: 99, evaluations: 98, stop: -1 };
            check(c.get("error"), &result, &["f","ctx","a","b","options","out","detail"], |d| {
                let mut out = marker;
                // SAFETY: callback context, options, output and optional detail are live and disjoint.
                let code = unsafe { export(Some(f1),context(&mut p),c.num("a"),c.num("b"),&co,&raw mut out,d) };
                let want = match &result {
                    Ok(s) => scalar_of(s),
                    Err(e) => if let Some((x,value,iterations,evaluations)) = limit_of(e) {
                        same!(out.lo.is_nan() && out.hi.is_nan(), true);
                        RmOptimsmallScalar { x,value,iterations,evaluations,lo:out.lo,hi:out.hi,stop:4 }
                    } else { marker },
                };
                same!(bits(&[out.x,out.value,out.lo,out.hi]),bits(&[want.x,want.value,want.lo,want.hi]));
                same!((out.iterations,out.evaluations,out.stop),(want.iterations,want.evaluations,want.stop));
                Ok(code)
            })
        }
        fn bracket(c: &Case<'_>, method: impl FnOnce(&mut dyn FnMut(T)->T,T,T,&Options<T>)->Result<core_api::Bracket<T>,Error<T>>, export: unsafe extern "C" fn(RmOptimsmallFn1<T>,*mut c_void,T,T,*const RmOptimsmallOptions<T>,*mut RmOptimsmallBracket<T>,*mut RmOptimsmallErrorDetail)->i32) -> Check {
            let mut p = c.problem(); let o = c.options(); let co = options_values(&o);
            let result = method(&mut |x| p.f1(x),c.num("a"),c.num("b"),&o);
            let marker = RmOptimsmallBracket { a:-9.0,b:-8.0,c:-7.0,fa:-6.0,fb:-5.0,fc:-4.0,evaluations:99 };
            check(c.get("error"),&result,&["f","ctx","a","b","options","out","detail"],|d| {
                let mut out = marker;
                // SAFETY: all pointers are live, correctly sized and disjoint; detail may be null.
                let code = unsafe { export(Some(f1),context(&mut p),c.num("a"),c.num("b"),&co,&raw mut out,d) };
                let want = match &result { Ok(b) => bracket_of(b), Err(e) => if let Some((x,value,_,evaluations))=limit_of(e) {
                    same!([out.a,out.c,out.fa,out.fc].iter().all(|v| v.is_nan()),true);
                    RmOptimsmallBracket { b:x,fb:value,evaluations,..out }
                } else { marker } };
                same!(bits(&[out.a,out.b,out.c,out.fa,out.fb,out.fc]),bits(&[want.a,want.b,want.c,want.fa,want.fb,want.fc]));
                same!(out.evaluations,want.evaluations); Ok(code)
            })
        }
        fn solve(c: &Case<'_>, method: impl FnOnce(&[T],usize,&mut [T])->Result<(),Error<T>>, export: unsafe extern "C" fn(*const T,usize,usize,*mut T,usize,*mut RmOptimsmallErrorDetail)->i32) -> Check {
            let parts: Vec<_> = c.get("extra").split(';').collect();
            let n = parts[0].parse().unwrap(); let a: Vec<T> = list(parts[1]); let b: Vec<T> = list(parts[2]);
            let mut ac = a.clone(); let mut bc = b.clone();
            let factor = core_api::cholesky_factor(&mut ac,n);
            let failed_factor = factor.is_err();
            let factor_inputs = &["a","a_len","n","detail"];
            let solve_inputs = &["l","l_len","n","b","b_len","detail"];
            let result = factor.and_then(|()| method(&ac,n,&mut bc));
            check(c.get("error"),&result,if failed_factor { factor_inputs } else { solve_inputs },|d| {
                let mut a = a.clone(); let mut b = b.clone();
                let code = if failed_factor {
                    // SAFETY: a is writable for its length; d is optional disjoint caller storage.
                    unsafe { $factor(a.as_mut_ptr(),a.len(),n,d) }
                } else {
                    check("-",&Ok::<(),Error<T>>(()),factor_inputs,|fd| {
                        // SAFETY: a is writable for its length; fd is live disjoint caller storage.
                        let code = unsafe { $factor(a.as_mut_ptr(),a.len(),n,fd) };
                        same!(bits(&a),bits(&ac)); Ok(code)
                    })?;
                    // SAFETY: a and b are live disjoint buffers of the stated lengths.
                    unsafe { export(a.as_ptr(),a.len(),n,b.as_mut_ptr(),b.len(),d) }
                };
                same!(bits(&a),bits(&ac)); same!(bits(&b),bits(&bc)); Ok(code)
            })
        }
        fn covariance(c: &Case<'_>, method: impl FnOnce(&[T],usize,usize,T,&mut [T],&mut [T])->Result<(),Error<T>>, export: unsafe extern "C" fn(*const T,usize,usize,usize,T,*mut T,usize,*mut T,usize,*mut RmOptimsmallErrorDetail)->i32) -> Check {
            let parts: Vec<_> = c.get("extra").split(';').collect();
            let m = parts[0].parse().unwrap(); let n: usize = parts[1].parse().unwrap(); let jac: Vec<T> = list(parts[2]); let cost = number(parts[3]);
            let cov = vec![0.0; (n*n).saturating_sub(c.variant("short_cov"))];
            let work = vec![0.0; (n*n+n).saturating_sub(c.variant("short_work"))];
            let mut cc = cov.clone(); let mut wc = work.clone();
            let result = method(&jac,m,n,cost,&mut cc,&mut wc);
            check(c.get("error"),&result,&["jac","jac_len","m","n","cost","cov","cov_len","work","work_len","detail"],|d| {
                let mut cov = cov.clone(); let mut work = work.clone(); let j = jac.clone();
                // SAFETY: all buffers are live, disjoint and of their stated lengths.
                let code = unsafe { export(j.as_ptr(),j.len(),m,n,cost,cov.as_mut_ptr(),cov.len(),work.as_mut_ptr(),work.len(),d) };
                same!(bits(&j),bits(&jac)); same!(bits(&cov),bits(&cc)); same!(bits(&work),bits(&wc)); Ok(code)
            })
        }
        fn gradient(c: &Case<'_>, method: impl FnOnce(&mut dyn FnMut(&[T])->T,&mut [T],&mut [T])->Result<u32,Error<T>>, export: unsafe extern "C" fn(RmOptimsmallFnN<T>,*mut c_void,*mut T,usize,*mut T,usize,*mut u32,*mut RmOptimsmallErrorDetail)->i32) -> Check {
            let mut p=c.problem(); let mut x:Vec<T>=list(c.get("x0")); if c.variant("empty_x")==1 { x.clear(); }
            let g=vec![0.0;x.len()-c.variant("short_g")]; let mut xc=x.clone(); let mut gc=g.clone();
            let result=method(&mut |v| p.f(v),&mut xc,&mut gc);
            check(c.get("error"),&result,&["f","ctx","x","x_len","g","g_len","out_evaluations","detail"],|d| {
                let mut x=x.clone(); let mut g=g.clone(); let mut count=99;
                // SAFETY: callback context and disjoint buffers remain live during the call.
                let code=unsafe { export(Some(f),context(&mut p),x.as_mut_ptr(),x.len(),g.as_mut_ptr(),g.len(),&raw mut count,d) };
                same!(count,result.as_ref().copied().unwrap_or(99)); same!(bits(&x),bits(&xc)); same!(bits(&g),bits(&gc)); Ok(code)
            })
        }
        fn jacobian(c: &Case<'_>, method: impl FnOnce(&mut dyn FnMut(&[T],&mut [T]),&mut [T],&[T],&mut [T],&mut [T])->Result<u32,Error<T>>, export: unsafe extern "C" fn(RmOptimsmallFnVec<T>,*mut c_void,*mut T,usize,*const T,usize,*mut T,usize,*mut T,usize,*mut u32,*mut RmOptimsmallErrorDetail)->i32) -> Check {
            let mut p=c.problem(); let x:Vec<T>=list(c.get("x0")); let m=p.m();
            let mut r0=vec![0.0;m]; p.residual(&x,&mut r0); if c.variant("empty_r0")==1 { r0.clear(); }
            let jac=vec![0.0;m*x.len()-c.variant("short_jac")]; let work=vec![0.0;m-c.variant("short_work")];
            let mut xc=x.clone(); let mut jc=jac.clone(); let mut wc=work.clone();
            let result=method(&mut |v,r| p.residual(v,r),&mut xc,&r0,&mut jc,&mut wc);
            check(c.get("error"),&result,&["f","ctx","x","x_len","r0","r0_len","jac","jac_len","work","work_len","out_evaluations","detail"],|d| {
                let mut x=x.clone(); let mut jac=jac.clone(); let mut work=work.clone(); let r=r0.clone(); let mut count=99;
                // SAFETY: all buffers and context are live, correctly sized and disjoint.
                let code=unsafe { export(Some(residual),context(&mut p),x.as_mut_ptr(),x.len(),r.as_ptr(),r.len(),jac.as_mut_ptr(),jac.len(),work.as_mut_ptr(),work.len(),&raw mut count,d) };
                same!(count,result.as_ref().copied().unwrap_or(99)); same!(bits(&x),bits(&xc)); same!(bits(&r),bits(&r0)); same!(bits(&jac),bits(&jc)); same!(bits(&work),bits(&wc)); Ok(code)
            })
        }
        unsafe extern "C" fn jac(x: *const T, n: usize, j: *mut T, len: usize, ctx: *mut c_void) {
            // SAFETY: replay passes a live Problem and the wrapper supplies readable x.
            let p = unsafe { *ctx.cast::<Problem>() };
            // SAFETY: x is readable for n elements for the duration of the callback.
            let x = unsafe { core::slice::from_raw_parts(x, n) };
            // SAFETY: j is disjoint writable storage for len elements.
            p.jacobian(x, unsafe { core::slice::from_raw_parts_mut(j, len) });
        }
        pub(super) fn slices(c: &Case<'_>) -> Check {
            let mut p = c.problem(); let o = c.options(); let co = options_values(&o);
            let name = c.get("function"); let m = c.get("extra").parse().unwrap_or(0);
            let mut x: Vec<T> = list(c.get("x0"));
            if c.variant("empty_x") == 1 { x.clear(); }
            let n = x.len();
            let len = match name {
                "nelder_mead" => core_api::nelder_mead_work_len(n),
                "powell" => core_api::powell_work_len(n),
                _ => core_api::lm_work_len(m,n),
            };
            let work = vec![0.0; len.saturating_sub(c.variant("short_work"))];
            let mut xc = x.clone(); let mut wc = work.clone();
            let result = match name {
                "nelder_mead" => core_api::nelder_mead(|v| p.f(v), &mut xc, &o, &mut wc),
                "powell" => core_api::powell(|v| p.f(v), &mut xc, &o, &mut wc),
                "levenberg_marquardt" => core_api::levenberg_marquardt(|v,r| p.residual(v,r), |v,j| p.jacobian(v,j), &mut xc, m, &o, &mut wc),
                _ => core_api::levenberg_marquardt_fd(|v,r| p.residual(v,r), &mut xc, m, &o, &mut wc),
            };
            let inputs: &[&str] = match name {
                "nelder_mead" | "powell" => &["f","ctx","x","x_len","options","work","work_len","out","detail"],
                "levenberg_marquardt" => &["residual","jacobian","ctx","x","x_len","m","options","work","work_len","out","detail"],
                _ => &["residual","ctx","x","x_len","m","options","work","work_len","out","detail"],
            };
            let marker = RmOptimsmallMinimum { value:-9.0,iterations:99,evaluations:98,jacobians:97,stop:-1 };
            check(c.get("error"), &result, inputs, |d| {
                let mut x = x.clone(); let mut work = work.clone(); let mut out = marker;
                let ctx = context(&mut p);
                let code = match name {
                    // SAFETY: callback, context, options and disjoint buffers live through the call; d is optional.
                    "nelder_mead" => unsafe { $nd(Some(f),ctx,x.as_mut_ptr(),n,&raw const co,work.as_mut_ptr(),work.len(),&raw mut out,d) },
                    // SAFETY: callback, context, options and disjoint buffers live through the call; d is optional.
                    "powell" => unsafe { $pow(Some(f),ctx,x.as_mut_ptr(),n,&raw const co,work.as_mut_ptr(),work.len(),&raw mut out,d) },
                    // SAFETY: callbacks, context, options and disjoint buffers live through the call; d is optional.
                    "levenberg_marquardt" => unsafe { $lm(Some(residual),Some(jac),ctx,x.as_mut_ptr(),n,m,&raw const co,work.as_mut_ptr(),work.len(),&raw mut out,d) },
                    // SAFETY: callback, context, options and disjoint buffers live through the call; d is optional.
                    _ => unsafe { $fd(Some(residual),ctx,x.as_mut_ptr(),n,m,&raw const co,work.as_mut_ptr(),work.len(),&raw mut out,d) },
                };
                let want = match &result {
                    Ok(v) => minimum_of(v),
                    Err(e) => if let Some((_,value,iterations,evaluations)) = limit_of(e) {
                        RmOptimsmallMinimum { value,iterations,evaluations,jacobians:u32::MAX,stop:4 }
                    } else { marker },
                };
                same!(out.value.to_bits(),want.value.to_bits());
                same!((out.iterations,out.evaluations,out.jacobians,out.stop),(want.iterations,want.evaluations,want.jacobians,want.stop));
                same!(bits(&x),bits(&xc)); same!(bits(&work),bits(&wc)); Ok(code)
            })
        }
        pub(super) fn run(c: &Case<'_>) -> Check { match c.get("function") { $($name => invoke!($handler,c,$method,$c),)+ _ => Err("unknown function".into()) } }
    }
    };
}
macro_rules! precisions {
    ($(($handler:ident,$name:literal,$method:path,$double:ident,$single:ident)),+) => {
        const FUNCTIONS: &[&str] = &[$($name),+];
        precision!(double,f64,u64,rm_optimsmall_cholesky_factor,rm_optimsmall_nelder_mead,rm_optimsmall_powell,rm_optimsmall_levenberg_marquardt,rm_optimsmall_levenberg_marquardt_fd,$(($handler,$name,$method,$double)),+);
        precision!(single,f32,u32,rm_optimsmall_cholesky_factor_f32,rm_optimsmall_nelder_mead_f32,rm_optimsmall_powell_f32,rm_optimsmall_levenberg_marquardt_f32,rm_optimsmall_levenberg_marquardt_fd_f32,$(($handler,$name,$method,$single)),+);
    };
}
table!(precisions);
fn replay(
    text: &str,
    name: &str,
    expected: (usize, usize, usize),
    included: &[&str],
    run: impl Fn(&Case<'_>) -> Check,
) {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let mut seen = BTreeSet::new();
    let mut functions = BTreeSet::new();
    let mut failures = Vec::new();
    let (mut rows, mut errors) = (0, 0);
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), columns.len());
        let c = Case {
            fields: columns.iter().copied().zip(fields).collect(),
        };
        if !included.contains(&c.get("function")) {
            continue;
        }
        rows += 1;
        errors += usize::from(c.get("error") != "-");
        let key: Vec<_> = [
            "function",
            "problem",
            "variant",
            "a",
            "b",
            "x0",
            "xtol",
            "ftol",
            "max_evals",
            "extra",
        ]
        .map(|k| c.get(k))
        .into();
        if !seen.insert(key) {
            continue;
        }
        functions.insert(c.get("function"));
        if let Err(e) = run(&c) {
            failures.push(format!(
                "{name} {} {} {}: {e}",
                c.get("function"),
                c.get("problem"),
                c.get("variant")
            ));
        }
    }
    println!(
        "{name}: {rows} rows, {} cases, {errors} error rows",
        seen.len()
    );
    assert_eq!((rows, seen.len(), errors), expected);
    assert_eq!(functions.len(), included.len());
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
#[test]
fn replay_f64() {
    replay(
        include_str!("../../tests/fixtures/cases.tsv"),
        "cases.tsv",
        (295, 112, 36),
        FUNCTIONS,
        double::run,
    );
}
#[test]
fn replay_f32() {
    replay(
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        "cases_f32.tsv",
        (267, 98, 36),
        FUNCTIONS,
        single::run,
    );
}
#[test]
fn problems_are_used() {
    assert!(Problem::Parabola.is_scalar());
    let p = Problem::RosenLs;
    assert_eq!(p.m(), 2);
    let mut j = [0.0; 4];
    p.jacobian(&[1.0_f64, 1.0], &mut j);
    assert!(j.iter().all(|v| v.is_finite()));
}

const SLICE_FUNCTIONS: &[&str] = &[
    "nelder_mead",
    "powell",
    "levenberg_marquardt",
    "levenberg_marquardt_fd",
];
#[test]
fn replay_slices_f64() {
    replay(
        include_str!("../../tests/fixtures/cases.tsv"),
        "cases.tsv",
        (148, 60, 24),
        SLICE_FUNCTIONS,
        double::slices,
    );
}
#[test]
fn replay_slices_f32() {
    replay(
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        "cases_f32.tsv",
        (100, 46, 24),
        SLICE_FUNCTIONS,
        single::slices,
    );
}

/// Oracle replay of the C extension exports (weighted, robust, bounded) on generated data.
mod extensions {
    use super::*;
    use core::ffi::CStr;

    #[derive(Clone, Copy)]
    struct Ctx {
        problem: Option<Problem>,
        model: u8,
        outliers: bool,
    }
    fn model<T: Float>(kind: u8, x: &[T], t: T) -> (T, [T; 2]) {
        match kind {
            1 => (x[0] + x[1] * t, [T::ONE, t]),
            2 => {
                let e = (x[1] * t).exp();
                (x[0] * e, [e, x[0] * t * e])
            }
            _ => {
                let d = t - x[1];
                let e = (-d * d).exp();
                (x[0] * e, [e, T::TWO * x[0] * d * e])
            }
        }
    }
    fn kind_of(name: &str) -> u8 {
        match name {
            "line" => 1,
            "decay" => 2,
            _ => 3,
        }
    }
    fn residual_of<T: Float>(c: Ctx, x: &[T], r: &mut [T]) {
        if let Some(p) = c.problem {
            p.residual(x, r);
            if c.outliers {
                r[1] = r[1] - T::TWO;
                let k = r.len() - 2;
                r[k] = r[k] + T::TWO;
            }
            return;
        }
        let truth = if c.model == 1 {
            [1.0, 2.0]
        } else if c.model == 2 {
            [2.0, -0.5]
        } else {
            [2.0, 1.0]
        };
        let truth = [T::from_f64(truth[0]), T::from_f64(truth[1])];
        for (i, v) in r.iter_mut().enumerate() {
            let t = T::from_len(i) * T::HALF;
            let noise = (T::from_len(i % 3) - T::ONE) / T::from_f64(16.0);
            *v = model(c.model, x, t).0 - (model(c.model, &truth, t).0 + noise);
        }
    }
    fn jacobian_of<T: Float>(c: Ctx, x: &[T], j: &mut [T]) {
        if let Some(p) = c.problem {
            p.jacobian(x, j);
            return;
        }
        for (i, row) in j.chunks_exact_mut(2).enumerate() {
            row.copy_from_slice(&model(c.model, x, T::from_len(i) * T::HALF).1);
        }
    }
    fn rows(name: &str, text: &'static str) -> Vec<BTreeMap<&'static str, &'static str>> {
        let _ = name;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let head: Vec<_> = lines.next().unwrap().split('\t').collect();
        lines
            .map(|l| head.iter().copied().zip(l.split('\t')).collect())
            .collect()
    }
    fn within<T: Float>(label: &str, actual: T, r: &BTreeMap<&str, &str>) -> Check {
        let n = |k: &str| r[k].parse::<f64>().unwrap();
        let (a, o, bound) = (actual.to_f64(), n("o"), n("scale") * n("k"));
        if (a - o).abs() > bound {
            return Err(format!("{label}: {a} vs oracle {o}, bound {bound}"));
        }
        if r.contains_key("x") {
            let cross = n("x");
            if (a - cross).abs() > bound + (cross - o).abs() {
                return Err(format!("{label}: {a} vs route X {cross}"));
            }
        }
        Ok(())
    }
    fn error_field(d: &RmOptimsmallErrorDetail) -> String {
        // SAFETY: the export writes a nul-terminated field name into the fixed array.
        unsafe { CStr::from_ptr(d.field.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    }
    fn zero_detail() -> RmOptimsmallErrorDetail {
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
    fn tolerance<T: Float>(r: &BTreeMap<&str, &str>, o: &mut Options<T>) {
        if let Some(t) = r.get("xtol").filter(|t| **t != "-") {
            o.xtol_abs = T::from_f64(t.parse().unwrap());
            o.xtol_rel = o.xtol_abs;
        }
        if let Some(t) = r.get("ftol").filter(|t| **t != "-" && **t != "0") {
            o.ftol_abs = T::from_f64(t.parse().unwrap());
            o.ftol_rel = o.ftol_abs;
        }
    }
    fn evals_ok(r: &BTreeMap<&str, &str>, got: u32) -> Check {
        let e: u32 = r["evals"].parse().unwrap();
        if got > (2 * e).max(e + 30) {
            Err(format!("evaluations {got} for mirror {e}"))
        } else {
            Ok(())
        }
    }
    fn expect_invalid(code: i32, d: &RmOptimsmallErrorDetail, field: &str, label: &str) -> Check {
        same!(code & 255, 1);
        same!(rm_optimsmall_error_kind(code), 1);
        same!(d.code, code);
        if error_field(d) != field {
            return Err(format!("{label}: field {} not {field}", error_field(d)));
        }
        Ok(())
    }
    macro_rules! precision {
        ($m:ident, $t:ty, $suffix:literal, $weighted:ident, $robust:ident, $nm:ident, $pw:ident, $rwl:path) => {
            mod $m {
                use super::*;
                type T = $t;
                unsafe extern "C" fn fnn(x: *const T, n: usize, ctx: *mut c_void) -> T {
                    // SAFETY: replay passes a live Ctx and the wrapper a readable slice.
                    let (c, x) = unsafe { (*ctx.cast::<Ctx>(), core::slice::from_raw_parts(x, n)) };
                    c.problem.unwrap().f(x)
                }
                unsafe extern "C" fn res(
                    x: *const T,
                    n: usize,
                    r: *mut T,
                    m: usize,
                    ctx: *mut c_void,
                ) {
                    // SAFETY: replay passes a live Ctx; x is readable and r writable for the stated lengths.
                    let (c, x, r) = unsafe {
                        (
                            *ctx.cast::<Ctx>(),
                            core::slice::from_raw_parts(x, n),
                            core::slice::from_raw_parts_mut(r, m),
                        )
                    };
                    residual_of(c, x, r);
                }
                unsafe extern "C" fn jac(
                    x: *const T,
                    n: usize,
                    j: *mut T,
                    len: usize,
                    ctx: *mut c_void,
                ) {
                    // SAFETY: replay passes a live Ctx; x is readable and j writable for the stated lengths.
                    let (c, x, j) = unsafe {
                        (
                            *ctx.cast::<Ctx>(),
                            core::slice::from_raw_parts(x, n),
                            core::slice::from_raw_parts_mut(j, len),
                        )
                    };
                    jacobian_of(c, x, j);
                }
                fn list(s: &str) -> Vec<T> {
                    if s == "-" || s.is_empty() {
                        Vec::new()
                    } else {
                        s.split(',')
                            .map(|v| T::from_f64(v.parse().unwrap()))
                            .collect()
                    }
                }
                fn minimum() -> RmOptimsmallMinimum<T> {
                    RmOptimsmallMinimum {
                        value: -9.0,
                        iterations: 99,
                        evaluations: 98,
                        jacobians: 97,
                        stop: -1,
                    }
                }
                pub(super) fn bounded(file: &'static str, power: bool) -> Check {
                    let (mut fits, mut errors) = (0, 0);
                    for r in rows(file, super::data(file, $suffix != "")) {
                        let label = format!("{file} {} {}", r["problem"], r["variant"]);
                        let c = Ctx {
                            problem: Problem::parse(r["problem"]),
                            model: 0,
                            outliers: false,
                        };
                        let (mut x, lo, hi) = (list(r["x0"]), list(r["lower"]), list(r["upper"]));
                        let mut o = Options::<T>::default();
                        tolerance(&r, &mut o);
                        let co = options_values(&o);
                        let mut w = vec![
                            0.0;
                            if power {
                                core_api::powell_work_len(x.len())
                            } else {
                                core_api::nelder_mead_work_len(x.len())
                            }
                        ];
                        let mut ctx = c;
                        let mut out = minimum();
                        let mut d = zero_detail();
                        // SAFETY: callback, context, buffers and options are live and disjoint for the call.
                        let code = unsafe {
                            let f = if power { $pw } else { $nm };
                            f(
                                Some(fnn),
                                core::ptr::from_mut(&mut ctx).cast(),
                                x.as_mut_ptr(),
                                x.len(),
                                lo.as_ptr(),
                                lo.len(),
                                hi.as_ptr(),
                                hi.len(),
                                &raw const co,
                                w.as_mut_ptr(),
                                w.len(),
                                &raw mut out,
                                &raw mut d,
                            )
                        };
                        if r["error"] != "-" {
                            let field = r["error"]
                                .strip_prefix("InvalidInput:")
                                .ok_or("error kind")?;
                            expect_invalid(code, &d, field, &label)?;
                            errors += 1;
                            continue;
                        }
                        same!(code, 0);
                        evals_ok(&r, out.evaluations)?;
                        if r["variant"] == "evaluations" {
                            continue;
                        }
                        let y = if r["variant"] == "f" {
                            out.value
                        } else {
                            x[r["index"].parse::<usize>().unwrap()]
                        };
                        within(&label, y, &r)?;
                        fits += 1;
                    }
                    if fits == 0 || errors == 0 {
                        return Err(format!("{file}: {fits} fits, {errors} errors"));
                    }
                    Ok(())
                }
                pub(super) fn weighted() -> Check {
                    let (mut fits, mut errors) = (0, 0);
                    for r in rows("lm_weighted", super::data("lm_weighted", $suffix != "")) {
                        let label = format!("weighted {} {}", r["problem"], r["variant"]);
                        let mut ctx = Ctx {
                            problem: None,
                            model: kind_of(r["problem"]),
                            outliers: false,
                        };
                        let (mut x, wt) = (list(r["x0"]), list(r["weights"]));
                        let mut o = Options::<T>::default();
                        tolerance(&r, &mut o);
                        let co = options_values(&o);
                        let mut w = vec![0.0; core_api::lm_work_len(6, x.len())];
                        let (mut out, mut d) = (minimum(), zero_detail());
                        // SAFETY: callbacks, context, buffers and options are live and disjoint for the call.
                        let code = unsafe {
                            $weighted(
                                Some(res),
                                Some(jac),
                                core::ptr::from_mut(&mut ctx).cast(),
                                wt.as_ptr(),
                                wt.len(),
                                x.as_mut_ptr(),
                                x.len(),
                                6,
                                &raw const co,
                                w.as_mut_ptr(),
                                w.len(),
                                &raw mut out,
                                &raw mut d,
                            )
                        };
                        if r["error"] != "-" {
                            expect_invalid(code, &d, "weights", &label)?;
                            errors += 1;
                            continue;
                        }
                        same!(code, 0);
                        evals_ok(&r, out.evaluations)?;
                        if r["variant"] == "evaluations" {
                            continue;
                        }
                        let i: usize = r["index"].parse().unwrap();
                        within(&label, if i == 2 { out.value } else { x[i] }, &r)?;
                        fits += 1;
                    }
                    if fits == 0 || errors == 0 {
                        return Err(format!("weighted: {fits} fits, {errors} errors"));
                    }
                    Ok(())
                }
                pub(super) fn robust() -> Check {
                    let (mut fits, mut errors) = (0, 0);
                    for r in rows("lm_robust", super::data("lm_robust", $suffix != "")) {
                        let Some(p) = Problem::parse(r["problem"]) else {
                            continue;
                        };
                        let label =
                            format!("robust {} {} {}", r["loss"], r["problem"], r["outliers"]);
                        let mut ctx = Ctx {
                            problem: Some(p),
                            model: 0,
                            outliers: r["outliers"] == "2",
                        };
                        let mut x: Vec<T> = match r["problem"] {
                            "exp_fit" => vec![1.0, -0.1],
                            "quad_fit" => vec![1.0, 0.5, 0.25],
                            _ => vec![0.0, 0.0, 1.0],
                        };
                        let loss = ["linear", "soft_l1", "huber", "cauchy", "arctan"]
                            .iter()
                            .position(|l| *l == r["loss"])
                            .unwrap();
                        let mut o = Options::<T>::default();
                        o.xtol_rel =
                            T::from_f64(if T::MANTISSA_DIGITS == 53 { 1e-9 } else { 1e-4 });
                        (o.xtol_abs, o.ftol_rel) = (o.xtol_rel, o.xtol_rel);
                        let co = options_values(&o);
                        let mut w = vec![0.0; $rwl(p.m(), x.len())];
                        let (mut out, mut d) = (minimum(), zero_detail());
                        let scale = T::from_f64(r["f_scale"].parse().unwrap());
                        // SAFETY: callbacks, context, buffers and options are live and disjoint for the call.
                        let code = unsafe {
                            $robust(
                                Some(res),
                                Some(jac),
                                core::ptr::from_mut(&mut ctx).cast(),
                                u32::try_from(loss).unwrap(),
                                scale,
                                x.as_mut_ptr(),
                                x.len(),
                                p.m(),
                                &raw const co,
                                w.as_mut_ptr(),
                                w.len(),
                                &raw mut out,
                                &raw mut d,
                            )
                        };
                        if r["error"] != "-" {
                            expect_invalid(code, &d, "f_scale", &label)?;
                            errors += 1;
                            continue;
                        }
                        same!(code, 0);
                        evals_ok(&r, out.evaluations)?;
                        let i: usize = r["i"].parse().unwrap();
                        within(&label, if i == x.len() { out.value } else { x[i] }, &r)?;
                        fits += 1;
                    }
                    if fits == 0 || errors == 0 {
                        return Err(format!("robust: {fits} fits, {errors} errors"));
                    }
                    Ok(())
                }
            }
        };
    }
    precision!(
        double,
        f64,
        "",
        rm_optimsmall_levenberg_marquardt_weighted,
        rm_optimsmall_levenberg_marquardt_robust,
        rm_optimsmall_nelder_mead_bounded,
        rm_optimsmall_powell_bounded,
        core_api::lm::lm_robust_work_len
    );
    precision!(
        single,
        f32,
        "_f32",
        rm_optimsmall_levenberg_marquardt_weighted_f32,
        rm_optimsmall_levenberg_marquardt_robust_f32,
        rm_optimsmall_nelder_mead_bounded_f32,
        rm_optimsmall_powell_bounded_f32,
        core_api::lm::lm_robust_work_len
    );
    fn data(name: &str, single: bool) -> &'static str {
        macro_rules! pick { ($($n:literal),*) => { match (name, single) {
            $(($n, false) => include_str!(concat!("../../tests/data/", $n, ".tsv")),
              ($n, true) => include_str!(concat!("../../tests/data/", $n, "_f32.tsv")),)*
            _ => "",
        } }; }
        pick!("lm_weighted", "lm_robust", "nm_bounded", "powell_bounded")
    }
    fn done(r: Check) {
        assert!(r.is_ok(), "{}", r.unwrap_err());
    }
    #[test]
    fn extension_fits_meet_oracle_f64() {
        done(double::weighted());
        done(double::robust());
        done(double::bounded("nm_bounded", false));
        done(double::bounded("powell_bounded", true));
    }
    #[test]
    fn extension_fits_meet_oracle_f32() {
        done(single::weighted());
        done(single::robust());
        done(single::bounded("nm_bounded", false));
        done(single::bounded("powell_bounded", true));
    }
}
