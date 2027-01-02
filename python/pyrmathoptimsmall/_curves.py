"""Calibration curves: four and five parameter logistic curves and the Michaelis-Menten curve."""

from __future__ import annotations

import array
import ctypes as c
import dataclasses
import enum
from typing import TYPE_CHECKING

from . import _native
from ._errors import check
from ._functions import Minimum, Stop
from ._functions import build_options as options_struct

if TYPE_CHECKING:
    from collections.abc import MutableSequence, Sequence

    Table = Sequence[float] | memoryview | bytes | array.array[float]
    TableOut = MutableSequence[float] | memoryview | array.array[float]


class Curve(enum.IntEnum):
    """Curve codes of the C library."""

    LOGISTIC4 = 0
    LOGISTIC5 = 1
    MICHAELIS_MENTEN = 2


def _array(values: Sequence[float], *, single: bool) -> c.Array[c.c_double] | c.Array[c.c_float]:
    t = c.c_float if single else c.c_double
    # A zero length array still gets a valid address.
    return (t * max(len(values), 1))(*values)


def _call(name: str, *args: object, single: bool) -> None:
    """Call `rm_optimsmall_curve_<name>` and raise the error of a bad status."""
    function = getattr(_native.LIB, "rm_optimsmall_curve_" + name + ("_f32" if single else ""))
    detail = _native.Detail()
    t = c.c_float if single else c.c_double
    # A bare Python number has the curve precision; every other argument is a ctypes object.
    typed = [t(a) if isinstance(a, (int, float)) else a for a in args]
    code = function(*typed, c.byref(detail))
    check(code, detail)


def _scalar(*, single: bool) -> c.c_double | c.c_float:
    return (c.c_float if single else c.c_double)()


def _n(values: Sequence[float]) -> c.c_size_t:
    return c.c_size_t(len(values))


def _one(name: str, curve: int, p: Sequence[float], arg: float | None, *, single: bool) -> float:
    """Call a curve function that takes the parameters and returns one number."""
    out = _scalar(single=single)
    head = (c.c_uint32(int(curve)), _array(p, single=single), _n(p))
    _call(name, *head, *(() if arg is None else (arg,)), c.byref(out), single=single)
    return float(out.value)


def curve_work_len(curve: int, m: int) -> int:
    """Return the work length of `curve_fit` and `curve_covariance` for `m` readings."""
    prototype = c.CFUNCTYPE(c.c_size_t, c.c_uint32, c.c_size_t)
    function = prototype(("rm_optimsmall_curve_work_len", _native.LIB))
    return int(function(int(curve), m))


def curve_value(curve: int, p: Sequence[float], x: float, *, single: bool = False) -> float:
    """Return the response of the curve at the concentration `x`."""
    return _one("value", curve, p, x, single=single)


def _doubles(values: Table | TableOut, *, write: bool) -> tuple[c.Array[c.c_double], int]:
    """Return a ctypes view of a buffer of doubles, with its length; a read only input is copied."""
    try:
        view = memoryview(values).cast("B").cast("d")
    except TypeError:
        if write:
            raise
        # A list or another sequence of numbers is copied into a buffer of doubles.
        view = memoryview(array.array("d", values))
    n = len(view)
    if write:
        return (c.c_double * max(n, 1)).from_buffer(view), n
    if view.readonly:
        return (c.c_double * max(n, 1)).from_buffer_copy(view.tobytes() or bytes(8)), n
    return (c.c_double * max(n, 1)).from_buffer(view), n


def _batch(
    name: str, curve: int, p: Sequence[float], table: Table, out: TableOut | None
) -> TableOut:
    """Call `rm_optimsmall_curve_<name>_batch` on a table; a bad row raises after `out` is set."""
    source, n = _doubles(table, write=False)
    result = array.array("d", bytes(8 * n)) if out is None else out
    target, n_out = _doubles(result, write=True)
    _call(
        name + "_batch",
        c.c_uint32(int(curve)),
        _array(p, single=False),
        _n(p),
        source,
        c.c_size_t(n),
        target,
        c.c_size_t(n_out),
        single=False,
    )
    return result


def curve_value_batch(
    curve: int, p: Sequence[float], x: Table, out: TableOut | None = None
) -> TableOut:
    """Return the responses at a table `x` of concentrations (any buffer of doubles).

    Each element has the bits of `curve_value`. The result goes into `out` (a writable buffer of
    the length of `x`), or into a new `array.array("d")`. An element with an invalid input is NaN,
    and the error of the first such element is raised after `out` is written.
    """
    return _batch("value", curve, p, x, out)


def curve_gradient(
    curve: int,
    p: Sequence[float],
    x: float,
    grad: MutableSequence[float],
    *,
    single: bool = False,
) -> float:
    """Return the response at `x` and write its derivatives for the parameters into `grad`."""
    out = _scalar(single=single)
    g = _array(grad, single=single)
    try:
        _call(
            "gradient",
            c.c_uint32(int(curve)),
            _array(p, single=single),
            _n(p),
            x,
            g,
            _n(grad),
            c.byref(out),
            single=single,
        )
    finally:
        grad[:] = list(g)[: len(grad)]
    return out.value


