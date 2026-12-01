//! The test problems of the fixtures: the Rust mirror of `f1`, `fn`, `residual` and `jacobian`
//! in `tools/oracle/formulas.py` (same constants, same operation order).

use ricemath_optim_small::Float;

/// The data of `exp_fit` (`y_k` at `t = k`).
const EXP_Y: [f64; 8] = [2.05, 1.18, 0.75, 0.43, 0.29, 0.15, 0.10, 0.06];
/// The data of `quad_fit` (`y_k` at `t = k`).
const QUAD_Y: [f64; 6] = [1.1, 1.9, 3.2, 4.8, 7.1, 9.9];
/// The points of `circle`.
const CIRCLE: [(f64, f64); 6] = [
    (4.0, 2.1),
    (3.1, 4.2),
    (1.0, 5.0),
    (-1.9, 2.9),
    (-2.1, 0.8),
    (1.2, -1.0),
];
/// The weights and centres of `ellipse4`.
const ELL_W: [f64; 4] = [1.0, 10.0, 100.0, 1000.0];
const ELL_C: [f64; 4] = [1.0, -1.0, 2.0, 0.5];

/// A test problem of the fixtures (column `problem`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    /// `(x - 2)^2`.
    Parabola,
    /// `cos x`.
    Cosine,
    /// `exp(x) - 2 x`.
    ExpLin,
    /// `x + 1 / x`.
    Recip,
    /// `1000 + (x - 0.3)^2`.
    Offset,
    /// `(x - 1000.25)^2`.
    Far,
    /// `x` (the minimum on an interval is at its lower end).
    Edge,
    /// NaN everywhere (1-D and n-D).
    NanFn,
    /// `(x0 - 1)^2 + (x1 + 2)^2 + (x2 - 0.5)^2`.
    Sphere3,
    /// `100 (x1 - x0^2)^2 + (1 - x0)^2`.
    Rosenbrock,
    /// Beale's function, minimum at `(3, 0.5)`.
    Beale,
    /// Booth's function `(x0 + 2 x1 - 7)^2 + (2 x0 + x1 - 5)^2`.
    Booth,
    /// `sum w_i (x_i - c_i)^2`, `w = (1, 10, 100, 1000)`.
    Ellipse4,
    /// `(x0 - 100.5)^2 + 2 (x1 + 50.25)^2`.
    Far2,
    /// `100 + (x0 - 0.5)^2 + (x1 - 0.25)^2`.
    Offset2,
    /// Residuals `(10 (x1 - x0^2), 1 - x0)`.
    RosenLs,
    /// Residuals `x0 exp(x1 t_k) - y_k`, 8 points.
    ExpFit,
    /// Residuals `x0 + t_k (x1 + t_k x2) - y_k`, 6 points.
    QuadFit,
    /// Residuals `|p_k - (x0, x1)| - x2`, 6 points.
    Circle,
}

