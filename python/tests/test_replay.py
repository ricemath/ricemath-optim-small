"""Replay native fixture rows through Python, preserving wire bits and error fields."""

from __future__ import annotations

import dataclasses
import math
import os
import struct
from pathlib import Path

import pytest
import ricemath_optim_small as optim

# Wire number: (public function, positions of integer arguments in the wire list).
FUNCTIONS = {
    0: (optim.golden, (0, 8, 9)),
    1: (optim.brent_min, (0, 8, 9)),
    2: (optim.bracket_min, (0, 8, 9)),
    3: (optim.cholesky_factor, (0,)),
    4: (optim.cholesky_solve, (0, 1)),
    5: (optim.covariance, (0, 1)),
    6: (optim.gradient_fd, (0,)),
    7: (optim.jacobian_fd, (0, 1)),
    8: (optim.nelder_mead, (0, 6, 7)),
    9: (optim.powell, (0, 6, 7)),
    10: (optim.levenberg_marquardt, (0, 1, 2, 8, 9)),
    11: (optim.levenberg_marquardt_fd, (0, 1, 7, 8)),
    12: (optim.nelder_mead_work_len, (0,)),
    13: (optim.powell_work_len, (0,)),
    14: (optim.lm_work_len, (0, 1)),
    15: (optim.gradient_richardson, (0,)),
    16: (optim.derivative_richardson, (0,)),
    17: (optim.hessian_fd, (0,)),
    18: (optim.cholesky_logdet, (0,)),
    19: (optim.cholesky_inverse, (0,)),
    20: (optim.cholesky_rank1_update, (0, 1)),
    21: (optim.covariance_unscaled, (0, 1)),
    22: (optim.standard_errors, (0,)),
    23: (optim.correlation, (0,)),
    24: (optim.levenberg_marquardt_weighted, (0, 1, 2, 3)),
    25: (optim.lm_robust_work_len, (0, 1)),
    26: (optim.levenberg_marquardt_robust, (0, 1, 2, 3)),
    27: (optim.nelder_mead_bounded, (0, 6, 7, 8)),
    28: (optim.powell_bounded, (0, 6, 7, 8)),
}
ENV = "RICEMATH_OPTIM_SMALL_RESULTS"


def decode_bits(words: str) -> list[float]:
    """Decode the reference's f64 wire words, including promoted f32 values."""
    return [] if words == "-" else [struct.unpack(">d", bytes.fromhex(w))[0] for w in words.split(",")]


def encode_bits(values: list[float]) -> str:
    """Encode results without rounding integer counts to f32."""
    return ",".join(struct.pack(">d", float(v)).hex() for v in values) or "-"


@dataclasses.dataclass(frozen=True)
class Row:
    """One independently replayable reference call."""

    precision: str
    function: int
    problem: str
    arguments: str
    results: str
    status: int
    field: str


def load_rows() -> tuple[list[Row], int]:
    """Read the required reference and reject missing or malformed trailers."""
    path = os.environ.get(ENV)
    assert path, f"{ENV} must name the Rust fixture results"
    rows, end = [], None
    for line in Path(path).read_text().splitlines():
        fields = line.split()
        assert fields and end is None, f"unexpected line after END: {line}"
        if fields[0] == "END":
            assert len(fields) == 2, line
            end = int(fields[1])
        else:
            assert len(fields) == 8 and fields[0] == "R", line
            _, precision, function, problem, arguments, results, status, field = fields
            assert precision in {"f32", "f64"}, line
            rows.append(Row(precision, int(function), problem, arguments, results, int(status), field))
    assert end is not None, "missing END count"
    assert rows, "reference contains no R lines"
    return rows, end


class Single(float):
    """Round each operation in a callback to the reference's f32 arithmetic."""

    def __new__(cls, value: float) -> Single:
        try:
            return super().__new__(cls, struct.unpack("f", struct.pack("f", value))[0])
        except OverflowError:
            return super().__new__(cls, math.copysign(math.inf, value))

    def __add__(self, other: float) -> Single:
        """Round addition."""
        return Single(float(self) + float(other))

    def __sub__(self, other: float) -> Single:
        """Round subtraction."""
        return Single(float(self) - float(other))

    def __mul__(self, other: float) -> Single:
        """Round multiplication."""
        return Single(float(self) * float(other))

    def __truediv__(self, other: float) -> Single:
        """Round division."""
        return Single(float(self) / float(other))

    def __neg__(self) -> Single:
        """Preserve precision under negation."""
        return Single(-float(self))


