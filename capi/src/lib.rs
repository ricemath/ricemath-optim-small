#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    macro_rules! precision {
        ($test:ident, $t:ty, $default:ident, $golden:ident, $brent:ident, $bracket:ident) => {
            #[test]
            fn $test() {
                unsafe extern "C" fn parabola(x: $t, _: *mut c_void) -> $t { (x - 2.0) * (x - 2.0) + 1.0 }
                unsafe extern "C" fn nan_fn(_: $t, _: *mut c_void) -> $t { <$t>::NAN }
                unsafe extern "C" fn counted(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: the test passes a unique live u32 counter.
                    unsafe { *ctx.cast::<u32>() += 1; }
                    (x - 2.0) * (x - 2.0) + 1.0
                }
                let mut o = options_values(&Options::<$t>::default());
                // SAFETY: o is a writable options object.
                assert_eq!(unsafe { $default(&raw mut o) }, 0);
                assert_eq!(o, options_values(&Options::<$t>::default()));
                assert_eq!(options_values(&options_of(&o)), o);
                // SAFETY: null is explicitly handled before accessing out.
                assert_eq!(unsafe { $default(ptr::null_mut()) }, 261);
                let marker = RmOptimsmallScalar { x: -9.0, value: -8.0, lo: -7.0, hi: -6.0, iterations: 9, evaluations: 8, stop: -1 };
                let mut out = marker;
                let mut detail = detail_of::<$t>(None);
                for (export, core) in [($golden as unsafe extern "C" fn(_,_,_,_,_,_,_) -> _, ricemath_optim_small::golden::golden as fn(_,_,_,_) -> _), ($brent, ricemath_optim_small::brent::brent_min)] {
                    let mut count = 0_u32;
                    let ctx = (&raw mut count).cast();
                    let expected = scalar_of(&core(|x: $t| (x - 2.0) * (x - 2.0) + 1.0, 0.0, 5.0, &options_of(&o)).unwrap_or_else(|e| unreachable_error(e)));
                    // SAFETY: all objects live through the call; counted receives the counter.
                    assert_eq!(unsafe { export(Some(counted), ctx, 0.0, 5.0, &raw const o, &raw mut out, &raw mut detail) }, 0);
                    assert_eq!((out.x.to_bits(), out.value.to_bits(), out.lo.to_bits(), out.hi.to_bits(), out.iterations, out.evaluations, out.stop), (expected.x.to_bits(), expected.value.to_bits(), expected.lo.to_bits(), expected.hi.to_bits(), expected.iterations, expected.evaluations, expected.stop));
                    assert_eq!(count, out.evaluations);
                    assert!(detail.x.is_nan() && detail.value.is_nan());
                    assert_eq!((detail.iterations, detail.evaluations, detail.column), (0,0,u64::MAX));
                    for (a,b,negative,status) in [(<$t>::NAN,5.0,false,769), (1.0,1.0,false,1025), (0.0,5.0,true,1281), (0.0,5.0,false,3)] {
                        let mut bad = o;
                        if negative { bad.xtol_abs = -1.0; } else if status == 3 { bad.max_evals = 3; }
                        let error = core(|x: $t| (x - 2.0) * (x - 2.0) + 1.0, a,b,&options_of(&bad)).err();
                        out = marker;
                        // SAFETY: pointers name live objects and parabola does not use ctx.
                        assert_eq!(unsafe { export(Some(parabola), ptr::null_mut(), a,b,&raw const bad,&raw mut out,&raw mut detail) }, status);
                        assert_eq!(out, marker);
                        let expected = detail_of(error.as_ref());
                        assert_eq!((detail.x.to_bits(),detail.value.to_bits(),detail.iterations,detail.evaluations,detail.column),(expected.x.to_bits(),expected.value.to_bits(),expected.iterations,expected.evaluations,expected.column));
                    }
                    for (f,options,output,status) in [(None,&raw const o,&raw mut out,261),(Some(parabola),ptr::null(),&raw mut out,1285),(Some(parabola),&raw const o,ptr::null_mut(),1541)] {
                        out = marker;
                        // SAFETY: null pointers are rejected; other pointers are live.
                        assert_eq!(unsafe { export(f,ptr::null_mut(),0.0,5.0,options,output,&raw mut detail) }, status);
                        assert_eq!(out,marker);
                        assert!(detail.x.is_nan() && detail.value.is_nan());
                        assert_eq!((detail.iterations,detail.evaluations,detail.column),(0,0,u64::MAX));
                    }
                    // SAFETY: null ctx and detail are optional; other arguments are valid.
                    assert_eq!(unsafe { export(Some(parabola),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,ptr::null_mut()) },0);
                }
                let error = ricemath_optim_small::golden::golden(|_: $t| <$t>::NAN,0.0,5.0,&options_of(&o)).err();
                out = marker;
                // SAFETY: the callback and all required pointers are valid.
                assert_eq!(unsafe { $golden(Some(nan_fn),ptr::null_mut(),0.0,5.0,&raw const o,&raw mut out,&raw mut detail) },2);
                assert_eq!(out,marker);
                assert_eq!(detail.evaluations,detail_of(error.as_ref()).evaluations);
                let expected = bracket_of(&ricemath_optim_small::bracket::bracket_min(|x: $t| (x-2.0)*(x-2.0)+1.0,0.0,1.0,&options_of(&o)).unwrap_or_else(|e| unreachable_error(e)));
                let mut bracket = expected;
                let mut count = 0_u32;
                // SAFETY: pointers are live and counted receives a unique counter.
                assert_eq!(unsafe { $bracket(Some(counted),(&raw mut count).cast(),0.0,1.0,&raw const o,&raw mut bracket,&raw mut detail) },0);
                assert_eq!((bracket.a.to_bits(),bracket.b.to_bits(),bracket.c.to_bits(),bracket.fa.to_bits(),bracket.fb.to_bits(),bracket.fc.to_bits(),bracket.evaluations),(expected.a.to_bits(),expected.b.to_bits(),expected.c.to_bits(),expected.fa.to_bits(),expected.fb.to_bits(),expected.fc.to_bits(),expected.evaluations));
                assert_eq!(count, bracket.evaluations);
                assert!(detail.x.is_nan() && detail.value.is_nan());
                assert_eq!((detail.iterations,detail.evaluations,detail.column),(0,0,u64::MAX));
                let e = Error::<$t>::NotPositiveDefinite { column: 1 };
                assert_eq!(error_code(&e,&[]),4);
                assert_eq!(detail_of(Some(&e)).column,1);
            }
        };
    }
    fn unreachable_error<T: core::fmt::Debug>(e: Error<T>) -> ! { assert!(false, "unexpected error: {e:?}"); loop { core::hint::spin_loop(); } }
    precision!(double, f64, rm_optimsmall_options_default, rm_optimsmall_golden, rm_optimsmall_brent_min, rm_optimsmall_bracket_min);
    precision!(single, f32, rm_optimsmall_options_default_f32, rm_optimsmall_golden_f32, rm_optimsmall_brent_min_f32, rm_optimsmall_bracket_min_f32);
    #[test]
    fn names_and_stops() {
        for (s,c) in [(Stop::Tolerance,0),(Stop::Gradient,1),(Stop::SmallStep,2),(Stop::NoProgress,3)] { assert_eq!(stop_code(s),c); }
        assert_eq!(rm_optimsmall_error_kind(1281),1);
        for (code,name) in [(0,c"ok"),(1,c"invalid_input"),(2,c"non_finite_value"),(3,c"iteration_limit"),(4,c"not_positive_definite"),(5,c"null_pointer"),(6,c"panic"),(7,c"unknown_error"),(99,c"unknown")] {
            // SAFETY: the function returns a static terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_optimsmall_error_kind_name(code)) }, name);
        }
        // SAFETY: the function returns a static terminated version string.
        assert_eq!(unsafe { CStr::from_ptr(rm_optimsmall_version()) }.to_bytes(),ricemath_optim_small::VERSION.as_bytes());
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
