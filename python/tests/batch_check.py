"""Exercise batch double buffers without a test framework."""

import math
import struct
from array import array

import pyrmathoptimsmall as opt


def check_batches() -> None:
    """Compare native buffers with scalar calls, including failed rows and lengths."""
    params = array("d", [2.0, 0.0])
    for batch, scalar in [
        (opt.curve_value_batch, opt.curve_value),
        (opt.curve_inverse_batch, opt.curve_inverse),
    ]:
        for count in [0, 1, 63, 64, 65, 200]:
            values = array("d", [0.5 + i / 400 for i in range(count)])
            out = array("d", [0.0] * count)
            batch(
                2, memoryview(params).toreadonly(), memoryview(values).toreadonly(), out
            )
            expected = array("d", [scalar(2, params, x) for x in values])
            assert out.tobytes() == expected.tobytes()
        for bad in [math.nan, math.inf, -1.0]:
            out = array("d", [0.0] * 3)
            try:
                batch(2, params, array("d", [0.5, bad, 0.75]), out)
            except opt.OptimSmallError as error:
                assert error.index == 1
            else:
                raise AssertionError("bad row accepted")
            assert math.isnan(out[1])
            assert struct.pack("d", out[2]) == struct.pack("d", scalar(2, params, 0.75))
        for count in [0, 1, 3]:
            out = array("d", [17.0] * count)
            try:
                batch(2, params, array("d", [0.5, 0.75]), out)
            except opt.OptimSmallError as error:
                assert error.index is None
            else:
                raise AssertionError("bad length accepted")
            assert list(out) == [17.0] * count
        for invalid in [b"abcd", memoryview(array("d", [0.0])).toreadonly()]:
            try:
                batch(2, params, array("d", [0.5]), invalid)
            except TypeError:
                pass
            else:
                raise AssertionError("invalid output buffer accepted")


if __name__ == "__main__":
    check_batches()
    print("batch buffers: PASS")