impl Problem {
    /// The problem of a name of the column `problem` (`None` for a matrix name).
    pub(crate) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "parabola" => Self::Parabola,
            "cosine" => Self::Cosine,
            "exp_lin" => Self::ExpLin,
            "recip" => Self::Recip,
            "offset" => Self::Offset,
            "far" => Self::Far,
            "edge" => Self::Edge,
            "nan_fn" => Self::NanFn,
            "sphere3" => Self::Sphere3,
            "rosenbrock" => Self::Rosenbrock,
            "beale" => Self::Beale,
            "booth" => Self::Booth,
            "ellipse4" => Self::Ellipse4,
            "far2" => Self::Far2,
            "offset2" => Self::Offset2,
            "rosen_ls" => Self::RosenLs,
            "exp_fit" => Self::ExpFit,
            "quad_fit" => Self::QuadFit,
            "circle" => Self::Circle,
            _ => return None,
        })
    }

    /// True for a 1-D problem (`f1`).
    pub(crate) fn is_scalar(self) -> bool {
        matches!(
            self,
            Self::Parabola
                | Self::Cosine
                | Self::ExpLin
                | Self::Recip
                | Self::Offset
                | Self::Far
                | Self::Edge
        )
    }

    /// The number of residuals of a least-squares problem (0 for the others).
    pub(crate) fn m(self) -> usize {
        match self {
            Self::RosenLs => 2,
            Self::ExpFit => EXP_Y.len(),
            Self::QuadFit => QUAD_Y.len(),
            Self::Circle => CIRCLE.len(),
            _ => 0,
        }
    }

    /// The 1-D function (NaN for a problem that is not 1-D).
    pub(crate) fn f1<T: Float>(self, x: T) -> T {
        let c = T::from_f64;
        match self {
            Self::Parabola => {
                let d = x - c(2.0);
                d * d
            }
            Self::Cosine => x.cos(),
            Self::ExpLin => x.exp() - c(2.0) * x,
            Self::Recip => x + c(1.0) / x,
            Self::Offset => {
                let d = x - c(0.3);
                c(1000.0) + d * d
            }
            Self::Far => {
                let d = x - c(1000.25);
                d * d
            }
            Self::Edge => x,
            _ => T::NAN,
        }
    }

    /// The function of `n` variables (NaN for a problem that is not one).
    pub(crate) fn f<T: Float>(self, x: &[T]) -> T {
        let c = T::from_f64;
        match self {
            Self::Sphere3 => {
                let (a, b, d) = (x[0] - c(1.0), x[1] + c(2.0), x[2] - c(0.5));
                a * a + b * b + d * d
            }
            Self::Rosenbrock => {
                let a = x[1] - x[0] * x[0];
                let b = c(1.0) - x[0];
                c(100.0) * (a * a) + b * b
            }
            Self::Beale => {
                let y = x[1];
                let a = c(1.5) - x[0] + x[0] * y;
                let b = c(2.25) - x[0] + x[0] * (y * y);
                let d = c(2.625) - x[0] + x[0] * (y * y * y);
                a * a + b * b + d * d
            }
            Self::Booth => {
                let a = x[0] + c(2.0) * x[1] - c(7.0);
                let b = c(2.0) * x[0] + x[1] - c(5.0);
                a * a + b * b
            }
            Self::Ellipse4 => {
                let mut s = c(0.0);
                for ((xi, w), ci) in x.iter().zip(ELL_W).zip(ELL_C) {
                    let d = *xi - c(ci);
                    s = s + c(w) * (d * d);
                }
                s
            }
            Self::Far2 => {
                let (a, b) = (x[0] - c(100.5), x[1] + c(50.25));
                a * a + c(2.0) * (b * b)
            }
            Self::Offset2 => {
                let (a, b) = (x[0] - c(0.5), x[1] - c(0.25));
                c(100.0) + (a * a + b * b)
            }
            _ => T::NAN,
        }
    }

    /// The residuals of a least-squares problem into `r` (`m` values).
    pub(crate) fn residual<T: Float>(self, x: &[T], r: &mut [T]) {
        let c = T::from_f64;
        match self {
            Self::RosenLs => {
                r[0] = c(10.0) * (x[1] - x[0] * x[0]);
                r[1] = c(1.0) - x[0];
            }
            Self::ExpFit => {
                for (k, (rk, y)) in r.iter_mut().zip(EXP_Y).enumerate() {
                    *rk = x[0] * (x[1] * T::from_len(k)).exp() - c(y);
                }
            }
            Self::QuadFit => {
                for (k, (rk, y)) in r.iter_mut().zip(QUAD_Y).enumerate() {
                    let t = T::from_len(k);
                    *rk = x[0] + t * (x[1] + t * x[2]) - c(y);
                }
            }
            Self::Circle => {
                for (rk, (px, py)) in r.iter_mut().zip(CIRCLE) {
                    let (dx, dy) = (c(px) - x[0], c(py) - x[1]);
                    *rk = (dx * dx + dy * dy).sqrt() - x[2];
                }
            }
            _ => r.iter_mut().for_each(|v| *v = T::NAN),
        }
    }

    /// The Jacobian of the residuals into `j` (row by row, `m` rows, `n` columns).
    pub(crate) fn jacobian<T: Float>(self, x: &[T], j: &mut [T]) {
        let c = T::from_f64;
        match self {
            Self::RosenLs => {
                j[..4].copy_from_slice(&[-c(20.0) * x[0], c(10.0), -c(1.0), c(0.0)]);
            }
            Self::ExpFit => {
                for (k, row) in j.chunks_exact_mut(2).take(EXP_Y.len()).enumerate() {
                    let t = T::from_len(k);
                    let e = (x[1] * t).exp();
                    row[0] = e;
                    row[1] = x[0] * t * e;
                }
            }
            Self::QuadFit => {
                for (k, row) in j.chunks_exact_mut(3).take(QUAD_Y.len()).enumerate() {
                    let t = T::from_len(k);
                    row.copy_from_slice(&[c(1.0), t, t * t]);
                }
            }
            Self::Circle => {
                for (row, (px, py)) in j.chunks_exact_mut(3).zip(CIRCLE) {
                    let (dx, dy) = (c(px) - x[0], c(py) - x[1]);
                    let d = (dx * dx + dy * dy).sqrt();
                    row.copy_from_slice(&[-dx / d, -dy / d, -c(1.0)]);
                }
            }
            _ => j.iter_mut().for_each(|v| *v = T::NAN),
        }
    }
}
