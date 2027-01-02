"""Batch calibration calls on buffers of doubles."""

from __future__ import annotations

import ctypes as c
from typing import TYPE_CHECKING

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from _typeshed import ReadableBuffer


def _doubles(value: ReadableBuffer, *, writable: bool) -> tuple[object, int]:
    """Validate a native double buffer and return storage with its owner retained."""
    view = memoryview(value)
    if view.format not in ("d", "@d", "=d") or view.ndim != 1:
        message = "expected a one-dimensional buffer of native doubles"
        raise TypeError(message)
    if writable and (view.readonly or not view.c_contiguous):
        message = "output must be a writable contiguous buffer of doubles"
        raise TypeError(message)
    size = len(view)
    array = c.c_double * max(size, 1)
    if size == 0:
        return array(), size
    if writable:
        return array.from_buffer(view), size
    return array(*view), size


def _call(
    name: str, curve: int, p: ReadableBuffer, values: ReadableBuffer, out: ReadableBuffer
) -> None:
    """Keep buffers alive until the C batch finishes and exposes its error index."""
    params, pn = _doubles(p, writable=False)
    inputs, count = _doubles(values, writable=False)
    output, on = _doubles(out, writable=True)
    function = getattr(_native.LIB, "rm_optimsmall_" + name)
    pointer = c.POINTER(c.c_double)
    function.argtypes = [
        c.c_uint32,
        pointer,
        c.c_size_t,
        pointer,
        c.c_size_t,
        pointer,
        c.c_size_t,
        c.POINTER(_native.Detail),
    ]
    function.restype = c.c_int32
    detail = _native.Detail()
    status = function(curve, params, pn, inputs, count, output, on, c.byref(detail))
    check(status, detail)


def curve_value_batch(
    curve: int, p: ReadableBuffer, x: ReadableBuffer, out: ReadableBuffer
) -> None:
    """Write scalar curve values; failed rows are NaN and the error carries the first index."""
    _call("curve_value_batch", curve, p, x, out)


def curve_inverse_batch(
    curve: int, p: ReadableBuffer, y: ReadableBuffer, out: ReadableBuffer
) -> None:
    """Write scalar inverse values; length errors leave the output buffer unchanged."""
    _call("curve_inverse_batch", curve, p, y, out)
