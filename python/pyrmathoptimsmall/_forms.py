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

for _name in FORMS:
    _kinds = _native.PROTOTYPES[_name].split()
    for _suffix, _kind in (("ratio", "r"), ("i64", "i64")):
        _functions.add_form(
            _name, f"{_name}_{_suffix}", " ".join(_kind if k == "t" else k for k in _kinds)
        )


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


def _mixed(name: str, params: tuple[str, ...], values: dict[str, Any]) -> dict[str, Any]:
    """Return `values` with each int checked and each Fraction rounded, for the plain form."""
    result = values.copy()
    for p in params:
        v = values[p]
        if isinstance(v, int):
            result[p] = _checked_float(v)
        elif isinstance(v, Fraction):
            result[p] = float(v)
        elif not isinstance(v, float):
            message = f"{name}: the real arguments are of types that have no form"
            raise TypeError(message)
    return result


def _exact(name: str, params: tuple[str, ...], values: dict[str, Any]) -> object:
    """Call the ratio form (a Fraction is there) or the integer form (only int)."""
    reals = [values[p] for p in params]
    if any(isinstance(v, Fraction) for v in reals):
        values.update({p: _ratio(values[p]) for p in params})
        return _functions.invoke(f"{name}_ratio", values)
    for p, v in zip(params, reals, strict=True):
        _ratio(v)
        values[p] = int(v)
    return _functions.invoke(f"{name}_i64", values)


def _dispatch(
    name: str, plain: Callable[..., Any], single: Callable[..., Any]
) -> Callable[..., Any]:
    params = FORMS[name]
    signature = plain.__signature__  # type: ignore[attr-defined]

    @wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = dict(bound.arguments)
        reals = [values[p] for p in params]
        if any(isinstance(v, bool) for v in reals):
            message = f"{name}: a bool is not a real number here"
            raise TypeError(message)
        if all(_is_f32(v) for v in reals):
            return single(**{**values, **{p: float(values[p]) for p in params}})
        exact = [isinstance(v, int | Fraction) for v in reals]
        if not any(exact):
            return plain(**values)
        if all(exact):
            return _exact(name, params, values)
        return plain(**_mixed(name, params, values))

    return function


def apply(public: dict[str, Callable[..., Any]]) -> dict[str, Callable[..., Any]]:
    """Return `public` with the form-aware functions in place of the plain ones."""
    result = public.copy()
    for name in FORMS:
        result[name] = _dispatch(name, public[name], public[name + "_f32"])
    return result
