//! Monte Carlo test: a simulation with a fixed seed checks the `_u` results of `calibration`.
//! The parameters are drawn from a normal law with a diagonal covariance; the sample standard
//! deviation of the value (and of the inverse) must match the first-order `_u` result. A wrong
//! derivative changes the first-order result and fails the test.
use ricemath_optim_small::calibration::{
    Curve, curve_inverse, curve_inverse_u, curve_value, curve_value_u,
};

/// A fixed-seed generator (splitmix64) giving uniform numbers in (0, 1).
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (f64::from(u32::try_from(z >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }

    /// A standard normal number (Box-Muller).
    fn normal(&mut self) -> f64 {
        let (u1, u2) = (self.uniform(), self.uniform());
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    }
}

fn std_dev(v: &[f64]) -> f64 {
    let n = f64::from(u32::try_from(v.len()).unwrap_or(1));
    let mean = v.iter().sum::<f64>() / n;
    (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0)).sqrt()
}

/// Draws `n` parameter vectors around `p` with standard deviations `s` and maps each by `f`.
fn simulate(p: &[f64], s: &[f64], n: usize, seed: u64, f: impl Fn(&[f64]) -> f64) -> Vec<f64> {
    let mut rng = Rng(seed);
    (0..n)
        .map(|_| {
            let q: Vec<f64> = p.iter().zip(s).map(|(m, d)| m + d * rng.normal()).collect();
            f(&q)
        })
        .collect()
}

fn diag(s: &[f64]) -> Vec<f64> {
    let k = s.len();
    let mut c = vec![0.0; k * k];
    for (i, d) in s.iter().enumerate() {
        c[i * k + i] = d * d;
    }
    c
}

#[test]
fn monte_carlo_value_u_matches_simulation() {
    let cases: [(Curve, Vec<f64>, Vec<f64>, f64); 3] = [
        (
            Curve::Logistic4,
            vec![0.1, 1.3, 0.5, 2.0],
            vec![0.01, 0.02, 0.02, 0.01],
            1.7,
        ),
        (
            Curve::Logistic5,
            vec![0.1, 1.3, 0.5, 2.0, 1.2],
            vec![0.01, 0.02, 0.02, 0.01, 0.02],
            1.7,
        ),
        (
            Curve::MichaelisMenten,
            vec![3.0, 0.4],
            vec![0.03, 0.02],
            1.1,
        ),
    ];
    for (curve, p, s, x) in cases {
        let (_, u) = curve_value_u(curve, &p, &diag(&s), x).unwrap();
        let sim = simulate(&p, &s, 20_000, 12345, |q| curve_value(curve, q, x).unwrap());
        let ratio = u / std_dev(&sim);
        assert!((ratio - 1.0).abs() < 0.03, "{curve:?}: ratio {ratio}");
    }
}

#[test]
fn monte_carlo_inverse_u_matches_simulation() {
    let p = [0.1, 1.3, 0.5, 2.0];
    let s = [0.01, 0.02, 0.02, 0.01];
    let sigma_y = 0.01;
    let y = 1.0;
    let (_, u) = curve_inverse_u(Curve::Logistic4, &p, &diag(&s), y, sigma_y).unwrap();
    let mut rng = Rng(777);
    let sim: Vec<f64> = (0..20_000)
        .map(|_| {
            let q: Vec<f64> = p
                .iter()
                .zip(&s)
                .map(|(m, d)| m + d * rng.normal())
                .collect();
            curve_inverse(Curve::Logistic4, &q, y + sigma_y * rng.normal()).unwrap()
        })
        .collect();
    let ratio = u / std_dev(&sim);
    assert!((ratio - 1.0).abs() < 0.03, "ratio {ratio}");
}