def curve_start(
    curve: int,
    x: Sequence[float],
    y: Sequence[float],
    p: MutableSequence[float],
    *,
    single: bool = False,
) -> None:
    """Write a start guess of the parameters, taken from the data, into `p`."""
    q = _array(p, single=single)
    try:
        _call(
            "start",
            c.c_uint32(int(curve)),
            _array(x, single=single),
            _n(x),
            _array(y, single=single),
            _n(y),
            q,
            _n(p),
            single=single,
        )
    finally:
        p[:] = list(q)[: len(p)]


def curve_fit(
    curve: int,
    data: tuple[Sequence[float], Sequence[float], Sequence[float]],
    p: MutableSequence[float],
    options: object = None,
    *,
    single: bool = False,
) -> object:
    """Fit the curve to `data`, the tuple `(x, y, weights)`; `p` receives the fit."""
    x, y, weights = data
    struct = options_struct(options, single=single)
    q = _array(p, single=single)
    work = _array([0.0] * curve_work_len(curve, len(x)), single=single)
    out = _native.STRUCTS[single]["minimum"]()
    try:
        _call(
            "fit",
            c.c_uint32(int(curve)),
            _array(x, single=single),
            _n(x),
            _array(y, single=single),
            _n(y),
            _array(weights, single=single),
            _n(weights),
            q,
            _n(p),
            c.byref(struct),
            work,
            c.c_size_t(curve_work_len(curve, len(x))),
            c.byref(out),
            single=single,
        )
    finally:
        p[:] = list(q)[: len(p)]
    fields = {f.name: getattr(out, f.name) for f in dataclasses.fields(Minimum)}
    fields["stop"] = Stop(fields["stop"])
    return Minimum(**fields)


def curve_covariance(
    curve: int,
    data: tuple[Sequence[float], Sequence[float]],
    p: Sequence[float],
    cost: float,
    *,
    single: bool = False,
) -> list[float]:
    """Return the covariance matrix of the fit; `data` is the tuple `(x, weights)`."""
    x, weights = data
    k = len(p)
    cov = _array([0.0] * (k * k), single=single)
    size = curve_work_len(curve, len(x))
    work = _array([0.0] * size, single=single)
    _call(
        "covariance",
        c.c_uint32(int(curve)),
        _array(x, single=single),
        _n(x),
        _array(weights, single=single),
        _n(weights),
        _array(p, single=single),
        _n(p),
        cost,
        cov,
        c.c_size_t(k * k),
        work,
        c.c_size_t(size),
        single=single,
    )
    return list(cov)[: k * k]


def curve_value_u(
    curve: int,
    p: Sequence[float],
    cov: Sequence[float],
    x: float,
    *,
    single: bool = False,
) -> tuple[float, float]:
    """Return the response at `x` and its standard uncertainty."""
    out, sd = _scalar(single=single), _scalar(single=single)
    _call(
        "value_u",
        c.c_uint32(int(curve)),
        _array(p, single=single),
        _n(p),
        _array(cov, single=single),
        _n(cov),
        x,
        c.byref(out),
        c.byref(sd),
        single=single,
    )
    return out.value, sd.value


def curve_inverse(curve: int, p: Sequence[float], y: float, *, single: bool = False) -> float:
    """Return the concentration that gives the response `y`."""
    return _one("inverse", curve, p, y, single=single)


def curve_inverse_batch(
    curve: int, p: Sequence[float], y: Table, out: TableOut | None = None
) -> TableOut:
    """Return the concentrations for a table `y` of responses (any buffer of doubles).

    Each element has the bits of `curve_inverse`. The result goes into `out` (a writable buffer of
    the length of `y`), or into a new `array.array("d")`. An element with an invalid input is NaN,
    and the error of the first such element is raised after `out` is written.
    """
    return _batch("inverse", curve, p, y, out)


def curve_inverse_u(
    curve: int,
    p: Sequence[float],
    cov: Sequence[float],
    reading: tuple[float, float],
    *,
    single: bool = False,
) -> tuple[float, float]:
    """Return the concentration for `reading`, the tuple `(y, sigma_y)`, and its uncertainty."""
    y, sigma_y = reading
    out, sd = _scalar(single=single), _scalar(single=single)
    _call(
        "inverse_u",
        c.c_uint32(int(curve)),
        _array(p, single=single),
        _n(p),
        _array(cov, single=single),
        _n(cov),
        y,
        sigma_y,
        c.byref(out),
        c.byref(sd),
        single=single,
    )
    return out.value, sd.value


def curve_half_response(curve: int, p: Sequence[float], *, single: bool = False) -> float:
    """Return the concentration at half of the response range."""
    return _one("half_response", curve, p, None, single=single)


def curve_half_response_u(
    curve: int,
    p: Sequence[float],
    cov: Sequence[float],
    *,
    single: bool = False,
) -> tuple[float, float]:
    """Return the half response concentration and its standard uncertainty."""
    out, sd = _scalar(single=single), _scalar(single=single)
    _call(
        "half_response_u",
        c.c_uint32(int(curve)),
        _array(p, single=single),
        _n(p),
        _array(cov, single=single),
        _n(cov),
        c.byref(out),
        c.byref(sd),
        single=single,
    )
    return out.value, sd.value
