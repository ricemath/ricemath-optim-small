"""Least squares with non-negative or bounded unknowns, over the C library.

`nnls(a, b)` returns `(x, residual_norm)`, as `scipy.optimize.nnls` does.
"""

from __future__ import annotations

import ctypes as c
import importlib
import inspect
from itertools import chain
from typing import TYPE_CHECKING, Any

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


# A value of a type that NumPy may or may not provide; the alias keeps the signatures short.
Dyn = Any


def _lib(name: str, *, single: bool, restype: Dyn = c.c_int32) -> Dyn:
    function = getattr(_native.LIB, "rm_optimsmall_" + name + ("_f32" if single else ""))
    function.restype = restype
    return function


def _rows(a: Dyn) -> list[list[float]]:
    """Read a 2-D NumPy array or a sequence of rows into a list of lists."""
    rows = a.tolist() if hasattr(a, "tolist") else [list(r) for r in a]
    if any(len(r) != len(rows[0]) for r in rows):
        message = "a: the rows have different lengths"
        raise ValueError(message)
    return rows


def _vector(v: Dyn) -> list[float]:
    return [float(e) for e in (v.tolist() if hasattr(v, "tolist") else v)]


def _array(t: Dyn, values: Sequence[float]) -> Dyn:
    return (t * len(values))(*values)


def _like(a: Dyn, values: list) -> Dyn:
    """Give a NumPy array back when the input was one, else a list."""
    if hasattr(a, "tolist"):
        return importlib.import_module("numpy").asarray(values)
    return values


def _call(
    name: str,
    problem: tuple[Dyn, Dyn, tuple[list[float], ...]],
    tail: tuple = (),
    *,
    single: bool,
) -> tuple[list[float], float]:
    a, b, extra = problem
    t = c.c_float if single else c.c_double
    rows = _rows(a)
    m, n = len(rows), len(rows[0]) if rows else 0
    flat = list(chain.from_iterable(rows))
    bv = _vector(b)
    work_rows = m + 1 if name == "nnls_with_sum_constraint" else m
    work = (t * nnls_work_len(work_rows, n))()
    x = (t * n)()
    keep = [_array(t, flat), _array(t, bv), *(_array(t, e) for e in extra)]
    a_c, b_c, *e_c = keep
    z = c.c_size_t
    arrays: list[Dyn] = [a_c, z(len(flat)), z(m), z(n), b_c, z(len(bv))]
    for e, ec in zip(extra, e_c, strict=True):
        arrays += [ec, z(len(e))]
    arrays += [*tail, x, z(n), work, z(len(work))]
    r, it, free = t(), c.c_uint32(), c.c_size_t()
    detail = _native.Detail()
    function = _lib(name, single=single)
    code = function(*arrays, c.byref(r), c.byref(it), c.byref(free), c.byref(detail))
    check(code, detail)
    return list(x), r.value


_NAMES = {
    "nnls": ["a", "b"],
    "nnls_weighted": ["a", "b", "sigma"],
    "bounded_least_squares": ["a", "b", "lower", "upper"],
    "nnls_with_sum_constraint": ["a", "b", "total"],
}


def _signature(names: list[str]) -> inspect.Signature:
    return inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in names]
    )


def _make(name: str, *, single: bool, extra_count: int, total: bool = False) -> Callable:
    def function(a: Dyn, b: Dyn, *extra: Dyn) -> tuple[object, float]:
        if len(extra) != extra_count:
            message = f"{name} takes {extra_count + 2} arguments"
            raise TypeError(message)
        t = c.c_float if single else c.c_double
        tail = (t(float(extra[0])),) if total else ()
        vectors = () if total else tuple(_vector(e) for e in extra)
        x, norm = _call(name, (a, b, vectors), tail, single=single)
        return _like(b, x), norm

    function.__name__ = name + ("_f32" if single else "")
    function.__dict__["__signature__"] = _signature(_NAMES[name])
    return function


def _covariance(a: Dyn, x: Dyn, residual_norm: float, *, single: bool) -> Dyn:
    t = c.c_float if single else c.c_double
    rows = _rows(a)
    m, n = len(rows), len(rows[0]) if rows else 0
    flat = _array(t, list(chain.from_iterable(rows)))
    xs = _array(t, _vector(x))
    cov = (t * (n * n))()
    work = (t * (2 * n * n))()
    function = _lib("nnls_covariance", single=single)
    detail = _native.Detail()
    z = c.c_size_t
    code = function(
        flat,
        z(len(flat)),
        z(m),
        z(n),
        xs,
        z(len(xs)),
        t(residual_norm),
        cov,
        z(len(cov)),
        work,
        z(len(work)),
        c.byref(detail),
    )
    check(code, detail)
    values = [[cov[i * n + j] for j in range(n)] for i in range(n)]
    return _like(a, values)


def nnls_work_len(m: int, n: int) -> int:
    """Return the work length of the C call for m rows and n unknowns."""
    function = _lib("nnls_work_len", single=False, restype=c.c_size_t)
    return int(function(c.c_size_t(m), c.c_size_t(n)))


nnls_work_len.__dict__["__signature__"] = _signature(["m", "n"])
PUBLIC: dict[str, Callable] = {"nnls_work_len": nnls_work_len}
for _single in (False, True):
    for _name, _count, _total in (
        ("nnls", 0, False),
        ("nnls_weighted", 1, False),
        ("bounded_least_squares", 2, False),
        ("nnls_with_sum_constraint", 1, True),
    ):
        _f = _make(_name, single=_single, extra_count=_count, total=_total)
        PUBLIC[_f.__name__] = _f

    def _cov(a: Dyn, x: Dyn, residual_norm: float, *, _s: bool = _single) -> Dyn:
        """Call the C function; return the n by n covariance."""
        return _covariance(a, x, residual_norm, single=_s)

    _cov.__name__ = "nnls_covariance" + ("_f32" if _single else "")
    _cov.__dict__["__signature__"] = _signature(["a", "x", "residual_norm"])
    PUBLIC[_cov.__name__] = _cov
