//! Exact-outcome tests for the Levenberg-Marquardt and robust LM code paths.
use core::cell::Cell;
use ricemath_optim_small::lm::{
    Loss, levenberg_marquardt, levenberg_marquardt_fd, levenberg_marquardt_robust,
    lm_robust_work_len, lm_work_len,
};
use ricemath_optim_small::{Error, Minimum, Options, Stop};

type Res = Result<Minimum<f64>, Error<f64>>;

/// Runs robust LM on `x - a_i * s` (one parameter) and returns the result, the callback calls and `x`.
fn robust(loss: Loss, s: f64, o: &Options<f64>, extra: usize) -> (Res, u32, f64) {
    let a = [0.0, 0.1, 0.2, 3.0];
    let calls = Cell::new(0_u32);
    let r = |x: &[f64], r: &mut [f64]| {
        calls.set(calls.get() + 1);
        for (rk, ak) in r.iter_mut().zip(a) {
            *rk = x[0] - ak * s;
        }
    };
    let j = |_: &[f64], j: &mut [f64]| j.fill(1.0);
    let mut x = [0.0];
    let mut w = vec![0.0; lm_robust_work_len(4, 1) + extra];
    let res = levenberg_marquardt_robust(r, j, loss, s, &mut x, 4, o, &mut w);
    (res, calls.get(), x[0])
}

#[test]
fn start_at_gradient_zero_counts_the_jacobian_calls() {
    let r = |x: &[f64], r: &mut [f64]| r[0] = x[0] - 2.0;
    let o = Options::<f64>::default();
    let mut w = vec![0.0; lm_work_len(1, 1)];
    let mut x = [2.0];
    let fit = levenberg_marquardt(r, |_, j| j[0] = 1.0, &mut x, 1, &o, &mut w).unwrap();
    assert_eq!(
        (
            fit.value,
            fit.iterations,
            fit.evaluations,
            fit.jacobians,
            fit.stop
        ),
        (0.0, 0, 1, 1, Stop::Gradient)
    );
    let r2 = |x: &[f64], r: &mut [f64]| {
        r[0] = x[0] - 1.0;
        r[1] = x[1] - 2.0;
    };
    let mut w = vec![0.0; lm_work_len(2, 2)];
    let mut x = [1.0, 2.0];
    let fit = levenberg_marquardt_fd(r2, &mut x, 2, &o, &mut w).unwrap();
    assert_eq!((fit.iterations, fit.evaluations, fit.jacobians), (0, 3, 1));
}

#[test]
fn accepted_steps_each_add_one_jacobian() {
    let r = |x: &[f64], r: &mut [f64]| r[0] = x[0] - 2.0;
    let o = Options::<f64>::default();
    let mut w = vec![0.0; lm_work_len(1, 1)];
    let mut x = [0.0];
    let fit = levenberg_marquardt(r, |_, j| j[0] = 1.0, &mut x, 1, &o, &mut w).unwrap();
    assert!(fit.jacobians >= 2, "{fit:?}");
    // Every step of this linear problem is accepted: one residual call and one Jacobian each.
    assert_eq!(fit.jacobians, fit.evaluations, "{fit:?}");
    assert!((x[0] - 2.0).abs() < 1e-6);
}

#[test]
fn zero_gain_step_is_rejected() {
    // The residual ignores x, so a step never changes the cost: rho is exactly 0.
    let r = |_: &[f64], r: &mut [f64]| r[0] = 1.0;
    let o = Options::<f64>::default();
    let mut w = vec![0.0; lm_work_len(1, 1)];
    let mut x = [0.0];
    let fit = levenberg_marquardt(r, |_, j| j[0] = 1.0, &mut x, 1, &o, &mut w).unwrap();
    assert_eq!((fit.stop, fit.jacobians, x[0]), (Stop::SmallStep, 1, 0.0));
}

#[test]
fn failed_factorization_with_zero_damping_stays_failed() {
    // J^T J underflows to 0, so mu is 0 and Cholesky fails; mu * nu stays 0 at every pass.
    let r = |_: &[f64], r: &mut [f64]| r[0] = 1.0;
    let mut o = Options::<f64>::default();
    o.max_iter = 5;
    let mut w = vec![0.0; lm_work_len(1, 1)];
    let mut x = [0.0];
    let res = levenberg_marquardt(r, |_, j| j[0] = 1e-200, &mut x, 1, &o, &mut w);
    match res {
        Err(Error::IterationLimit {
            iterations,
            evaluations,
            value,
            ..
        }) => {
            assert_eq!((iterations, evaluations, value), (5, 1, 0.5));
        }
        e => panic!("{e:?}"),
    }
    assert_eq!(x[0], 0.0);
}

