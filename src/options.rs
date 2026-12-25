//! The options of every method: tolerances and the limits of the iterations and evaluations.

use crate::error::{Error, invalid};
use crate::float::Float;

/// Tolerances and limits of a method. Design point D5 of `PLAN.md`.
///
/// Each method states in its doc which fields its stop rule uses. The x tolerance at a point
/// `x` is `xtol_abs + xtol_rel * |x|` (for a slice: the largest `|x_i|`); the f tolerance at a
/// value `f` is `ftol_abs + ftol_rel * |f|`.
///
/// Defaults: `xtol_abs = xtol_rel = sqrt(EPSILON)` of the type, `ftol_abs = ftol_rel =
/// EPSILON`, `gtol = 0`, `max_iter = 10_000`, `max_evals = 100_000`. Change a field after
/// [`Options::default`]:
///
/// ```
/// let mut options = ricemath_optim_small::Options::<f64>::default();
/// options.xtol_abs = 1e-10;
/// options.xtol_rel = 1e-10;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Options<T> {
    /// Absolute x tolerance. Finite and at least 0.
    pub xtol_abs: T,
    /// Relative x tolerance. Finite and at least 0.
    pub xtol_rel: T,
    /// Absolute f tolerance. Finite and at least 0.
    pub ftol_abs: T,
    /// Relative f tolerance. Finite and at least 0.
    pub ftol_rel: T,
    /// Gradient tolerance of the least-squares method (largest `|g_i|` of `J^T r`). Finite
    /// and at least 0.
    pub gtol: T,
    /// The largest number of iterations. At least 1.
    pub max_iter: u32,
    /// The largest number of function evaluations, checked at the start of each iteration.
    /// At least 1.
    pub max_evals: u32,
}

impl<T: Float> Default for Options<T> {
    fn default() -> Self {
        let root_eps = T::EPSILON.sqrt();
        Self {
            xtol_abs: root_eps,
            xtol_rel: root_eps,
            ftol_abs: T::EPSILON,
            ftol_rel: T::EPSILON,
            gtol: T::ZERO,
            max_iter: 10_000,
            max_evals: 100_000,
        }
    }
}

impl<T: Float> Options<T> {
    /// The x tolerance at a point of size `scale`: `xtol_abs + xtol_rel * |scale|`.
    ///
    /// # Usage
    ///
    /// Use to compute a position stopping threshold; use [`Self::f_tolerance`] for
    /// objective values. Pass a finite coordinate scale (the largest absolute
    /// coordinate for a slice), in the same units as `xtol_abs`.
    /// `xtol_rel` is dimensionless. Call [`Self::validate`] for finite, nonnegative
    /// tolerances; this calculation does not validate fields or reject NaN scales.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_optim_small::Options;
    /// let options = Options::<f64>::default();
    /// assert_eq!(options.x_tolerance(-2.0), options.xtol_abs * 3.0);
    /// ```
    ///
    /// # References
    ///
    /// - How it works: `docs/methods/options.md#options-x_tolerance`.
    /// - Kind: definition; the method section states the derivation or definition.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`Self::f_tolerance`] computes an objective threshold;
    /// [`Self::validate`] checks the option fields.
    #[inline]
    pub fn x_tolerance(&self, scale: T) -> T {
        self.xtol_abs + self.xtol_rel * scale.abs()
    }

    /// The f tolerance at the value `f`: `ftol_abs + ftol_rel * |f|`.
    ///
    /// # Usage
    ///
    /// Use to compute an objective stopping threshold; use [`Self::x_tolerance`]
    /// for coordinates. Pass a finite objective value in the units of `ftol_abs`;
    /// `ftol_rel` is dimensionless. Call [`Self::validate`] for finite, nonnegative
    /// tolerances. This calculation does not validate fields or reject NaN values;
    /// a large objective offset increases the relative contribution.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_optim_small::Options;
    /// let options = Options::<f64>::default();
    /// assert_eq!(options.f_tolerance(1.0), 2.0 * f64::EPSILON);
    /// ```
    ///
    /// # References
    ///
    /// - How it works: `docs/methods/options.md#options-f_tolerance`.
    /// - Kind: definition; the method section states the derivation or definition.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`Self::x_tolerance`] computes a position threshold;
    /// [`Self::validate`] checks the option fields.
    #[inline]
    pub fn f_tolerance(&self, f: T) -> T {
        self.ftol_abs + self.ftol_rel * f.abs()
    }

