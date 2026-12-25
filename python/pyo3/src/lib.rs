//! The pyo3 module `pyrmathoptimsmall._native_pyo3`: the exception classes of
//! `python/pyrmathoptimsmall/_errors.py` (same names, bases, fields and status numbers), and the map
//! from each crate error to the class that the ctypes layer raises for the same C status.

use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_optim_small::Error;

mod keep;
mod pure;

/// The subclasses in the order of `_errors.py`: name, kind, built-in base and doc text.
#[rustfmt::skip]
const CLASSES: [(&str, i32, &str, &str); 7] = [
    ("InvalidInputError", 1, "ValueError", "an input is not valid."),
    ("NonFiniteValueError", 2, "ArithmeticError", "a value is not finite."),
    ("IterationLimitError", 3, "ArithmeticError", "the iteration or evaluation limit was reached."),
    ("NotPositiveDefiniteError", 4, "ArithmeticError", "the matrix is not positive definite."),
    ("NullPointerError", 5, "ValueError", "a required pointer was null."),
    ("PanicError", 6, "RuntimeError", "the library had an internal error."),
    ("UnknownError", 7, "RuntimeError", "an error of an unknown kind."),
];

/// The C names of the status kinds 0 to 7 (`rm_optimsmall_error_kind_name`).
#[rustfmt::skip]
const KIND_NAMES: [&str; 8] = [
    "ok", "invalid_input", "non_finite_value", "iteration_limit", "not_positive_definite",
    "null_pointer", "panic", "unknown_error",
];

/// The C argument names of a scalar export; the samples name them.
const SAMPLE_INPUTS: [&str; 7] = ["f", "ctx", "a", "b", "options", "out", "detail"];

/// The option names that the C library reports at the `options` argument.
const OPTIONS: [&str; 7] = [
    "xtol_abs",
    "xtol_rel",
    "ftol_abs",
    "ftol_rel",
    "gtol",
    "max_iter",
    "max_evals",
];

/// A C failure: encoded status (kind in the low byte, input position + 1 above it), field name,
/// reason, and the found and index detail numbers when set.
type Fault<'a> = (i32, &'a str, &'a str, Option<u64>, Option<u64>);

/// The C fault of a crate error; `inputs` are the C argument names in order.
fn fault_of<T>(e: &Error<T>, inputs: &[&str]) -> Fault<'static> {
    match e {
        Error::InvalidInput { name, reason } => {
            let at = if OPTIONS.contains(name) {
                "options"
            } else {
                name
            };
            let k = inputs
                .iter()
                .position(|&s| s == at)
                .and_then(|k| i32::try_from(k).ok());
            let status = k.map_or(1, |k| (k + 1) * 256 + 1);
            (status, name, reason, None, None)
        }
        Error::NonFiniteValue { evaluations } => (2, "", "", Some(u64::from(*evaluations)), None),
        Error::IterationLimit { iterations, .. } => (3, "", "", Some(u64::from(*iterations)), None),
        Error::NotPositiveDefinite { column } => (4, "", "", None, u64::try_from(*column).ok()),
        _ => (7, "", "", None, None),
    }
}

/// Makes the Python exception of a fault, with the fields of `OptimSmallError`. With `shared`,
/// the classes come from the module set as `_ERRORS` (the package sets `_errors.py` there, so
/// both layers raise the same classes); otherwise, and when it is not set, from this module.
fn exception(module: &Bound<'_, PyModule>, fault: Fault<'_>, shared: bool) -> PyResult<PyErr> {
    let (status, field, reason, found, index) = fault;
    let kind = status & 255;
    let source = match module.getattr("_ERRORS") {
        Ok(errors) if shared && !errors.is_none() => errors,
        _ => module.clone().into_any(),
    };
    let class = match source.getattr("_CLASSES")?.get_item(kind) {
        Ok(class) => class,
        Err(_) => source.getattr("UnknownError")?,
    };
    let kind_name = usize::try_from(kind).ok().and_then(|k| KIND_NAMES.get(k));
    let kind_name = kind_name.copied().unwrap_or("unknown");
    let message = format!("{kind_name}: {field}: {reason}");
    let error = class.call_method1("__new__", (&class, message))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", field)?;
    error.setattr("reason", reason)?;
    error.setattr("position", (status >= 256).then_some((status >> 8) - 1))?;
    error.setattr("found", found)?;
    error.setattr("index", index)?;
    for name in ["expected", "expected_value", "found_value"] {
        error.setattr(name, None::<u64>)?;
    }
    Ok(PyErr::from_value(error))
}

/// The sample crate errors of `raise_sample`.
#[rustfmt::skip]
fn sample(index: usize) -> Option<Error<f64>> {
    Some(match index {
        0 => Error::InvalidInput { name: "a", reason: "must be finite" },
        1 => Error::InvalidInput { name: "max_evals", reason: "must be at least 1" },
        2 => Error::InvalidInput { name: "work", reason: "must hold the simplex and trial points" },
        3 => Error::NonFiniteValue { evaluations: 1 },
        4 => Error::IterationLimit { x: 0.5, value: 0.25, iterations: 7, evaluations: 9 },
        5 => Error::NotPositiveDefinite { column: 2 },
        _ => return None,
    })
}

/// Raises the Python error of sample crate error `index`; returns the index past the end.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_sample(module: &Bound<'_, PyModule>, index: usize) -> PyResult<usize> {
    match sample(index) {
        Some(e) => Err(exception(module, fault_of(&e, &SAMPLE_INPUTS), false)?),
        None => Ok(index),
    }
}

/// Raises the Python error of a C status with no crate error (null pointer, panic, unknown).
#[pyfunction]
#[pyo3(pass_module)]
fn raise_status(m: &Bound<'_, PyModule>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(exception(m, (status, field, reason, None, None), false)?)
}

/// Makes one exception class with `type(name, bases, {"__doc__": doc, "__module__": ...})`.
fn class<'p>(
    py: Python<'p>,
    name: &str,
    bases: &Bound<'p, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'p, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", "pyrmathoptimsmall._native_pyo3")?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmathoptimsmall._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let doc = "A C call failed; `status` is the encoded code, `detail` the C detail struct.";
    let bases = PyTuple::new(py, [py.get_type::<PyException>()])?;
    let root = class(py, "OptimSmallError", &bases, doc)?;
    module.add("OptimSmallError", &root)?;
    let builtins = PyModule::import(py, "builtins")?;
    let classes = PyDict::new(py);
    for (name, kind, base, doc) in CLASSES {
        let bases = PyTuple::new(py, [root.clone(), builtins.getattr(base)?])?;
        let made = class(py, name, &bases, &format!("Kind {kind}: {doc}"))?;
        module.add(name, &made)?;
        if kind < 7 {
            classes.set_item(kind, made)?;
        }
    }
    module.add("_CLASSES", classes)?;
    module.add("_ERRORS", py.None())?;
    module.add_function(wrap_pyfunction!(raise_sample, module)?)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    pure::add(module)
}

#[cfg(test)]
mod tests {
    use super::{Error, SAMPLE_INPUTS, fault_of};

    #[test]
    fn encodes_like_the_c_library() {
        let status =
            |name| fault_of::<f64>(&Error::InvalidInput { name, reason: "r" }, &SAMPLE_INPUTS).0;
        assert_eq!([status("a"), status("zz"), status("gtol")], [769, 1, 1281]);
        let e: Error<f64> = Error::NotPositiveDefinite { column: 3 };
        assert_eq!(fault_of(&e, &SAMPLE_INPUTS).4, Some(3));
    }
}
