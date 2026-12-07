//! The pyo3 module `pyrmoptimsmall._native_pyo3`.
//!
//! It holds the exception classes of `python/pyrmoptimsmall/_errors.py` (same names, bases,
//! fields and status numbers) and maps each error of the crate to the class that the ctypes
//! layer raises for the same C status.

use pyo3::exceptions::{PyArithmeticError, PyException, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_optim_small::Error;

/// The name of the module, as Python imports it.
const MODULE: &str = "pyrmoptimsmall._native_pyo3";

/// The status kinds of the C library.
const INVALID_INPUT: i32 = 1;
/// A value is not finite.
const NON_FINITE_VALUE: i32 = 2;
/// The iteration or evaluation limit was reached.
const ITERATION_LIMIT: i32 = 3;
/// The matrix is not positive definite.
const NOT_POSITIVE_DEFINITE: i32 = 4;
/// An error of an unknown kind.
const UNKNOWN_ERROR: i32 = 7;

/// The presence bits of the detail numbers, in the order of `_errors._BITS`.
const BITS: [(&str, u32); 5] = [
    ("expected", 1),
    ("found", 2),
    ("index", 4),
    ("expected_value", 8),
    ("found_value", 16),
];

/// The subclasses: name, kind, Python base and doc, in the order of `_errors.py`.
const CLASSES: [(&str, i32, Base, &str); 7] = [
    (
        "InvalidInputError",
        1,
        Base::Value,
        "Kind 1: an input is not valid.",
    ),
    (
        "NonFiniteValueError",
        2,
        Base::Arithmetic,
        "Kind 2: a value is not finite.",
    ),
    (
        "IterationLimitError",
        3,
        Base::Arithmetic,
        "Kind 3: the iteration or evaluation limit was reached.",
    ),
    (
        "NotPositiveDefiniteError",
        4,
        Base::Arithmetic,
        "Kind 4: the matrix is not positive definite.",
    ),
    (
        "NullPointerError",
        5,
        Base::Value,
        "Kind 5: a required pointer was null.",
    ),
    (
        "PanicError",
        6,
        Base::Runtime,
        "Kind 6: the library had an internal error.",
    ),
    (
        "UnknownError",
        7,
        Base::Runtime,
        "Kind 7: an error of an unknown kind.",
    ),
];

/// The built-in second base of a subclass.
#[derive(Clone, Copy, Debug)]
enum Base {
    /// `ValueError`.
    Value,
    /// `ArithmeticError`.
    Arithmetic,
    /// `RuntimeError`.
    Runtime,
}

/// The C error detail of one failure: the encoded status, the names and the set numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fault<'a> {
    /// The encoded status: kind in the low byte, input position + 1 above it.
    status: i32,
    /// The core field name.
    field: &'a str,
    /// The reason text.
    reason: &'a str,
    /// The observed count, when set.
    found: Option<u64>,
    /// The failed index, when set.
    index: Option<u64>,
}

/// The C name of the kind of a status (`rm_optimsmall_error_kind_name`).
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        1 => "invalid_input",
        2 => "non_finite_value",
        3 => "iteration_limit",
        4 => "not_positive_definite",
        5 => "null_pointer",
        6 => "panic",
        7 => "unknown_error",
        _ => "unknown",
    }
}

/// Encodes a kind and the position of `name` in `inputs`, as the C library does.
fn position(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|&s| s == name)
        .and_then(|k| {
            i32::try_from(k)
                .ok()?
                .checked_add(1)?
                .checked_mul(256)?
                .checked_add(kind)
        })
        .unwrap_or(kind)
}

/// The C fault of a crate error; `inputs` are the C argument names in order.
fn fault_of<T>(e: &Error<T>, inputs: &[&str]) -> Fault<'static> {
    let mut fault = Fault {
        status: UNKNOWN_ERROR,
        field: "",
        reason: "",
        found: None,
        index: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            let at = match *name {
                "xtol_abs" | "xtol_rel" | "ftol_abs" | "ftol_rel" | "gtol" | "max_iter"
                | "max_evals" => "options",
                other => other,
            };
            fault.status = position(INVALID_INPUT, at, inputs);
            fault.field = name;
            fault.reason = reason;
        }
        Error::NonFiniteValue { evaluations } => {
            fault.status = NON_FINITE_VALUE;
            fault.found = Some(u64::from(*evaluations));
        }
        Error::IterationLimit { iterations, .. } => {
            fault.status = ITERATION_LIMIT;
            fault.found = Some(u64::from(*iterations));
        }
        Error::NotPositiveDefinite { column } => {
            fault.status = NOT_POSITIVE_DEFINITE;
            fault.index = u64::try_from(*column).ok();
        }
        _ => {}
    }
    fault
}

