//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_optim_small::calibration::*;
use ricemath_optim_small::covariance::*;
use ricemath_optim_small::diff::*;
use ricemath_optim_small::linalg::*;
use ricemath_optim_small::nnls::*;
use ricemath_optim_small::*;

const CASES: u32 = 2000;
/// Fewer cases for the laws of the iterative methods: each case runs a whole fit.
const FITS: u32 = 200;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law_n<const N: usize>(seed: u64, cases: u32, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..cases {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    law_n(seed, CASES, limits, check);
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}

fn tight() -> Options<f64> {
    let mut o = Options::default();
    o.xtol_abs = 1e-12;
    o.xtol_rel = 1e-12;
    o.ftol_abs = 0.0;
    o.ftol_rel = 1e-15;
    o.max_iter = 5000;
    o.max_evals = 50_000;
    o
}

#[test]
fn a_scaled_shifted_quadratic_has_its_minimum_at_the_shift() {
    law_n(
        1,
        FITS,
        [(-3.0, 3.0), (0.2, 5.0), (-4.0, 4.0)],
        |[c, k, d]| {
            let f = |x: f64| k * (x - c) * (x - c) + d;
            let g = golden(f, c - 2.5, c + 3.5, &tight()).unwrap();
            close("golden x", g.x, c, 1e-6);
            let b = brent_min(f, c - 2.5, c + 3.5, &tight()).unwrap();
            close("brent x", b.x, c, 1e-6);
            close("brent value", b.value, d, 1e-10);
            let br = bracket_min(f, c - 0.5, c + 0.25, &tight()).unwrap();
            assert!(br.fb <= br.fa && br.fb <= br.fc, "bracket order at {c} {k}");
        },
    );
}

#[test]
fn the_minimizers_find_the_centre_of_a_separable_quadratic() {
    law_n(
        2,
        FITS,
        [(-2.0, 2.0), (-2.0, 2.0), (0.5, 4.0)],
        |[c0, c1, k]| {
            let f = |x: &[f64]| (x[0] - c0).powi(2) + k * (x[1] - c1).powi(2);
            let g = |x: &[f64], g: &mut [f64]| {
                g[0] = 2.0 * (x[0] - c0);
                g[1] = 2.0 * k * (x[1] - c1);
                f(x)
            };
            for which in 0..5 {
                let mut x = [0.3, -0.4];
                let w = &mut [0.0; 128];
                let o = Options::default();
                match which {
                    0 => bfgs(g, &mut x, &o, w).map(|_| ()),
                    1 => lbfgs(g, &mut x, 5, &o, w).map(|_| ()),
                    2 => bfgs_fd(f, &mut x, &o, w).map(|_| ()),
                    3 => nelder_mead(f, &mut x, &o, w).map(|_| ()),
                    _ => powell(f, &mut x, &o, w).map(|_| ()),
                }
                .unwrap_or_else(|e| panic!("method {which}: {e:?}"));
                // The default tolerance is about sqrt(eps) in x for the derivative-free methods.
                close("x0", x[0], c0, 1e-4);
                close("x1", x[1], c1, 1e-4);
            }
        },
    );
}

#[test]
fn the_gradient_of_a_quadratic_form_is_exact_and_the_hessian_is_symmetric() {
    law(
        3,
        [(0.5, 2.0), (0.5, 2.0), (0.5, 3.0), (-1.0, 1.0)],
        |[x0, x1, a, b]| {
            let f = |x: &[f64]| a * x[0] * x[0] + b * x[0] * x[1] + a * x[1] * x[1];
            let (mut g, mut r, mut h) = ([0.0; 2], [0.0; 2], [0.0; 4]);
            gradient_fd(f, &mut [x0, x1], &mut g).unwrap();
            gradient_richardson(f, &mut [x0, x1], &mut r).unwrap();
            let want = [2.0 * a * x0 + b * x1, b * x0 + 2.0 * a * x1];
            for k in 0..2 {
                close("gradient_fd", g[k], want[k], 1e-6);
                close("gradient_richardson", r[k], want[k], 1e-8);
            }
            hessian_fd(f, &mut [x0, x1], &mut h).unwrap();
            assert_eq!(h[1].to_bits(), h[2].to_bits(), "the Hessian is symmetric");
            // The step is relative to |x|, so the points stay away from 0; the error is about eps^(1/2).
            close("h00", h[0], 2.0 * a, 1e-5);
            close("h01", h[1], b, 1e-5);
            let (d, _) = derivative_richardson(|t| a * t * t * t, x0).unwrap();
            close("derivative", d, 3.0 * a * x0 * x0, 1e-7);
        },
    );
}

#[test]
fn a_cholesky_solve_gives_back_the_right_side_and_the_inverse_is_an_inverse() {
    law(
        4,
        [(3.0, 6.0), (-1.0, 1.0), (2.5, 5.0), (-2.0, 2.0)],
        |[a, o, c, v]| {
            let m = [a, o, 0.5, o, c, 0.25, 0.5, 0.25, 4.0];
            let mut l = m;
            cholesky_factor(&mut l, 3).unwrap();
            let mut x = [v, 1.0, -v];
            cholesky_solve(&l, 3, &mut x).unwrap();
            for (i, want) in [v, 1.0, -v].into_iter().enumerate() {
                let got: f64 = (0..3).map(|j| m[i * 3 + j] * x[j]).sum();
                close("A x", got, want, 1e-12);
            }
            let mut inv = [0.0; 9];
            cholesky_inverse(&l, 3, &mut inv).unwrap();
            for i in 0..3 {
                for j in 0..3 {
                    let got: f64 = (0..3).map(|k| m[i * 3 + k] * inv[k * 3 + j]).sum();
                    close("A inverse", got, f64::from(u8::from(i == j)), 1e-12);
                }
            }
            let logdet = cholesky_logdet(&l, 3).unwrap();
            let det = m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[1] * m[8] - m[5] * m[2])
                + m[2] * (m[1] * m[7] - m[4] * m[2]);
            close("logdet", logdet, det.ln(), 1e-12);
        },
    );
}

