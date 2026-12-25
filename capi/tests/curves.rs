//! The calibration curve exports against the reference rows read in place, with the Rust test tolerances.
#![cfg(test)]
use ricemath_optim_small::Options;
use ricemath_optim_small_capi::*;

const DATA: &str = include_str!("../../tests/data/calibration_curves.tsv");

struct Row {
    curve: u32,
    cols: Vec<Vec<f64>>,
}

fn rows(kind: &str) -> Vec<Row> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            if c[0] != kind {
                return None;
            }
            let curve = match c[1] {
                "logistic4" => 0,
                "logistic5" => 1,
                _ => 2,
            };
            let cols = c[2..]
                .iter()
                .map(|s| {
                    s.split(',')
                        .filter(|v| !v.is_empty())
                        .map(|v| v.parse().unwrap())
                        .collect()
                })
                .collect();
            Some(Row { curve, cols })
        })
        .collect()
}

fn near(a: f64, o: f64, rel: f64, floor: f64) {
    assert!((a - o).abs() <= rel * o.abs() + floor, "{a:e} vs {o:e}");
}

fn detail() -> RmOptimsmallErrorDetail {
    RmOptimsmallErrorDetail {
        code: -1,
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

// columns: 0 p, 1 xs, 2 ys, 3 weights, 4 cov, 5 extra, 6 expected
#[test]
fn given_reference_rows_when_value_gradient_and_inverse_called_through_c_then_match() {
    for r in rows("value") {
        let (p, x, e) = (&r.cols[0], r.cols[1][0], &r.cols[6]);
        let mut out = 0.0;
        // SAFETY: live buffers of the stated lengths; detail may be null.
        let s = unsafe {
            rm_optimsmall_curve_value(
                r.curve,
                p.as_ptr(),
                p.len(),
                x,
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        near(out, e[0], 1e-13, 1e-14);
        let mut g = vec![0.0; p.len()];
        let mut f = 0.0;
        // SAFETY: as above.
        let s = unsafe {
            rm_optimsmall_curve_gradient(
                r.curve,
                p.as_ptr(),
                p.len(),
                x,
                g.as_mut_ptr(),
                g.len(),
                &raw mut f,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        assert_eq!(f.to_bits(), out.to_bits());
        let scale = e[1..].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        for (a, o) in g.iter().zip(&e[1..]) {
            near(*a, *o, 1e-11, 1e-13 * scale);
        }
    }
    for r in rows("inverse") {
        let (p, y) = (&r.cols[0], r.cols[2][0]);
        let mut out = 0.0;
        let mut d = detail();
        // SAFETY: live buffers of the stated lengths.
        let s = unsafe {
            rm_optimsmall_curve_inverse(r.curve, p.as_ptr(), p.len(), y, &raw mut out, &raw mut d)
        };
        assert_eq!(s, 0);
        assert_eq!(d.code, 0);
        near(out, r.cols[6][0], 1e-9, 0.0);
    }
}

#[test]
fn given_reference_covariance_when_uncertainty_exports_called_then_match() {
    for r in rows("value_u") {
        let (p, cov) = (&r.cols[0], &r.cols[4]);
        let (mut v, mut sd) = (0.0, 0.0);
        // SAFETY: live buffers of the stated lengths.
        let s = unsafe {
            rm_optimsmall_curve_value_u(
                r.curve,
                p.as_ptr(),
                p.len(),
                cov.as_ptr(),
                cov.len(),
                r.cols[1][0],
                &raw mut v,
                &raw mut sd,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        near(v, r.cols[6][0], 1e-13, 1e-14);
        near(sd, r.cols[6][1], 1e-9, 1e-14);
    }
    for r in rows("inverse_u") {
        let (p, cov) = (&r.cols[0], &r.cols[4]);
        let (mut v, mut sd) = (0.0, 0.0);
        // SAFETY: live buffers of the stated lengths.
        let s = unsafe {
            rm_optimsmall_curve_inverse_u(
                r.curve,
                p.as_ptr(),
                p.len(),
                cov.as_ptr(),
                cov.len(),
                r.cols[2][0],
                r.cols[5][0],
                &raw mut v,
                &raw mut sd,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        near(v, r.cols[6][0], 1e-9, 0.0);
        near(sd, r.cols[6][1], 1e-7, 0.0);
    }
    for r in rows("half") {
        let p = &r.cols[0];
        let mut v = 0.0;
        // SAFETY: live buffers of the stated lengths.
        let s = unsafe {
            rm_optimsmall_curve_half_response(
                r.curve,
                p.as_ptr(),
                p.len(),
                &raw mut v,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        near(v, r.cols[6][0], 1e-10, 0.0);
    }
    for r in rows("half_u") {
        let (p, cov) = (&r.cols[0], &r.cols[4]);
        let (mut v, mut sd) = (0.0, 0.0);
        // SAFETY: live buffers of the stated lengths.
        let s = unsafe {
            rm_optimsmall_curve_half_response_u(
                r.curve,
                p.as_ptr(),
                p.len(),
                cov.as_ptr(),
                cov.len(),
                &raw mut v,
                &raw mut sd,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        near(v, r.cols[6][0], 1e-10, 0.0);
        near(sd, r.cols[6][1], 1e-7, 0.0);
    }
}

#[test]
fn given_exact_data_when_fit_called_through_c_then_returns_the_parameters() {
    for r in rows("fit_exact") {
        let (x, y, w, e) = (&r.cols[1], &r.cols[2], &r.cols[3], &r.cols[6]);
        let n = r.cols[0].len();
        let mut p = vec![0.0; n];
        // SAFETY: live buffers of the stated lengths.
        let s = unsafe {
            rm_optimsmall_curve_start(
                r.curve,
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                p.as_mut_ptr(),
                n,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        let mut o = Options::<f64>::default();
        o.xtol_abs = 1e-13;
        o.xtol_rel = 1e-13;
        let o = options_values(&o);
        let mut work = vec![0.0; rm_optimsmall_curve_work_len(r.curve, x.len())];
        let mut out = RmOptimsmallMinimum {
            value: 0.0,
            iterations: 0,
            evaluations: 0,
            jacobians: 0,
            stop: 0,
        };
        // SAFETY: live buffers of the stated lengths.
        let s = unsafe {
            rm_optimsmall_curve_fit(
                r.curve,
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                w.as_ptr(),
                w.len(),
                p.as_mut_ptr(),
                n,
                &raw const o,
                work.as_mut_ptr(),
                work.len(),
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        for (a, b) in p.iter().zip(&e[..n]) {
            near(*a, *b, 1e-6, 1e-6);
        }
    }
}

#[test]
fn given_an_invalid_input_when_called_through_c_then_status_names_the_argument() {
    let p = [0.05, 1.3, 0.9, 3.2];
    let mut out = 0.0;
    let mut d = detail();
    // SAFETY: live buffers of the stated lengths.
    let s = unsafe { rm_optimsmall_curve_value(9, p.as_ptr(), 4, 1.0, &raw mut out, &raw mut d) };
    assert_eq!(s, 257);
    assert_eq!(d.code, 257);
    // SAFETY: as above; a short parameter slice is an invalid input named p.
    let s = unsafe { rm_optimsmall_curve_value(0, p.as_ptr(), 3, 1.0, &raw mut out, &raw mut d) };
    assert_eq!(s, 2 * 256 + 1);
    assert_eq!(rm_optimsmall_curve_work_len(9, 5), 0);
    // SAFETY: a null required pointer is reported, not read.
    let s = unsafe {
        rm_optimsmall_curve_value(
            0,
            core::ptr::null(),
            4,
            1.0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_optimsmall_error_kind(s), 5);
}

#[test]
fn given_f32_when_value_and_inverse_called_then_round_trip() {
    let p = [0.05_f32, 1.3, 0.9, 3.2];
    let (mut y, mut x) = (0.0_f32, 0.0_f32);
    // SAFETY: live buffers of the stated lengths.
    let s1 = unsafe {
        rm_optimsmall_curve_value_f32(0, p.as_ptr(), 4, 1.5, &raw mut y, core::ptr::null_mut())
    };
    assert_eq!(s1, 0);
    // SAFETY: live buffers of the stated lengths.
    let s2 = unsafe {
        rm_optimsmall_curve_inverse_f32(0, p.as_ptr(), 4, y, &raw mut x, core::ptr::null_mut())
    };
    assert_eq!(s2, 0);
    assert!((x - 1.5).abs() < 1e-3);
}
