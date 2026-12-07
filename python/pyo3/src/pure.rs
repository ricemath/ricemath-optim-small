//! The pure-math public functions (no Python callback), grouped by crate source module:
//! `linalg` (Cholesky), `covariance` and the workspace lengths. Each takes its slices through the
//! buffer protocol (any other sequence is copied item by item, as the ctypes layer does), runs the
//! crate function with the GIL released, and copies the slices that the ctypes layer copies back.

use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use pyo3::buffer::{Element, PyBuffer};
use pyo3::prelude::*;
use pyo3::types::{PyList, PySlice};
use ricemath_optim_small::{Error, Float, covariance as cv, linalg, lm, nelder_mead, powell};

use super::{exception, fault_of};

/// A float type that the crate and the buffer protocol both take.
trait Num: Float + Element + Send + Sync + 'static {
    /// The value of a Python float, rounded as a C cast rounds it.
    fn of(value: f64) -> Self;
    /// The Python float of the value.
    fn get(self) -> f64;
}

impl Num for f64 {
    fn of(value: f64) -> Self {
        value
    }
    fn get(self) -> f64 {
        self
    }
}

impl Num for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the f32 forms round like C"
    )]
    fn of(value: f64) -> Self {
        value as Self
    }
    fn get(self) -> f64 {
        f64::from(self)
    }
}

/// Reads a slice input: a buffer of item type `T` directly, any other iterable item by item.
fn take<T: Num>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        return buffer.to_vec(obj.py());
    }
    obj.try_iter()?
        .map(|item| Ok(T::of(item?.extract::<f64>()?)))
        .collect()
}

/// Writes a slice back: into a list (as the ctypes layer does) or a writable buffer of type `T`.
fn give<T: Num>(obj: &Bound<'_, PyAny>, values: &[T]) -> PyResult<()> {
    let py = obj.py();
    if obj.is_instance_of::<PyList>() {
        let items = PyList::new(py, values.iter().map(|v| v.get()))?;
        obj.set_item(PySlice::full(py), items)?;
    } else if let Ok(buffer) = PyBuffer::<T>::get(obj)
        && !buffer.readonly()
    {
        buffer.copy_from_slice(py, values)?;
    }
    Ok(())
}

/// Runs crate work without the GIL; maps a crate error or a panic to the ctypes error class.
fn run<T: Num, R: Send>(
    module: &Bound<'_, PyModule>,
    inputs: &[&str],
    work: impl FnOnce() -> Result<R, Error<T>> + Send,
) -> PyResult<R> {
    let result = module.py().detach(|| catch_unwind(AssertUnwindSafe(work)));
    match result {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(exception(module, fault_of(&e, inputs), true)?),
        Err(_) => {
            let fault = (6, "", "the library had an internal error", None, None);
            Err(exception(module, fault, true)?)
        }
    }
}

/// Makes the f64 and the f32 Python function of one generic function.
macro_rules! pair {
    ($double:ident, $single:ident, $generic:ident, ($($arg:ident: $ty:ty),*), $ret:ty) => {
        #[doc = concat!("The f64 form of `", stringify!($double), "`.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        pub fn $double(module: &Bound<'_, PyModule>, $($arg: $ty),*) -> $ret {
            $generic::<f64>(module, $($arg),*)
        }
        #[doc = concat!("The f32 form of `", stringify!($double), "`.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        pub fn $single(module: &Bound<'_, PyModule>, $($arg: $ty),*) -> $ret {
            $generic::<f32>(module, $($arg),*)
        }
    };
}

type Any<'a, 'py> = &'a Bound<'py, PyAny>;

// ---- source module `linalg` ----

fn factor<T: Num>(m: &Bound<'_, PyModule>, a: Any<'_, '_>, n: usize) -> PyResult<()> {
    let mut av = take::<T>(a)?;
    let r = run(m, &["a", "a_len", "n", "detail"], || {
        linalg::cholesky_factor(&mut av, n)
    });
    give(a, &av)?;
    r
}

