"""Given the pyo3 module, verify its exception classes equal those of _errors.py."""

from __future__ import annotations

import inspect

import pytest
from pyrmoptimsmall import _errors, _native_pyo3
from pyrmoptimsmall._native import Detail

NAMES = [
    "OptimSmallError",
    "InvalidInputError",
    "NonFiniteValueError",
    "IterationLimitError",
    "NotPositiveDefiniteError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
FIELDS = [
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
]
# The crate errors of `_raise_sample`, as the C library reports them: status, set bits, found,
# index, field and reason (the statuses follow capi/src/lib.rs `error_code`).
SAMPLES = [
    (769, 0, 0, 0, "a", "must be finite"),
    (1281, 0, 0, 0, "max_evals", "must be at least 1"),
    (1, 0, 0, 0, "work", "must hold the simplex and trial points"),
    (2, 2, 1, 0, "", ""),
    (3, 2, 7, 0, "", ""),
    (4, 4, 0, 2, "", ""),
]


def ctypes_error(sample: tuple[int, int, int, int, str, str]) -> _errors.OptimSmallError:
    """Return the error that the ctypes layer raises for one C status and detail."""
    status, bits, found, index, field, reason = sample
    detail = Detail(code=status, set=bits, found=found, index=index)
    detail.field = field.encode()
    detail.reason = reason.encode()
    with pytest.raises(_errors.OptimSmallError) as info:
        _errors.check(status, detail)
    return info.value


def same(pyo3_error: BaseException, ctypes: BaseException) -> None:
    """Check class name, message and every field."""
    assert type(pyo3_error).__name__ == type(ctypes).__name__
    assert str(pyo3_error) == str(ctypes)
    assert pyo3_error.args == ctypes.args
    for field in FIELDS:
        assert getattr(pyo3_error, field) == getattr(ctypes, field), field


def test_error_classes_match() -> None:
    """Given both modules, each class has the same name, bases, doc and status number."""
    ctypes_names = [
        n for n, c in inspect.getmembers(_errors, inspect.isclass) if issubclass(c, Exception)
    ]
    assert sorted(ctypes_names) == sorted(NAMES)
    for name in NAMES:
        mine, theirs = getattr(_native_pyo3, name), getattr(_errors, name)
        assert mine.__name__ == theirs.__name__
        assert mine.__module__ == "pyrmoptimsmall._native_pyo3"
        assert [b.__name__ for b in mine.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert mine.__doc__ == theirs.__doc__
        assert issubclass(mine, _native_pyo3.OptimSmallError)
        for base in theirs.__mro__:
            if base.__module__ == "builtins":
                assert issubclass(mine, base)
    numbers = {k: c.__name__ for k, c in _native_pyo3._CLASSES.items()}  # noqa: SLF001
    assert numbers == {k: c.__name__ for k, c in _errors._CLASSES.items()}  # noqa: SLF001


@pytest.mark.parametrize("index", range(len(SAMPLES)))
def test_status_maps_to_same_class(index: int) -> None:
    """Given a crate error, the pyo3 class, message and fields equal those of the ctypes layer."""
    with pytest.raises(_native_pyo3.OptimSmallError) as info:
        _native_pyo3._raise_sample(index)  # noqa: SLF001
    same(info.value, ctypes_error(SAMPLES[index]))


def test_sample_past_end_raises_nothing() -> None:
    """Given an index past the samples, no error is raised."""
    assert _native_pyo3._raise_sample(len(SAMPLES)) == len(SAMPLES)  # noqa: SLF001


@pytest.mark.parametrize(
    ("status", "field", "reason"),
    [
        (5, "f", "the pointer is null"),
        (773, "x", "the pointer is null"),
        (6, "", "the library had an internal error"),
        (7, "", ""),
        (9, "q", "z"),
        (1537, "work", "must hold the simplex and trial points"),
    ],
)
def test_c_status_maps_to_same_class(status: int, field: str, reason: str) -> None:
    """Given a C status with no crate error, the pyo3 error equals the ctypes error."""
    with pytest.raises(_native_pyo3.OptimSmallError) as info:
        _native_pyo3._raise_status(status, field, reason)  # noqa: SLF001
    same(info.value, ctypes_error((status, 0, 0, 0, field, reason)))


def test_status_zero_raises_nothing() -> None:
    """Given status zero, no error is raised by either layer."""
    assert _native_pyo3._raise_status(0, "", "") is None  # noqa: SLF001
    assert _errors.check(0, Detail()) is None
