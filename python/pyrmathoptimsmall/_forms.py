"""Number forms: one public name looks at the types of its real arguments.

The table `FORMS` names each function that has a ratio and an integer form in the C library
(`docs/number-forms.tsv` decides which). The ratio and integer functions are added to the
tables of `_functions` from the same row, so no wrapper is written for each function.
"""

from __future__ import annotations

import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING, Any

from . import _functions, _native

if TYPE_CHECKING:
    from collections.abc import Callable

# function: the parameters that take a real number in the ratio and integer forms.
FORMS = {
    "bracket_min": ("a", "b"),
    "brent_min": ("a", "b"),
    "golden": ("a", "b"),
    "derivative_richardson": ("x",),
}
# Functions that the list marks with a ratio form but the C library has not: name, reason.
MISSING = {
    "jacobian_fd": "not in the C library: the argument is a list",
}
_INT64 = 2**63
_EXACT_FLOAT = 2**53

for _name, _params in FORMS.items():
    _row = _functions._TABLE[_name]  # noqa: SLF001
    kinds = _native.PROTOTYPES[_name].split()
    for _suffix, _kind in (("ratio", "r"), ("i64", "i64")):
        _key = f"{_name}_{_suffix}"
        _functions._TABLE[_key] = _row  # noqa: SLF001
        _native.PROTOTYPES[_key] = " ".join(_kind if k == "t" else k for k in kinds)


def _ratio(value: int | Fraction) -> _native.Ratio:
    fraction = Fraction(value)
    if not (-_INT64 <= fraction.numerator < _INT64 and fraction.denominator < _INT64):
        message = f"{value!r} does not fit an exact ratio of 64-bit integers"
        raise OverflowError(message)
    return _native.Ratio(fraction.numerator, fraction.denominator)


def _checked_float(value: int) -> float:
    if abs(value) > _EXACT_FLOAT:
        message = f"{value!r} is an integer that a float cannot hold (more than 2**53)"
        raise OverflowError(message)
    return float(value)


def _is_f32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _dispatch(name: str, plain: Callable[..., Any], single: Callable[..., Any]) -> Callable[..., Any]:
    params = FORMS[name]
    signature = plain.__signature__  # type: ignore[attr-defined]

    @wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = dict(bound.arguments)
        reals = [values[p] for p in params]
        if any(isinstance(v, bool) for v in reals):
            message = f"{name}: a bool is not a real number here"
            raise TypeError(message)
        if all(_is_f32(v) for v in reals):
            values.update({p: float(values[p]) for p in params})
            return single(**values)
        exact = [isinstance(v, int | Fraction) for v in reals]
        if not any(exact):
            return plain(**values)
        if all(isinstance(v, float) or e for v, e in zip(reals, exact, strict=True)) and not all(
            exact
        ):
            for p, v, e in zip(params, reals, exact, strict=True):
                values[p] = _checked_float(v) if e and isinstance(v, int) else v
            if any(isinstance(v, Fraction) for v in reals):
                message = f"{name}: a Fraction beside a float has no exact form"
                raise TypeError(message)
            return plain(**values)
        if not all(exact):
            message = f"{name}: the real arguments are of types that have no form"
            raise TypeError(message)
        if any(isinstance(v, Fraction) for v in reals):
            values.update({p: _ratio(values[p]) for p in params})
            return _functions._invoke(f"{name}_ratio", values, single=False)  # noqa: SLF001
        for v in reals:
            _ratio(v)
        return _functions._invoke(f"{name}_i64", values, single=False)  # noqa: SLF001

    return function


def apply(public: dict[str, Callable[..., Any]]) -> dict[str, Callable[..., Any]]:
    """Return `public` with the form-aware functions in place of the plain ones."""
    result = dict(public)
    for name in FORMS:
        result[name] = _dispatch(name, public[name], public[name + "_f32"])
    return result
