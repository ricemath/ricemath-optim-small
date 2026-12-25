//! BFGS and L-BFGS through the C boundary: the reference minimizers of `tests/data/bfgs.tsv`, one invalid input.
#![cfg(test)]
use core::ffi::c_void;
use ricemath_optim_small_capi::*;

const DATA: &str = include_str!("../../tests/data/bfgs.tsv");

fn num(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

/// Quadratic of the generator: `A_ii = 10 + i`, `A_ij = 1/(1 + |i - j|)`, `b_i = (-1)^i (i + 1)/3`.
unsafe extern "C" fn quad(x: *const f64, n: usize, g: *mut f64, _ctx: *mut c_void) -> f64 {
    // SAFETY: the export passes n readable values in x.
    let v = unsafe { core::slice::from_raw_parts(x, n) };
    // SAFETY: the export passes n writable values in g.
    let g = unsafe { core::slice::from_raw_parts_mut(g, n) };
    let mut value = 0.0;
    for i in 0..n {
        let mut ax = 0.0;
        for (j, vj) in v.iter().enumerate() {
            let a = if i == j {
                10.0 + num(i)
            } else {
                1.0 / (1.0 + num(i.abs_diff(j)))
            };
            ax += a * vj;
        }
        let b = (if i % 2 == 0 { 1.0 } else { -1.0 }) * (num(i) + 1.0) / 3.0;
        g[i] = ax - b;
        value += v[i] * (0.5 * ax - b);
    }
    value
}

/// Value only, for `bfgs_fd`.
unsafe extern "C" fn quad_value(x: *const f64, n: usize, _ctx: *mut c_void) -> f64 {
    let mut g = vec![0.0; n];
    // SAFETY: g holds n values; x is valid for n values by the export contract.
    unsafe { quad(x, n, g.as_mut_ptr(), core::ptr::null_mut()) }
}

fn rows() -> Vec<(usize, Vec<f64>, f64)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c[1] == "quadratic")
        .map(|c| {
            (
                c[2].parse().unwrap(),
                c[3].split(',').map(|v| v.parse().unwrap()).collect(),
                c[4].parse().unwrap(),
            )
        })
        .collect()
}

fn options(gtol: f64) -> RmOptimsmallOptions<f64> {
    let mut o = RmOptimsmallOptions::<f64> {
        xtol_abs: 0.0,
        xtol_rel: 0.0,
        ftol_abs: 0.0,
        ftol_rel: 0.0,
        gtol,
        max_iter: 0,
        max_evals: 0,
    };
    // SAFETY: o is writable; detail may be null.
    assert_eq!(
        unsafe { rm_optimsmall_options_default(&raw mut o, core::ptr::null_mut()) },
        0
    );
    o.xtol_abs = 0.0;
    o.xtol_rel = 0.0;
    o.ftol_abs = 0.0;
    o.ftol_rel = 0.0;
    o.gtol = gtol;
    o
}

fn blank() -> RmOptimsmallMinimum<f64> {
    RmOptimsmallMinimum::<f64> {
        value: 0.0,
        iterations: 0,
        evaluations: 0,
        jacobians: 0,
        stop: 0,
    }
}

#[test]
fn given_quadratic_when_bfgs_lbfgs_bfgs_fd_through_c_then_reference_minimizer() {
    for (n, xs, value) in rows() {
        let o = options(1e-11);
        let mut out = blank();
        // SAFETY: the detail record holds integers and bytes only; all zeros is valid.
        // SAFETY: the detail record holds integers and bytes only; all zeros is valid.
        let mut d = unsafe { core::mem::zeroed::<RmOptimsmallErrorDetail>() };
        let mut x = vec![0.0; n];
        let mut w = vec![0.0; rm_optimsmall_bfgs_work_len(n)];
        // SAFETY: all pointers are valid for the stated lengths; the callback does not unwind.
        let s = unsafe {
            rm_optimsmall_bfgs(
                Some(quad),
                core::ptr::null_mut(),
                x.as_mut_ptr(),
                n,
                &raw const o,
                w.as_mut_ptr(),
                w.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!((s, out.stop), (0, 1), "bfgs n={n}");
        assert!(x.iter().zip(&xs).all(|(a, b)| (a - b).abs() < 1e-9));
        assert!((out.value - value).abs() < 1e-12);
        let mut y = vec![0.0; n];
        let mut w = vec![0.0; rm_optimsmall_lbfgs_work_len(n, 40)];
        // SAFETY: as above.
        let s = unsafe {
            rm_optimsmall_lbfgs(
                Some(quad),
                core::ptr::null_mut(),
                y.as_mut_ptr(),
                n,
                40,
                &raw const o,
                w.as_mut_ptr(),
                w.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!((s, out.stop), (0, 1), "lbfgs n={n}");
        assert!(y.iter().zip(&xs).all(|(a, b)| (a - b).abs() < 1e-9));
    }
    let (n, xs, _) = rows().into_iter().find(|r| r.0 == 5).unwrap();
    let o = options(1e-6);
    let (mut out, mut x) = (blank(), vec![0.0; n]);
    let mut w = vec![0.0; rm_optimsmall_bfgs_fd_work_len(n)];
    // SAFETY: as above.
    let s = unsafe {
        rm_optimsmall_bfgs_fd(
            Some(quad_value),
            core::ptr::null_mut(),
            x.as_mut_ptr(),
            n,
            &raw const o,
            w.as_mut_ptr(),
            w.len(),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert!(x.iter().zip(&xs).all(|(a, b)| (a - b).abs() < 1e-6));
    assert_eq!(out.evaluations, out.jacobians * 11);
}

#[test]
fn given_invalid_input_when_bfgs_through_c_then_status_and_detail() {
    let o = options(1e-8);
    let (mut out, mut x) = (blank(), [1.0]);
    // SAFETY: the detail record holds integers and bytes only; all zeros is valid.
    let mut d = unsafe { core::mem::zeroed::<RmOptimsmallErrorDetail>() };
    let mut w = [0.0; 7];
    // SAFETY: pointers valid; work is one value too short, so the call must refuse it.
    let s = unsafe {
        rm_optimsmall_bfgs(
            Some(quad),
            core::ptr::null_mut(),
            x.as_mut_ptr(),
            1,
            &raw const o,
            w.as_mut_ptr(),
            7,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(s & 255, 1);
    assert_eq!(d.code, s);
    // SAFETY: a null callback is refused with kind 5.
    let s = unsafe {
        rm_optimsmall_bfgs(
            None,
            core::ptr::null_mut(),
            x.as_mut_ptr(),
            1,
            &raw const o,
            w.as_mut_ptr(),
            7,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s & 255, 5);
    assert_eq!(rm_optimsmall_bfgs_work_len(1), 8);
    assert_eq!(rm_optimsmall_lbfgs_work_len(1, 3), 2 * 3 + 2 * 3 + 6);
}