#[test]
fn a_rank_one_update_gives_the_factor_of_the_sum() {
    law(5, [(3.0, 6.0), (-1.0, 1.0), (-1.0, 1.0)], |[a, p, q]| {
        let m = [a, 0.3, 0.5, 0.3, 4.0, 0.25, 0.5, 0.25, 3.5];
        let mut l = m;
        cholesky_factor(&mut l, 3).unwrap();
        let v = [p, q, 0.5 * p];
        cholesky_rank1_update(&mut l, 3, &mut v.clone()).unwrap();
        let mut want = m;
        for i in 0..3 {
            for j in 0..3 {
                want[i * 3 + j] += v[i] * v[j];
            }
        }
        cholesky_factor(&mut want, 3).unwrap();
        for i in 0..3 {
            for j in 0..=i {
                close("factor", l[i * 3 + j], want[i * 3 + j], 1e-12);
            }
        }
    });
}

#[test]
fn the_covariance_scales_with_the_cost_and_is_symmetric() {
    law(6, [(0.5, 3.0), (0.1, 2.0), (0.5, 4.0)], |[s, t, cost]| {
        let jac = [
            1.0,
            0.3 * t,
            1.0,
            1.1 * t,
            1.0,
            2.4 * s,
            1.0,
            3.2 * s,
            1.0,
            0.7,
        ];
        let (mut un, mut sc, mut w) = ([0.0; 4], [0.0; 4], [0.0; 32]);
        covariance_unscaled(&jac, 5, 2, &mut un, &mut w).unwrap();
        covariance(&jac, 5, 2, cost, &mut sc, &mut w).unwrap();
        close("symmetry", un[1], un[2], 1e-12);
        for k in 0..4 {
            close("scale law", sc[k], un[k] * (2.0 * cost / 3.0), 1e-12);
        }
        let (mut se, mut corr) = ([0.0; 2], [0.0; 4]);
        standard_errors(&sc, 2, &mut se).unwrap();
        correlation(&sc, 2, &mut corr).unwrap();
        close("se", se[0] * se[0], sc[0], 1e-12);
        assert!(corr[1].abs() <= 1.0 + 1e-12 && corr[0].to_bits() == 1.0_f64.to_bits());
    });
}