    /// Checks the fields in the order `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel`, `gtol`,
    /// `max_iter`, `max_evals`.
    ///
    /// # Usage
    ///
    /// Use after changing defaults to check options before starting a solver;
    /// [`Self::x_tolerance`] and [`Self::f_tolerance`] only calculate thresholds.
    /// All five tolerances must be finite and nonnegative; both limits must be
    /// at least 1. Absolute x and f tolerances use coordinate and objective units;
    /// relative tolerances are dimensionless, and `gtol` has gradient units.
    /// Zero tolerances are valid but may be below attainable floating-point
    /// resolution; zero iteration or evaluation limits are invalid.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] naming the first non-finite or negative tolerance,
    /// or the first zero iteration or evaluation limit, in the order above.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_optim_small::Options;
    /// let options = Options::<f64>::default();
    /// options.validate()?;
    /// assert!(options.max_iter > 0 && options.max_evals > 0);
    /// # Ok::<(), ricemath_optim_small::Error<f64>>(())
    /// ```
    ///
    /// # References
    ///
    /// - How it works: `docs/methods/options.md#options-validate`.
    /// - Kind: definition; the method section states the derivation or definition.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`Self::x_tolerance`] computes a position threshold;
    /// [`Self::f_tolerance`] computes an objective threshold.
    pub fn validate(&self) -> Result<(), Error<T>> {
        let fields = [
            ("xtol_abs", self.xtol_abs),
            ("xtol_rel", self.xtol_rel),
            ("ftol_abs", self.ftol_abs),
            ("ftol_rel", self.ftol_rel),
            ("gtol", self.gtol),
        ];
        for (name, v) in fields {
            if !(v.is_finite() && v >= T::ZERO) {
                return Err(invalid(name, "must be finite and at least 0"));
            }
        }
        if self.max_iter == 0 {
            return Err(invalid("max_iter", "must be at least 1"));
        }
        if self.max_evals == 0 {
            return Err(invalid("max_evals", "must be at least 1"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Options;
    use crate::error::Error;
    use crate::float::Float;

    fn name(o: &Options<f64>) -> &'static str {
        match o.validate() {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        }
    }

    #[test]
    fn defaults() {
        let o = Options::<f64>::default();
        assert_eq!(o.xtol_abs.to_bits(), Float::sqrt(f64::EPSILON).to_bits());
        assert_eq!(o.ftol_rel.to_bits(), f64::EPSILON.to_bits());
        assert_eq!((o.max_iter, o.max_evals), (10_000, 100_000));
        assert_eq!(Options::<f32>::default().validate(), Ok(()));
        assert_eq!(o.x_tolerance(-2.0).to_bits(), (o.xtol_abs * 3.0).to_bits());
        assert_eq!(o.f_tolerance(1.0).to_bits(), (2.0 * f64::EPSILON).to_bits());
    }

    #[test]
    fn validate() {
        let good = Options::<f64>::default();
        assert_eq!(name(&good), "ok");
        let mut o = good;
        o.xtol_abs = -1.0;
        assert_eq!(name(&o), "xtol_abs");
        o = good;
        o.xtol_rel = f64::NAN;
        assert_eq!(name(&o), "xtol_rel");
        o = good;
        o.ftol_abs = f64::INFINITY;
        assert_eq!(name(&o), "ftol_abs");
        o = good;
        o.ftol_rel = -0.5;
        assert_eq!(name(&o), "ftol_rel");
        o = good;
        o.gtol = f64::NAN;
        assert_eq!(name(&o), "gtol");
        o = good;
        o.max_iter = 0;
        assert_eq!(name(&o), "max_iter");
        o = good;
        o.max_evals = 0;
        assert_eq!(name(&o), "max_evals");
    }
}
