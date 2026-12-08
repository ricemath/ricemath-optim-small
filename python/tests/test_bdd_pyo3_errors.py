"""Given the pyo3 module, verify its exception classes equal those of _errors.py."""

from __future__ import annotations

import importlib
import inspect

import pytest
from pyrmathoptimsmall import _errors
from pyrmathoptimsmall._native import Detail

native = importlib.import_module("pyrmathoptimsmall._native_pyo3")
FIELDS = ["status", "kind", "kind_name", "name", "reason", "position", *vars(_errors)["_BITS"]]
# The crate errors of `raise_sample` as the C library reports them: status, set bits, found,
# index, field and reason (the statuses follow capi/src/lib.rs `error_code`).
SAMPLES = [
    (769, 0, 0, 0, "a", "must be finite"),
    (1281, 0, 0, 0, "max_evals", "must be at least 1"),
    (1, 0, 0, 0, "work", "must hold the simplex and trial points"),
    (2, 2, 1, 0, "", ""),
    (3, 2, 7, 0, "", ""),
    (4, 4, 0, 2, "", ""),
]
STATUSES = [(5, "f", "null"), (773, "x", "null"), (6, "", "p"), (7, "", ""), (9, "q", "z")]


def same(mine: BaseException, sample: tuple[int, int, int, int, str, str]) -> None:
    """Check the class name, message and every field against the ctypes error of `sample`."""
    status, bits, found, index, field, reason = sample
    detail = Detail(code=status, set=bits, found=found, index=index)
    detail.field, detail.reason = field.encode(), reason.encode()
    with pytest.raises(_errors.OptimSmallError) as info:
        _errors.check(status, detail)
    assert type(mine).__name__ == type(info.value).__name__
    assert mine.args == info.value.args
    for name in FIELDS:
        assert getattr(mine, name) == getattr(info.value, name), name


def test_error_classes_match() -> None:
    """Given both modules, each class has the same name, bases, doc and status number."""
    for name, theirs in inspect.getmembers(_errors, inspect.isclass):
        if not issubclass(theirs, Exception):
            continue
        mine = getattr(native, name)
        assert (mine.__name__, mine.__doc__) == (theirs.__name__, theirs.__doc__)
        assert mine.__module__ == "pyrmathoptimsmall._native_pyo3"
        assert [b.__name__ for b in mine.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert all(issubclass(mine, b) for b in theirs.__mro__ if b.__module__ == "builtins")
    numbers = {k: c.__name__ for k, c in vars(native)["_CLASSES"].items()}
    assert numbers == {k: c.__name__ for k, c in vars(_errors)["_CLASSES"].items()}


@pytest.mark.parametrize("index", range(len(SAMPLES)))
def test_status_maps_to_same_class(index: int) -> None:
    """Given a crate error, the pyo3 class, message and fields equal those of the ctypes layer."""
    with pytest.raises(native.OptimSmallError) as info:
        native.raise_sample(index)
    same(info.value, SAMPLES[index])


@pytest.mark.parametrize(("status", "field", "reason"), STATUSES)
def test_c_status_maps_to_same_class(status: int, field: str, reason: str) -> None:
    """Given a C status with no crate error, the pyo3 error equals the ctypes error."""
    with pytest.raises(native.OptimSmallError) as info:
        native.raise_status(status, field, reason)
    same(info.value, (status, 0, 0, 0, field, reason))


def test_no_error_raises_nothing() -> None:
    """Given status zero or an index past the samples, no error is raised."""
    assert native.raise_status(0, "", "") is None
    assert native.raise_sample(len(SAMPLES)) == len(SAMPLES)