fn solve<T: Num>(
    m: &Bound<'_, PyModule>,
    l: Any<'_, '_>,
    n: usize,
    b: Any<'_, '_>,
) -> PyResult<()> {
    let lv = take::<T>(l)?;
    let mut bv = take::<T>(b)?;
    let inputs = ["l", "l_len", "n", "b", "b_len", "detail"];
    let r = run(m, &inputs, || linalg::cholesky_solve(&lv, n, &mut bv));
    give(b, &bv)?;
    r
}

fn logdet<T: Num>(m: &Bound<'_, PyModule>, l: Any<'_, '_>, n: usize) -> PyResult<f64> {
    let lv = take::<T>(l)?;
    let inputs = ["l", "l_len", "n", "out", "detail"];
    run(m, &inputs, || linalg::cholesky_logdet(&lv, n)).map(Num::get)
}

fn inverse<T: Num>(
    m: &Bound<'_, PyModule>,
    l: Any<'_, '_>,
    n: usize,
    out: Any<'_, '_>,
) -> PyResult<()> {
    let lv = take::<T>(l)?;
    let mut ov = take::<T>(out)?;
    let inputs = ["l", "l_len", "n", "out", "out_len", "detail"];
    let r = run(m, &inputs, || linalg::cholesky_inverse(&lv, n, &mut ov));
    give(out, &ov)?;
    r
}

fn rank1<T: Num>(
    m: &Bound<'_, PyModule>,
    l: Any<'_, '_>,
    n: usize,
    v: Any<'_, '_>,
) -> PyResult<()> {
    let mut lv = take::<T>(l)?;
    let mut vv = take::<T>(v)?;
    let inputs = ["l", "l_len", "n", "v", "v_len", "detail"];
    let r = run(m, &inputs, || {
        linalg::cholesky_rank1_update(&mut lv, n, &mut vv)
    });
    give(l, &lv)?;
    give(v, &vv)?;
    r
}

pair!(cholesky_factor, cholesky_factor_f32, factor, (a: Any<'_, '_>, n: usize), ());
pair!(cholesky_solve, cholesky_solve_f32, solve, (l: Any<'_, '_>, n: usize, b: Any<'_, '_>), PyResult<()>);
pair!(cholesky_logdet, cholesky_logdet_f32, logdet, (l: Any<'_, '_>, n: usize), PyResult<f64>);
#[rustfmt::skip]
pair!(cholesky_inverse, cholesky_inverse_f32, inverse, (l: Any<'_, '_>, n: usize, out: Any<'_, '_>), PyResult<()>);
#[rustfmt::skip]
pair!(cholesky_rank1_update, cholesky_rank1_update_f32, rank1, (l: Any<'_, '_>, n: usize, v: Any<'_, '_>), PyResult<()>);

// ---- source module `covariance` ----

#[expect(clippy::too_many_arguments, reason = "the C argument list")]
#[expect(clippy::many_single_char_names, reason = "the C argument names")]
fn scaled<T: Num>(
    md: &Bound<'_, PyModule>,
    jac: Any<'_, '_>,
    m: usize,
    n: usize,
    cost: f64,
    cov: Any<'_, '_>,
    work: Any<'_, '_>,
) -> PyResult<()> {
    let jv = take::<T>(jac)?;
    let mut cvv = take::<T>(cov)?;
    let mut wv = take::<T>(work)?;
    let inputs = [
        "jac", "jac_len", "m", "n", "cost", "cov", "cov_len", "work", "work_len", "detail",
    ];
    let r = run(md, &inputs, || {
        cv::covariance(&jv, m, n, T::of(cost), &mut cvv, &mut wv)
    });
    give(jac, &jv)?;
    give(cov, &cvv)?;
    give(work, &wv)?;
    r
}

#[expect(clippy::many_single_char_names, reason = "the C argument names")]
fn unscaled<T: Num>(
    md: &Bound<'_, PyModule>,
    jac: Any<'_, '_>,
    m: usize,
    n: usize,
    cov: Any<'_, '_>,
    work: Any<'_, '_>,
) -> PyResult<()> {
    let jv = take::<T>(jac)?;
    let mut cvv = take::<T>(cov)?;
    let mut wv = take::<T>(work)?;
    let inputs = [
        "jac", "jac_len", "m", "n", "cov", "cov_len", "work", "work_len", "detail",
    ];
    let r = run(md, &inputs, || {
        cv::covariance_unscaled(&jv, m, n, &mut cvv, &mut wv)
    });
    give(jac, &jv)?;
    give(cov, &cvv)?;
    give(work, &wv)?;
    r
}