/// Makes the Python exception of a fault, with the fields of `OptimSmallError`.
fn exception(module: &Bound<'_, PyModule>, fault: &Fault<'_>) -> PyResult<PyErr> {
    let kind = fault.status & 255;
    let classes = module.getattr("_CLASSES")?;
    let class = match classes.get_item(kind) {
        Ok(class) => class,
        Err(_) => module.getattr("UnknownError")?,
    };
    let kind_name = kind_name(kind);
    let message = format!("{kind_name}: {}: {}", fault.field, fault.reason);
    let error = class.call1((message,))?;
    error.setattr("status", fault.status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", fault.field)?;
    error.setattr("reason", fault.reason)?;
    let position = if fault.status >= 256 {
        Some((fault.status >> 8) - 1)
    } else {
        None
    };
    error.setattr("position", position)?;
    for (field, _) in BITS {
        let value = match field {
            "found" => fault.found,
            "index" => fault.index,
            _ => None,
        };
        error.setattr(field, value)?;
    }
    Ok(PyErr::from_value(error))
}

/// Returns the Python error of a crate error, as the ctypes layer raises it for the same status.
fn to_pyerr<T>(module: &Bound<'_, PyModule>, e: &Error<T>, inputs: &[&str]) -> PyErr {
    exception(module, &fault_of(e, inputs)).unwrap_or_else(|err| err)
}

/// The sample crate errors of `_raise_sample`, with the argument names of a scalar C export.
fn sample(index: usize) -> Option<Error<f64>> {
    let samples = [
        Error::InvalidInput {
            name: "a",
            reason: "must be finite",
        },
        Error::InvalidInput {
            name: "max_evals",
            reason: "must be at least 1",
        },
        Error::InvalidInput {
            name: "work",
            reason: "must hold the simplex and trial points",
        },
        Error::NonFiniteValue { evaluations: 1 },
        Error::IterationLimit {
            x: 0.5,
            value: 0.25,
            iterations: 7,
            evaluations: 9,
        },
        Error::NotPositiveDefinite { column: 2 },
    ];
    samples.get(index).copied()
}

/// The C argument names of a scalar export; the samples name them.
const SAMPLE_INPUTS: [&str; 7] = ["f", "ctx", "a", "b", "options", "out", "detail"];

/// Raises the Python error of sample crate error `index`; returns the count past the end.
#[pyfunction]
#[pyo3(pass_module, name = "_raise_sample")]
fn raise_sample(module: &Bound<'_, PyModule>, index: usize) -> PyResult<usize> {
    match sample(index) {
        Some(e) => Err(to_pyerr(module, &e, &SAMPLE_INPUTS)),
        None => Ok(index),
    }
}

/// Raises the Python error of a C status with no crate error (null pointer, panic, unknown).
#[pyfunction]
#[pyo3(pass_module, name = "_raise_status")]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    let fault = Fault {
        status,
        field,
        reason,
        found: None,
        index: None,
    };
    Err(exception(module, &fault)?)
}

/// Makes one exception class with `type(name, bases, {"__doc__": doc, "__module__": MODULE})`.
fn class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmoptimsmall._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let root = class(
        py,
        "OptimSmallError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        "A C call failed; `status` is the encoded code, `detail` the C detail struct.",
    )?;
    module.add("OptimSmallError", &root)?;
    let classes = PyDict::new(py);
    for (name, kind, base, doc) in CLASSES {
        let second = match base {
            Base::Value => py.get_type::<PyValueError>(),
            Base::Arithmetic => py.get_type::<PyArithmeticError>(),
            Base::Runtime => py.get_type::<PyRuntimeError>(),
        };
        let bases = PyTuple::new(py, [root.clone(), second.into_any()])?;
        let made = class(py, name, &bases, doc)?;
        module.add(name, &made)?;
        if kind != UNKNOWN_ERROR {
            classes.set_item(kind, made)?;
        }
    }
    module.add("_CLASSES", classes)?;
    module.add_function(wrap_pyfunction!(raise_sample, module)?)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Error, fault_of, kind_name, position};

    #[test]
    fn encodes_like_the_c_library() {
        let inputs = ["f", "ctx", "a", "b", "options", "out", "detail"];
        assert_eq!(position(1, "a", &inputs), 769);
        assert_eq!(position(1, "zz", &inputs), 1);
        let e: Error<f64> = Error::InvalidInput {
            name: "gtol",
            reason: "r",
        };
        assert_eq!(fault_of(&e, &inputs).status, 1281);
        let e: Error<f64> = Error::NotPositiveDefinite { column: 3 };
        assert_eq!(fault_of(&e, &inputs).index, Some(3));
        assert_eq!(kind_name(9), "unknown");
    }
}