#[test]
fn robust_work_length_boundary() {
    let o = Options::<f64>::default();
    let need = lm_robust_work_len(4, 1);
    for extra in [0, 1, 7] {
        assert!(
            robust(Loss::Huber, 1.0, &o, extra).0.is_ok(),
            "extra {extra}"
        );
    }
    let mut x = [0.0];
    let mut w = vec![0.0; need - 1];
    let res = levenberg_marquardt_robust(
        |x: &[f64], r: &mut [f64]| r.fill(x[0]),
        |_: &[f64], j: &mut [f64]| j.fill(1.0),
        Loss::Huber,
        1.0,
        &mut x,
        4,
        &o,
        &mut w,
    );
    match res {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "work"),
        e => panic!("{e:?}"),
    }
}

#[test]
fn robust_pass_limit_and_call_counts() {
    let mut o = Options::<f64>::default();
    o.max_iter = 1;
    let (res, calls, _) = robust(Loss::Cauchy, 1.0, &o, 0);
    match res {
        Err(Error::IterationLimit {
            iterations,
            evaluations,
            ..
        }) => {
            assert_eq!(iterations, 1);
            assert_eq!(evaluations, calls);
        }
        e => panic!("{e:?}"),
    }
    let o = Options::<f64>::default();
    let (res, calls, _) = robust(Loss::Cauchy, 1.0, &o, 0);
    let fit = res.unwrap();
    assert_eq!(fit.evaluations, calls);
    assert!(
        fit.iterations >= 2 && fit.jacobians >= fit.iterations,
        "{fit:?}"
    );
}

#[test]
fn robust_evaluation_budget() {
    for max_evals in 1..=60_u32 {
        let mut o = Options::<f64>::default();
        o.max_evals = max_evals;
        let (res, calls, _) = robust(Loss::Cauchy, 1.0, &o, 0);
        match res {
            Ok(fit) => assert_eq!(fit.evaluations, calls),
            Err(Error::IterationLimit { evaluations, .. }) => assert_eq!(evaluations, calls),
            Err(e) => panic!("max_evals {max_evals}: {e:?}"),
        }
    }
    // The inner solver gets max_evals - evaluations - 1 calls and spends exactly that many.
    let mut o = Options::<f64>::default();
    o.max_evals = 5;
    let (res, calls, _) = robust(Loss::Cauchy, 1.0, &o, 0);
    match res {
        Err(Error::IterationLimit {
            iterations,
            evaluations,
            ..
        }) => {
            assert_eq!((iterations, evaluations, calls), (1, 5, 5));
        }
        e => panic!("{e:?}"),
    }
}

/// The pass count at each tolerance, one hex digit per tolerance (0 means an error result).
fn sweep(s: f64, x_side: bool) -> String {
    (8..=120)
        .map(|e| {
            let t = 10.0_f64.powf(-f64::from(e) / 8.0);
            let mut o = Options::<f64>::default();
            o.xtol_abs = 0.0;
            (o.xtol_rel, o.ftol_rel) = if x_side { (t, 1e300) } else { (1e300, t) };
            let passes = robust(Loss::Cauchy, s, &o, 0)
                .0
                .map_or(0, |fit| fit.iterations);
            char::from_digit(passes, 16).unwrap_or('?')
        })
        .collect()
}

#[test]
fn robust_tolerance_thresholds() {
    // Pass counts of the real code. A wrong operator in either tolerance test moves a step.
    for (s, x_side, want) in PINS {
        assert_eq!(&sweep(*s, *x_side), want, "s {s} x_side {x_side}");
    }
}

const PINS: &[(f64, bool, &str)] = &[
    (
        0.1,
        true,
        "11111122222222233333333444444445555555556666666677777777888888889999999999bbbb999999999bbbbbbbbbccccccbbbbbbbbbbb",
    ),
    (
        0.1,
        false,
        "11111111111111111122222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222",
    ),
    (
        10.0,
        true,
        "22233333333444444445555555566666666777777778888888899999999aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaddddddddddddddddddddddd",
    ),
    (
        10.0,
        false,
        "11122222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222",
    ),
    (
        100.0,
        true,
        "2233333333444444445555555566666666777777778888888899999999aaaaaaaaaaaabbbbaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ),
    (
        100.0,
        false,
        "11122222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222",
    ),
];