#[test]
fn least_squares_recover_an_exact_line_with_any_weights_or_loss() {
    law_n(
        7,
        FITS,
        [(-3.0, 3.0), (-2.0, 2.0), (0.5, 3.0)],
        |[a, b, w]| {
            let t = [0.0, 0.5, 1.1, 1.9, 2.6];
            let res = |x: &[f64], r: &mut [f64]| {
                for (r, t) in r.iter_mut().zip(t) {
                    *r = x[0] + x[1] * t - (a + b * t);
                }
            };
            let jac = |_: &[f64], j: &mut [f64]| {
                for (row, t) in j.chunks_exact_mut(2).zip(t) {
                    row.copy_from_slice(&[1.0, t]);
                }
            };
            let weights = [w, 1.0, 2.0 * w, 1.0, 0.5];
            for which in 0..4 {
                let mut x = [0.0; 2];
                let work = &mut [0.0; 128];
                match which {
                    0 => levenberg_marquardt(res, jac, &mut x, 5, &tight(), work).map(|_| ()),
                    1 => levenberg_marquardt_fd(res, &mut x, 5, &tight(), work).map(|_| ()),
                    2 => lm::levenberg_marquardt_weighted(
                        res,
                        jac,
                        &weights,
                        &mut x,
                        5,
                        &tight(),
                        work,
                    )
                    .map(|_| ()),
                    _ => lm::levenberg_marquardt_robust(
                        res,
                        jac,
                        lm::Loss::Huber,
                        1.0,
                        &mut x,
                        5,
                        &tight(),
                        work,
                    )
                    .map(|_| ()),
                }
                .unwrap();
                close("intercept", x[0], a, 1e-6);
                close("slope", x[1], b, 1e-6);
            }
        },
    );
}

#[test]
fn nnls_gives_non_negative_values_that_solve_a_positive_problem() {
    law_n(8, FITS, [(0.2, 3.0), (0.2, 3.0)], |[p, q]| {
        let a = [1.0, 0.3, 1.0, 1.1, 1.0, 2.4, 1.0, 3.2];
        let b: Vec<f64> = a.chunks(2).map(|r| p * r[0] + q * r[1]).collect();
        let mut x = [0.0; 2];
        nnls(&a, 4, 2, &b, &mut x, &mut [0.0; 64]).unwrap();
        assert!(x.iter().all(|v| *v >= 0.0), "non-negative {x:?}");
        close("x0", x[0], p, 1e-9);
        close("x1", x[1], q, 1e-9);
        let mut y = [0.0; 2];
        bounded_least_squares(&a, 4, 2, &b, &[0.0; 2], &[10.0; 2], &mut y, &mut [0.0; 64]).unwrap();
        close("bounded", y[1], q, 1e-9);
    });
}

#[test]
fn a_curve_value_and_its_inverse_are_a_round_trip() {
    law(
        9,
        [(0.1, 0.5), (0.5, 2.0), (-1.0, 1.0), (1.5, 3.0), (0.2, 0.8)],
        |[a, b, lc, d, x01]| {
            let x = 0.2 + 5.0 * x01;
            for curve in [Curve::Logistic4, Curve::Logistic5, Curve::MichaelisMenten] {
                let p: Vec<f64> = match curve {
                    Curve::Logistic4 => vec![a, b, lc, d],
                    Curve::Logistic5 => vec![a, b, lc, d, 1.0 + x01],
                    _ => vec![d, lc],
                };
                let y = curve_value(curve, &p, x).unwrap();
                let back = curve_inverse(curve, &p, y).unwrap();
                close("inverse", back, x, 1e-6);
                let mut g = vec![0.0; p.len()];
                assert_eq!(
                    curve_gradient(curve, &p, x, &mut g).unwrap().to_bits(),
                    y.to_bits()
                );
            }
        },
    );
}

#[test]
fn an_exact_line_is_the_fit_of_errors_in_both_variables() {
    law_n(10, FITS, [(-3.0, 3.0), (-2.0, 2.0)], |[a, b]| {
        let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
        let y: Vec<f64> = x.iter().map(|t| a + b * t).collect();
        let sig = [0.1; 6];
        let data = OdrData {
            n: 6,
            m: 1,
            q: 1,
            x: &x,
            y: &y,
            sigma_x: &sig,
            sigma_y: &sig,
        };
        let (mut beta, mut delta, mut cov) = ([0.0, 0.5], [0.0; 6], [0.0; 4]);
        let mut out = OdrOut {
            delta: &mut delta,
            cov: &mut cov,
        };
        let model = |x: &[f64], b: &[f64], o: &mut [f64]| o[0] = b[0] + b[1] * x[0];
        let deriv = |x: &[f64], b: &[f64], g: &mut [f64], xd: &mut [f64]| {
            g.copy_from_slice(&[1.0, x[0]]);
            xd[0] = b[1];
        };
        let r = odr_fit(
            model,
            deriv,
            &data,
            &mut beta,
            &mut out,
            &tight(),
            &mut [0.0; 512],
        )
        .unwrap();
        close("intercept", beta[0], a, 1e-6);
        close("slope", beta[1], b, 1e-6);
        assert!(
            r.s < 1e-10,
            "the sum of squares of an exact line is {}",
            r.s
        );
    });
}