fn errors<T: Num>(
    m: &Bound<'_, PyModule>,
    cov: Any<'_, '_>,
    n: usize,
    se: Any<'_, '_>,
) -> PyResult<()> {
    let cvv = take::<T>(cov)?;
    let mut sv = take::<T>(se)?;
    let inputs = ["cov", "cov_len", "n", "se", "se_len", "detail"];
    let r = run(m, &inputs, || cv::standard_errors(&cvv, n, &mut sv));
    give(cov, &cvv)?;
    give(se, &sv)?;
    r
}

fn correlate<T: Num>(
    m: &Bound<'_, PyModule>,
    cov: Any<'_, '_>,
    n: usize,
    corr: Any<'_, '_>,
) -> PyResult<()> {
    let cvv = take::<T>(cov)?;
    let mut rv = take::<T>(corr)?;
    let inputs = ["cov", "cov_len", "n", "corr", "corr_len", "detail"];
    let r = run(m, &inputs, || cv::correlation(&cvv, n, &mut rv));
    give(cov, &cvv)?;
    give(corr, &rv)?;
    r
}

#[rustfmt::skip]
pair!(covariance, covariance_f32, scaled, (jac: Any<'_, '_>, m: usize, n: usize, cost: f64, cov: Any<'_, '_>, work: Any<'_, '_>), PyResult<()>);
#[rustfmt::skip]
pair!(covariance_unscaled, covariance_unscaled_f32, unscaled, (jac: Any<'_, '_>, m: usize, n: usize, cov: Any<'_, '_>, work: Any<'_, '_>), PyResult<()>);
#[rustfmt::skip]
pair!(standard_errors, standard_errors_f32, errors, (cov: Any<'_, '_>, n: usize, se: Any<'_, '_>), PyResult<()>);
#[rustfmt::skip]
pair!(correlation, correlation_f32, correlate, (cov: Any<'_, '_>, n: usize, corr: Any<'_, '_>), PyResult<()>);

// ---- workspace lengths (source modules `nelder_mead`, `powell`, `lm`) ----

const fn nm_len<T: Num>(_m: &Bound<'_, PyModule>, n: usize) -> usize {
    nelder_mead::nelder_mead_work_len(n)
}

const fn powell_len<T: Num>(_m: &Bound<'_, PyModule>, n: usize) -> usize {
    powell::powell_work_len(n)
}

const fn lm_len<T: Num>(_md: &Bound<'_, PyModule>, m: usize, n: usize) -> usize {
    lm::lm_work_len(m, n)
}

const fn robust_len<T: Num>(_md: &Bound<'_, PyModule>, m: usize, n: usize) -> usize {
    lm::lm_robust_work_len(m, n)
}

pair!(nelder_mead_work_len, nelder_mead_work_len_f32, nm_len, (n: usize), usize);
pair!(powell_work_len, powell_work_len_f32, powell_len, (n: usize), usize);
pair!(lm_work_len, lm_work_len_f32, lm_len, (m: usize, n: usize), usize);
pair!(lm_robust_work_len, lm_robust_work_len_f32, robust_len, (m: usize, n: usize), usize);

/// Adds every function of this file to the module.
pub fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),*) => { $(module.add_function(wrap_pyfunction!($f, module)?)?;)* };
    }
    add!(
        cholesky_factor,
        cholesky_factor_f32,
        cholesky_solve,
        cholesky_solve_f32,
        cholesky_logdet,
        cholesky_logdet_f32,
        cholesky_inverse,
        cholesky_inverse_f32,
        cholesky_rank1_update,
        cholesky_rank1_update_f32,
        covariance,
        covariance_f32,
        covariance_unscaled,
        covariance_unscaled_f32,
        standard_errors,
        standard_errors_f32,
        correlation,
        correlation_f32,
        nelder_mead_work_len,
        nelder_mead_work_len_f32,
        powell_work_len,
        powell_work_len_f32,
        lm_work_len,
        lm_work_len_f32,
        lm_robust_work_len,
        lm_robust_work_len_f32
    );
    Ok(())
}
