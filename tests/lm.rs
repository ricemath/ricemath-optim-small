//! Replay and property tests for Levenberg-Marquardt least squares.

mod common;

use common::problems::Problem;
use common::{Case, Outcome};
use ricemath_optim_small::lm::{levenberg_marquardt, levenberg_marquardt_fd, lm_work_len};
use ricemath_optim_small::{Error, Float, Options, Stop};

fn row<T: Float>(c: &Case, finite_difference: bool) -> Result<Outcome<T>, Error<T>> {
    let p = c.problem().expect("a least-squares row names a problem");
    let mut x = c.x0::<T>();
    if c.variant == "empty_x" {
        x.clear();
    }
    let n = x.len();
    let m = c.m();
    let mut work = vec![T::ZERO; lm_work_len(m, n).saturating_sub(usize::from(c.variant == "short_work"))];
    let options = c.options::<T>();
    let fit = if finite_difference {
        levenberg_marquardt_fd(|v, r| p.residual(v, r), &mut x, m, &options, &mut work)?
    } else {
        levenberg_marquardt(
            |v, r| p.residual(v, r),
            |v, j| p.jacobian(v, j),
            &mut x,
            m,
            &options,
            &mut work,
        )?
    };
    let mut values = x;
    values.push(fit.value);
    Ok(Outcome { values, evals: Some(fit.evaluations) })
}

fn analytic<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    row(c, false)
}

fn forward<T: Float>(c: &Case) -> Result<Outcome<T>, Error<T>> {
    row(c, true)
}

#[test]
fn replay_f64() {
    let analytic = common::replay::<f64, _>("levenberg_marquardt", analytic);
    assert_eq!((analytic.rows, analytic.error_rows), (20, 6));
    let forward = common::replay::<f64, _>("levenberg_marquardt_fd", forward);
    assert_eq!((forward.rows, forward.error_rows), (20, 6));
}

#[test]
fn replay_f32() {
    let analytic = common::replay::<f32, _>("levenberg_marquardt", analytic);
    assert_eq!((analytic.rows, analytic.error_rows), (20, 6));
    let forward = common::replay::<f32, _>("levenberg_marquardt_fd", forward);
    assert_eq!((forward.rows, forward.error_rows), (20, 6));
}

/// Route P: the work length is `m n + 2 m + 2 n n + 3 n`.
#[test]
fn work_len_counts_the_eight_blocks() {
    assert_eq!(lm_work_len(8, 2), 46);
    assert_eq!(lm_work_len(1, 1), 8);
    assert_eq!(lm_work_len(2, 2), 22);
}

fn rosen<T: Float>(tol: T) {
    let p = Problem::RosenLs;
    let start = [T::from_f64(-1.2), T::ONE];
    let mut start_r = [T::ZERO; 2];
    p.residual(&start, &mut start_r);
    let start_cost = T::HALF * (start_r[0] * start_r[0] + start_r[1] * start_r[1]);
    let options = Options::default();
    let mut x = start;
    let mut work = vec![T::ZERO; lm_work_len(2, 2)];
    let fit = levenberg_marquardt(
        |v, r| p.residual(v, r),
        |v, j| p.jacobian(v, j),
        &mut x,
        2,
        &options,
        &mut work,
    )
    .unwrap();
    assert!((x[0] - T::ONE).abs() <= tol && (x[1] - T::ONE).abs() <= tol);
    assert!(matches!(fit.stop, Stop::Gradient | Stop::SmallStep));
    assert!(fit.value <= start_cost);
    let mut x_fd = start;
    let fd = levenberg_marquardt_fd(
        |v, r| p.residual(v, r),
        &mut x_fd,
        2,
        &options,
        &mut work,
    )
    .unwrap();
    assert!((x_fd[0] - T::ONE).abs() <= tol && (x_fd[1] - T::ONE).abs() <= tol);
    assert!(matches!(fd.stop, Stop::Gradient | Stop::SmallStep));
    assert!(fd.value <= start_cost);
    let n = u32::try_from(x_fd.len()).unwrap();
    assert!(fd.evaluations >= 1 + n * fd.jacobians);
}

/// Route P: Rosenbrock least squares from `(-1.2, 1)` reaches `(1, 1)`, and the cost does not rise.
#[test]
fn rosen_ls_reaches_the_minimum_without_raising_the_cost() {
    rosen::<f64>(1e-7);
    rosen::<f32>(1e-3);
}

fn nan_trials<T: Float>(finite_difference: bool) {
    let start = [T::ZERO, T::ZERO];
    let near = T::EPSILON.sqrt();
    let mut x = start;
    let options = Options::default();
    let mut work = vec![T::ZERO; lm_work_len(2, 2)];
    let residual = |v: &[T], r: &mut [T]| {
        let far = v.iter().zip(start).any(|(a, b)| (*a - *b).abs() > near);
        if far {
            r[0] = T::NAN;
            r[1] = T::NAN;
        } else {
            r[0] = *v.first().unwrap_or(&T::ZERO) - T::from_f64(5.0);
            r[1] = *v.get(1).unwrap_or(&T::ZERO) - T::from_f64(4.0);
        }
    };
    let fit = if finite_difference {
        levenberg_marquardt_fd(residual, &mut x, 2, &options, &mut work).unwrap()
    } else {
        levenberg_marquardt(
            residual,
            |_, j| {
                j[0] = T::ONE;
                j[1] = T::ZERO;
                j[2] = T::ZERO;
                j[3] = T::ONE;
            },
            &mut x,
            2,
            &options,
            &mut work,
        )
        .unwrap()
    };
    assert_eq!(x, start);
    assert!(matches!(fit.stop, Stop::SmallStep | Stop::IterationLimit));
    assert!(fit.iterations > 1);
    assert_eq!(fit.jacobians, 1);
    let n = u32::try_from(start.len()).unwrap();
    assert!(fit.evaluations > 1 + n);
}

/// Route P: a NaN residual at every trial point after the start grows `mu` until the step is small.
#[test]
fn non_finite_trials_keep_the_start_point() {
    nan_trials::<f64>(false);
    nan_trials::<f64>(true);
    nan_trials::<f32>(false);
    nan_trials::<f32>(true);
}
