"""Number forms of the Python package: each form of the list is there or named with a reason."""

from __future__ import annotations

import csv
from fractions import Fraction
from pathlib import Path
from typing import Any, cast

import pyrmathoptimsmall as optim
import pytest
from pyrmathoptimsmall import _forms, _functions, _native

ROOT = Path(__file__).resolve().parents[2]


def _rows() -> list[dict[str, str]]:
    with (ROOT / "docs" / "number-forms.tsv").open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def _square(x: float) -> float:
    return (x - 2.0) * (x - 2.0)


def test_each_form_of_the_list_is_here_or_named() -> None:
    """Given docs/number-forms.tsv, when the rows are read, then each form is here or named."""
    named = set(_forms.MISSING)
    for row in _rows():
        name = row["function"]
        if row["f64"] == "yes":
            assert hasattr(optim, name), name
        if row["f32"] == "native" and row["f64"] == "yes":
            assert hasattr(optim, name + "_f32") or name in _other_layers(), name
        if row["ratio"] != "-" or row["integer"] != "-":
            assert name in _forms.FORMS or name in named, f"{name}: form missing, no reason"
    for name, reason in _forms.MISSING.items():
        assert reason.startswith("not in the C library"), name
        assert name in optim.__dict__
    exported = " ".join(vars(optim)["__all__"])
    assert "_ratio" not in exported
    assert "_i64" not in exported


def _other_layers() -> set[str]:
    return {
        "curve_value",
        "curve_value_batch",
        "curve_inverse_batch",
        "curve_gradient",
        "curve_start",
        "curve_fit",
        "curve_covariance",
        "curve_inverse",
        "curve_half_response",
    }


@pytest.mark.parametrize("name", sorted(_forms.FORMS))
def test_forms_agree_with_the_plain_function(name: str) -> None:
    """Given an int and a Fraction, when called, then the forms give the plain bits."""
    function = getattr(optim, name)
    if name == "derivative_richardson":
        args = [(3,), (Fraction(7, 2),), (3.0,), (3.5,)]
    else:
        args = [(0, 5), (Fraction(0), Fraction(5)), (0.0, 5.0), (0, 5.0)]
    results = [function(_square, *a) for a in args]
    assert results[0] == results[1] == results[2] == results[3] or name == "derivative_richardson"
    if name == "derivative_richardson":
        assert results[0] == results[2]
        assert results[1] == results[3]


def test_ratio_form_is_exact_for_a_fraction() -> None:
    """Given 1/3, when golden runs, then it matches the float call that the C ratio rounds to."""
    exact = optim.golden(_square, Fraction(1, 2), 5)
    assert exact.x == pytest.approx(2.0, abs=1e-6)
    assert exact == optim.golden(_square, 0.5, 5.0)


def test_two_to_53_plus_one_is_an_error() -> None:
    """Given 2**53 + 1, when a rounded form gets it, then the result is an error."""
    big = 2**53 + 1
    with pytest.raises(optim.InvalidInputError):
        optim.golden(_square, 0, big)
    with pytest.raises(OverflowError):
        optim.golden(_square, 0.0, big)
    with pytest.raises(OverflowError):
        optim.golden(_square, 0, 2**64)


def test_denominator_zero_is_an_error() -> None:
    """Given a ratio with den 0, when the C ratio form runs, then the result is an error."""
    bad = _native.Ratio(1, 0)
    values = {"f": _square, "a": bad, "b": _native.Ratio(5, 1), "options": None}
    with pytest.raises(optim.InvalidInputError):
        _functions.invoke("golden_ratio", values)
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


def test_value_above_the_f32_range_is_an_error() -> None:
    """Given 1e39, when the f32 form runs, then the result is an error."""
    with pytest.raises((optim.OptimSmallError, OverflowError, ValueError)):
        optim.golden_f32(_square, 0.0, 1e39)


def test_bool_is_refused() -> None:
    """Given a bool, when a function with forms gets it, then it raises TypeError."""
    with pytest.raises(TypeError):
        optim.golden(_square, *(True, 5))
    with pytest.raises(TypeError):
        optim.golden(_square, 0, cast("Any", "5"))


def test_numpy_float32_takes_the_f32_form() -> None:
    """Given numpy.float32 in all, when golden runs, then it gives the f32 form."""
    numpy = pytest.importorskip("numpy")
    a, b = numpy.float32(0), numpy.float32(5)
    assert optim.golden(_square, a, b) == optim.golden_f32(_square, 0.0, 5.0)
