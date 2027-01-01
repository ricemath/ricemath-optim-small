"""Exercise batch double buffers without a test framework."""

from __future__ import annotations

import math
import struct
from array import array
from typing import TYPE_CHECKING, TypeVar

import pyrmathoptimsmall as opt

if TYPE_CHECKING:
    from collections.abc import Callable


_Error = TypeVar("_Error", bound=Exception)


def check_batches() -> None:
    """Compare native buffers with scalar calls, including failed rows and lengths."""
    params = array("d", [2.0, 0.0])
    for batch, scalar in (
        (opt.curve_value_batch, opt.curve_value),
        (opt.curve_inverse_batch, opt.curve_inverse),
    ):
        for count in (0, 1, 63, 64, 65, 200):
            values = array("d", [0.5 + i / 400 for i in range(count)])
            out = array("d", [0.0] * count)
            batch(2, memoryview(params).toreadonly(), memoryview(values).toreadonly(), out)
            expected = array("d", [scalar(2, params, x) for x in values])
            assert out.tobytes() == expected.tobytes()
        check_bad_rows(batch, scalar, params)
        check_lengths(batch, params)
        check_buffers(batch, params)


def failure(
    batch: Callable,
    params: object,
    values: object,
    out: object,
    expected: type[_Error],
) -> _Error | None:
    """Return an expected failure for assertions outside the exception handler."""
    try:
        batch(2, params, values, out)
    except expected as error:
        return error
    return None


def check_bad_rows(batch: Callable, scalar: Callable, params: object) -> None:
    """Bad rows retain the scalar error index and do not stop following rows."""
    for bad in (math.nan, math.inf, -1.0):
        out = array("d", [0.0] * 3)
        error = failure(batch, params, array("d", [0.5, bad, 0.75]), out, opt.OptimSmallError)
        assert error is not None
        assert error.index == 1
        assert math.isnan(out[1])
        assert struct.pack("d", out[2]) == struct.pack("d", scalar(2, params, 0.75))


def check_lengths(batch: Callable, params: object) -> None:
    """Check that a mismatched output buffer is not modified."""
    for count in (0, 1, 3):
        out = array("d", [17.0] * count)
        error = failure(batch, params, array("d", [0.5, 0.75]), out, opt.OptimSmallError)
        assert error is not None
        assert error.index is None
        assert list(out) == [17.0] * count


def check_buffers(batch: Callable, params: object) -> None:
    """Output must be writable doubles."""
    for invalid in (b"abcd", memoryview(array("d", [0.0])).toreadonly()):
        error = failure(batch, params, array("d", [0.5]), invalid, TypeError)
        assert error is not None


if __name__ == "__main__":
    check_batches()
    print("batch buffers: PASS")
