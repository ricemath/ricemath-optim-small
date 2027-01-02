"""Replay the calibration curve reference file of tests/data in place, with the Rust tolerances."""

from __future__ import annotations

from pathlib import Path

import pyrmathoptimsmall as optim
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "calibration_curves.tsv"
CURVES = {"logistic4": optim.Curve.LOGISTIC4, "logistic5": optim.Curve.LOGISTIC5}


def rows(kind: str) -> list[tuple[int, list[list[float]]]]:
    """Read the reference rows of one kind."""
    out = []
    for line in DATA.read_text().splitlines():
        cells = line.split("\t")
        if line.startswith("#") or cells[0] != kind:
            continue
        curve = CURVES.get(cells[1], optim.Curve.MICHAELIS_MENTEN)
        cols = [[float(v) for v in cell.split(",")] if cell else [] for cell in cells[2:9]]
        out.append((curve, cols))
    return out


def near(a: float, o: float, rel: float, floor: float = 0.0) -> None:
    """Assert the two numbers agree within the tolerance."""
    assert abs(a - o) <= rel * abs(o) + floor, (a, o)


def test_value_and_gradient() -> None:
    """The value and gradient match the reference rows."""
    value_rows = rows("value")
    assert len(value_rows) == 24
    for curve, cols in value_rows:
        e = cols[6]
        g = [0.0] * len(cols[0])
        f = optim.curve_gradient(curve, cols[0], cols[1][0], g)
        near(optim.curve_value(curve, cols[0], cols[1][0]), e[0], 1e-13, 1e-14)
        near(f, e[0], 1e-13, 1e-14)
        scale = max(abs(v) for v in e[1:])
        for i, gi in enumerate(g):
            near(gi, e[i + 1], 1e-11, 1e-13 * scale)


def test_inverse_half_and_uncertainty() -> None:
    """The inverse, half response and uncertainty match the reference rows."""
    for curve, c in rows("inverse"):
        near(optim.curve_inverse(curve, c[0], c[2][0]), c[6][0], 1e-9)
    for curve, c in rows("value_u"):
        v, sd = optim.curve_value_u(curve, c[0], c[4], c[1][0])
        near(v, c[6][0], 1e-13, 1e-14)
        near(sd, c[6][1], 1e-9, 1e-14)
    for curve, c in rows("inverse_u"):
        v, sd = optim.curve_inverse_u(curve, c[0], c[4], (c[2][0], c[5][0]))
        near(v, c[6][0], 1e-9)
        near(sd, c[6][1], 1e-7)
    for curve, c in rows("half"):
        near(optim.curve_half_response(curve, c[0]), c[6][0], 1e-10)
    for curve, c in rows("half_u"):
        v, sd = optim.curve_half_response_u(curve, c[0], c[4])
        near(v, c[6][0], 1e-10)
        near(sd, c[6][1], 1e-7)


def test_fit_exact() -> None:
    """The fit of exact data matches the reference rows."""
    for curve, c in rows("fit_exact"):
        p = [0.0] * len(c[0])
        optim.curve_start(curve, c[1], c[2], p)
        options = optim.options_default()
        options = type(options)(**{**options.__dict__, "xtol_abs": 1e-13, "xtol_rel": 1e-13})
        optim.curve_fit(curve, (c[1], c[2], c[3]), p, options)
        for got, want in zip(p, c[6], strict=False):
            near(got, want, 1e-6, 1e-6)


def test_f32_round_trip() -> None:
    """The f32 value and inverse round trip."""
    p = [0.05, 1.3, 0.9, 3.2]
    y = optim.curve_value(optim.Curve.LOGISTIC4, p, 1.5, single=True)
    near(optim.curve_inverse(optim.Curve.LOGISTIC4, p, y, single=True), 1.5, 1e-3)


def test_invalid_curve_code() -> None:
    """A wrong curve code raises InvalidInputError."""
    with pytest.raises(optim.InvalidInputError):
        optim.curve_value(9, [0.05, 1.3, 0.9, 3.2], 1.0)


def test_batch_has_the_bits_of_the_plain_functions() -> None:
    """Given a table as an array, a list and a memoryview, the batch calls match the plain ones."""
    import array

    p = [2.0, 1.5, 0.25, 0.5]
    x = [0.1 + 0.003 * i for i in range(65)]
    want = [optim.curve_value(optim.Curve.LOGISTIC4, p, v) for v in x]
    for table in (array.array("d", x), memoryview(array.array("d", x)), bytes(array.array("d", x))):
        got = optim.curve_value_batch(optim.Curve.LOGISTIC4, p, table)
        assert [v.hex() for v in got] == [v.hex() for v in want]
    back = optim.curve_inverse_batch(optim.Curve.LOGISTIC4, p, want)
    assert [v.hex() for v in back] == [
        optim.curve_inverse(optim.Curve.LOGISTIC4, p, v).hex() for v in want
    ]


def test_batch_bad_row_and_length_error() -> None:
    """Given a NaN row, the error is raised and the row is NaN; a length error writes nothing."""
    import array

    p = [2.0, 1.5, 0.25, 0.5]
    out = array.array("d", [0.0] * 3)
    with pytest.raises(optim.InvalidInputError):
        optim.curve_value_batch(optim.Curve.LOGISTIC4, p, [0.5, float("nan"), 0.7], out)
    assert out[1] != out[1]
    assert out[0] == out[0]
    short = array.array("d", [7.0, 7.0])
    with pytest.raises(optim.InvalidInputError):
        optim.curve_inverse_batch(optim.Curve.LOGISTIC4, p, [1.0, 1.0, 1.0], short)
    assert list(short) == [7.0, 7.0]
