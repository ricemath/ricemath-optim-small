//! Concurrent fixture replay with caller-owned contexts, outputs and error details.
#![cfg(test)]
#[path = "../../tests/common/problems.rs"]
mod problems;
use core::ffi::c_void;
use problems::Problem;
use ricemath_optim_small::Options;
use ricemath_optim_small_capi::*;
use std::collections::{BTreeMap, BTreeSet};

struct Case<'a> {
    fields: BTreeMap<&'a str, &'a str>,
}
impl<'a> Case<'a> {
    fn get(&self, name: &str) -> &'a str {
        self.fields[name]
    }
    fn num(&self, name: &str) -> f64 {
        number(self.get(name))
    }
    fn options(&self) -> RmOptimsmallOptions<f64> {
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
        options_values(&o)
    }
}
fn number(s: &str) -> f64 {
    if s == "-" {
        f64::NAN
    } else {
        s.parse().unwrap()
    }
}
fn cases() -> Vec<Case<'static>> {
    let mut lines = include_str!("../../tests/fixtures/cases.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let mut seen = BTreeSet::new();
    lines
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), columns.len());
            let c = Case {
                fields: columns.iter().copied().zip(fields).collect(),
            };
            if !["brent_min", "nelder_mead", "levenberg_marquardt_fd"].contains(&c.get("function"))
            {
                return None;
            }
            let key = [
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
            .map(|k| c.get(k));
            seen.insert(key).then_some(c)
        })
        .collect()
}
struct Context {
    problem: Problem,
    calls: u64,
}
unsafe extern "C" fn f1(x: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: each synchronous export receives its own live, exclusive Context.
    let ctx = unsafe { &mut *ctx.cast::<Context>() };
    ctx.calls += 1;
    ctx.problem.f1(x)
}
unsafe extern "C" fn f(x: *const f64, n: usize, ctx: *mut c_void) -> f64 {
    // SAFETY: each synchronous export receives its own live, exclusive Context.
    let ctx = unsafe { &mut *ctx.cast::<Context>() };
    ctx.calls += 1;
    // SAFETY: the wrapper supplies a readable slice of n elements.
    ctx.problem.f(unsafe { core::slice::from_raw_parts(x, n) })
}
unsafe extern "C" fn residual(x: *const f64, n: usize, r: *mut f64, m: usize, ctx: *mut c_void) {
    // SAFETY: each synchronous export receives its own live, exclusive Context.
    let ctx = unsafe { &mut *ctx.cast::<Context>() };
    ctx.calls += 1;
    // SAFETY: the wrapper supplies a readable slice of n elements.
    let x = unsafe { core::slice::from_raw_parts(x, n) };
    // SAFETY: the wrapper supplies disjoint writable residual storage of m elements.
    ctx.problem
        .residual(x, unsafe { core::slice::from_raw_parts_mut(r, m) });
}
#[derive(Debug, PartialEq)]
struct Snapshot {
    code: i32,
    values: Vec<u64>,
    counts: (u32, u32, u32, i32),
    detail: RmOptimsmallErrorDetail,
    detail_bits: [u64; 2],
    x: Vec<u64>,
    calls: u64,
}
type Call = (i32, Vec<u64>, (u32, u32, u32, i32), Vec<u64>);
fn scalar(
    c: &Case<'_>,
    ptr: *mut c_void,
    o: *const RmOptimsmallOptions<f64>,
    detail: *mut RmOptimsmallErrorDetail,
) -> Call {
    let mut out = RmOptimsmallScalar {
        x: -9.0,
        value: -8.0,
        lo: -7.0,
        hi: -6.0,
        iterations: 99,
        evaluations: 98,
        stop: -1,
    };
    // SAFETY: context, options, output and detail are live and disjoint during this synchronous call.
    let code = unsafe {
        rm_optimsmall_brent_min(
            Some(f1),
            ptr,
            c.num("a"),
            c.num("b"),
            o,
            &raw mut out,
            detail,
        )
    };
    (
        code,
        vec![
            out.x.to_bits(),
            out.value.to_bits(),
            out.lo.to_bits(),
            out.hi.to_bits(),
        ],
        (out.iterations, out.evaluations, 0, out.stop),
        Vec::new(),
    )
}
fn vector(
    c: &Case<'_>,
    ptr: *mut c_void,
    o: *const RmOptimsmallOptions<f64>,
    detail: *mut RmOptimsmallErrorDetail,
) -> Call {
    let mut x: Vec<_> = c.get("x0").split(',').map(number).collect();
    if c.get("variant") == "empty_x" {
        x.clear();
    }
    let n = x.len();
    let m = c.get("extra").parse().unwrap_or(0);
    let len = if c.get("function") == "nelder_mead" {
        rm_optimsmall_nelder_mead_work_len(n)
    } else {
        rm_optimsmall_lm_work_len(m, n)
    };
    let mut work = vec![0.0; len.saturating_sub(usize::from(c.get("variant") == "short_work"))];
    let mut out = RmOptimsmallMinimum {
        value: -9.0,
        iterations: 99,
        evaluations: 98,
        jacobians: 97,
        stop: -1,
    };
    let code = if c.get("function") == "nelder_mead" {
        // SAFETY: context and disjoint buffers are live for the stated lengths.
        unsafe {
            rm_optimsmall_nelder_mead(
                Some(f),
                ptr,
                x.as_mut_ptr(),
                n,
                o,
                work.as_mut_ptr(),
                work.len(),
                &raw mut out,
                detail,
            )
        }
    } else {
        // SAFETY: context and disjoint buffers are live for the stated lengths.
        unsafe {
            rm_optimsmall_levenberg_marquardt_fd(
                Some(residual),
                ptr,
                x.as_mut_ptr(),
                n,
                m,
                o,
                work.as_mut_ptr(),
                work.len(),
                &raw mut out,
                detail,
            )
        }
    };
    (
        code,
        vec![out.value.to_bits()],
        (out.iterations, out.evaluations, out.jacobians, out.stop),
        x.iter().map(|v| v.to_bits()).collect(),
    )
}
fn run(c: &Case<'_>) -> Snapshot {
    let mut ctx = Context {
        problem: Problem::parse(c.get("problem")).unwrap(),
        calls: 0,
    };
    let ptr = core::ptr::from_mut(&mut ctx).cast();
    let o = c.options();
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
    let invoke = if c.get("function") == "brent_min" {
        scalar
    } else {
        vector
    };
    let (code, values, counts, x) = invoke(c, ptr, &raw const o, &raw mut detail);
    let expected = match rm_optimsmall_error_kind(code) {
        0 | 3 => u64::from(counts.1),
        2 => detail.found,
        kind => {
            assert_eq!(kind, 1);
            0
        }
    };
    assert_eq!(
        ctx.calls,
        expected,
        "{} {} {}",
        c.get("function"),
        c.get("problem"),
        c.get("variant")
    );
    Snapshot {
        code,
        values,
        counts,
        detail,
        detail_bits: [
            detail.expected_value.to_bits(),
            detail.found_value.to_bits(),
        ],
        x,
        calls: ctx.calls,
    }
}
#[test]
fn concurrent_replay() {
    let cases = cases();
    for function in ["brent_min", "nelder_mead", "levenberg_marquardt_fd"] {
        assert!(cases.iter().any(|c| c.get("function") == function));
    }
    for variant in ["few_evals", "short_work", "nan_x"] {
        assert!(cases.iter().any(|c| c.get("variant") == variant));
    }
    let expected: Vec<_> = cases.iter().map(run).collect();
    std::thread::scope(|scope| {
        for start in 0..4 {
            let cases = &cases;
            let expected = &expected;
            scope.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..cases.len() {
                        let i = (start + offset) % cases.len();
                        let c = &cases[i];
                        assert_eq!(
                            run(c),
                            expected[i],
                            "{} {} {}",
                            c.get("function"),
                            c.get("problem"),
                            c.get("variant")
                        );
                    }
                }
            });
        }
    });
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