def callbacks(problem: str, *, single: bool) -> tuple:
    """Build the reference problems with matching operation order and precision."""
    c = Single if single else float

    def scalar(value: float) -> float:
        x = c(value)
        shift = {"parabola": 2, "offset": 0.3, "far": 1000.25}.get(problem, 0)
        if problem in {"parabola", "offset", "far"}:
            d = x - c(shift)
            return c(1000 if problem == "offset" else 0) + d * d
        if problem == "cosine":
            return c(math.cos(x))
        if problem == "exp_lin":
            return c(math.exp(x)) - c(2) * x
        if problem == "recip":
            return x + c(1) / x
        return x if problem == "edge" else math.nan

    def objective(values: tuple[float, ...]) -> float:
        x = [c(v) for v in values] + [c(math.nan)] * 3
        a, b, d = x[:3]
        if problem == "sphere3":
            return (a - c(1)) * (a - c(1)) + (b + c(2)) * (b + c(2)) + (d - c(0.5)) * (d - c(0.5))
        if problem == "rosenbrock":
            u, v = b - a * a, c(1) - a
            return c(100) * (u * u) + v * v
        if problem == "beale":
            u = c(1.5) - a + a * b
            v = c(2.25) - a + a * (b * b)
            w = c(2.625) - a + a * (b * b * b)
            return u * u + v * v + w * w
        if problem == "booth":
            u, v = a + c(2) * b - c(7), c(2) * a + b - c(5)
            return u * u + v * v
        if problem == "ellipse4":
            total = c(0)
            for xi, weight, center in zip(values, (1, 10, 100, 1000), (1, -1, 2, 0.5), strict=True):
                delta = c(xi) - c(center)
                total = total + c(weight) * (delta * delta)
            return total
        if problem == "far2":
            return (a - c(100.5)) * (a - c(100.5)) + c(2) * ((b + c(50.25)) * (b + c(50.25)))
        if problem == "offset2":
            return c(100) + ((a - c(0.5)) * (a - c(0.5)) + (b - c(0.25)) * (b - c(0.25)))
        return math.nan

    def residual(values: tuple[float, ...], out: list[float]) -> None:
        x = [c(v) for v in values] + [c(math.nan)] * 3
        a, b, d = x[:3]
        for k in range(len(out)):
            t = c(k)
            if problem == "rosen_ls":
                out[k] = c(10) * (b - a * a) if k == 0 else c(1) - a
            elif problem == "exp_fit":
                out[k] = a * c(math.exp(b * t)) - c((2.05, 1.18, 0.75, 0.43, 0.29, 0.15, 0.10, 0.06)[k])
            elif problem == "quad_fit":
                out[k] = a + t * (b + t * d) - c((1.1, 1.9, 3.2, 4.8, 7.1, 9.9)[k])
            elif problem == "circle":
                px, py = ((4, 2.1), (3.1, 4.2), (1, 5), (-1.9, 2.9), (-2.1, 0.8), (1.2, -1))[k]
                dx, dy = c(px) - a, c(py) - b
                out[k] = c(math.sqrt(dx * dx + dy * dy)) - d
            else:
                out[k] = math.nan

    def jacobian(values: tuple[float, ...], out: list[float]) -> None:
        a, b = [c(v) for v in values[:2]]
        n = len(values)
        for k in range(len(out) // n):
            t = c(k)
            if problem == "rosen_ls":
                row = [-c(20) * a, c(10)] if k == 0 else [-c(1), c(0)]
            elif problem == "exp_fit":
                e = c(math.exp(b * t))
                row = [e, a * t * e]
            elif problem == "quad_fit":
                row = [c(1), t, t * t]
            else:
                px, py = ((4, 2.1), (3.1, 4.2), (1, 5), (-1.9, 2.9), (-2.1, 0.8), (1.2, -1))[k]
                dx, dy = c(px) - a, c(py) - b
                norm = c(math.sqrt(dx * dx + dy * dy))
                row = [-dx / norm, -dy / norm, -c(1)]
            out[k * n : (k + 1) * n] = row

    return scalar, objective, residual, jacobian


def prepare_call(row: Row) -> tuple:
    """Translate the compact wire layout to the public Python signature."""
    function, integers = FUNCTIONS[row.function]
    name = function.__name__
    a = decode_bits(row.arguments)
    for position in integers:
        a[position] = int(a[position])
    function = getattr(optim, name + ("_f32" if row.precision == "f32" else ""))
    scalar, objective, residual, jacobian = callbacks(row.problem, single=row.precision == "f32")
    out = []
    if row.function in {0, 1, 2}:
        args = [scalar, a[1], a[2], optim.Options(*a[3:])]
    elif row.function in {12, 13, 14, 25}:
        args = a
    elif row.function == 16:
        args = [scalar, a[1]]
    elif row.function in {6, 15, 17}:
        x = a[1:]
        out = [0.0] * (len(x) ** 2 if row.function == 17 else len(x))
        args = [objective, x, out]
    elif row.function == 7:
        n = a[1]
        x, r0 = a[2 : 2 + n], a[2 + n :]
        out = [0.0] * (n * len(r0))
        args = [residual, x, r0, out, [0.0] * len(r0)]
    elif row.function in {8, 9, 10, 11}:
        offset = {8: 1, 9: 1, 10: 3, 11: 2}[row.function]
        options = optim.Options(*a[offset : offset + 7])
        out = a[offset + 7 :]
        if row.function in {8, 9}:
            work_len = optim.nelder_mead_work_len if row.function == 8 else optim.powell_work_len
            args = [objective, out, options, [0.0] * work_len(len(out))]
        else:
            m = a[offset - 1]
            args = [residual, out, m, options, [0.0] * optim.lm_work_len(m, len(out))]
            if row.function == 10:
                args.insert(1, jacobian)
    else:
        n = a[0]
        out = [0.0] * (n if row.function == 22 else n * n)
        layouts = {
            3: lambda: [a[1:], n],
            4: lambda: [a[2 : 2 + a[1]], n, a[2 + a[1] :]],
            5: lambda: [a[3:], n, a[1], a[2], [0.0] * a[1] ** 2, [0.0] * (a[1] ** 2 + a[1])],
            18: lambda: [a[1:], n],
            19: lambda: [a[1:], n, out],
            20: lambda: [a[2 : 2 + a[1]], n, a[2 + a[1] :]],
            21: lambda: [a[2:], n, a[1], [0.0] * a[1] ** 2, [0.0] * (a[1] ** 2 + a[1])],
            22: lambda: [a[1:], n, out],
            23: lambda: [a[1:], n, out],
        }
        args = layouts[row.function]()
        out = {3: args[0], 4: args[-1], 5: args[-2], 20: args[0], 21: args[-2]}.get(row.function, out)
    return function, args, out


def compare_call(row: Row) -> None:
    """Replay one row; raise an assertion suitable for reuse in thread tests."""
    function, args, out = prepare_call(row)
    try:
        result = function(*args)
    except optim.OptimSmallError as error:
        assert (error.status, error.name or "-") == (row.status, row.field)
        assert row.status != 0
    else:
        assert (row.status, row.field) == (0, "-")
        if dataclasses.is_dataclass(result):
            values = list(dataclasses.astuple(result))
            if row.function in {8, 9, 10, 11}:
                values += out
        else:
            values = out if result is None else [result, *out]
        assert encode_bits(values) == row.results


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed, then status, field and every result bit agree."""
    rows, _ = load_rows()
    differences = []
    for index, row in enumerate(rows):
        try:
            compare_call(row)
        except (AssertionError, ValueError, KeyError, OverflowError) as error:
            differences.append(f"row {index + 1} {row.precision} {row.function} {row.problem}: {error}")
    assert not differences, "\n".join(differences[:10]) + f"\n{len(differences)} differences"


def test_every_function_covered() -> None:
    """Given a reference, when counted, then every wire function is mapped and END agrees."""
    rows, end = load_rows()
    assert len(rows) == end
    assert {row.function for row in rows} <= FUNCTIONS.keys()


def test_missing_results_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an unset reference variable, when loading, then it fails and names the variable."""
    monkeypatch.delenv(ENV, raising=False)
    with pytest.raises(AssertionError, match=ENV):
        load_rows()
