"""BFGS and L-BFGS in Python: reference minimizers of tests/data/bfgs.tsv, one invalid input."""

from __future__ import annotations

from pathlib import Path

import pyrmathoptimsmall as p
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "bfgs.tsv"


def _rows() -> list[tuple[int, list[float]]]:
    lines = [ln for ln in DATA.read_text().splitlines() if not ln.startswith("#")][1:]
    cols = [ln.split("\t") for ln in lines]
    return [(int(c[2]), [float(v) for v in c[3].split(",")]) for c in cols if c[1] == "quadratic"]


def _quad(x: tuple[float, ...], g: list[float]) -> float:
    n = len(x)
    value = 0.0
    for i in range(n):
        ax = sum((10.0 + i if i == j else 1.0 / (1.0 + abs(i - j))) * x[j] for j in range(n))
        b = (1.0 if i % 2 == 0 else -1.0) * (i + 1) / 3.0
        g[i] = ax - b
        value += x[i] * (0.5 * ax - b)
    return value


def _options(gtol: float) -> p.Options:
    d = p.options_default()
    return p.Options(0.0, 0.0, 0.0, 0.0, gtol, d.max_iter, d.max_evals)


def test_given_quadratic_when_bfgs_and_lbfgs_then_reference_minimizer() -> None:
    """Both methods reach the reference minimizer."""
    for n, xs in _rows():
        x = [0.0] * n
        m = p.bfgs(_quad, x, _options(1e-11), [0.0] * p.bfgs_work_len(n))
        assert m.stop == p.Stop.GRADIENT
        assert all(abs(a - b) < 1e-9 for a, b in zip(x, xs, strict=True))
        y = [0.0] * n
        p.lbfgs(_quad, y, 40, _options(1e-11), [0.0] * p.lbfgs_work_len(n, 40))
        assert all(abs(a - b) < 1e-9 for a, b in zip(y, xs, strict=True))


def test_given_no_gradient_when_bfgs_fd_then_reference_minimizer() -> None:
    """The difference gradient reaches the reference minimizer."""
    n, xs = next(r for r in _rows() if r[0] == 5)
    x = [0.0] * n
    m = p.bfgs_fd(lambda v: _quad(v, [0.0] * n), x, _options(1e-6), [0.0] * p.bfgs_fd_work_len(n))
    assert all(abs(a - b) < 1e-6 for a, b in zip(x, xs, strict=True))
    assert m.evaluations == m.jacobians * 11


def test_given_short_work_when_bfgs_then_invalid_input() -> None:
    """A short work buffer is an invalid input."""
    with pytest.raises(p.InvalidInputError):
        p.bfgs(_quad, [1.0], _options(1e-8), [0.0] * 7)


def test_given_callback_error_when_bfgs_then_error_stays_python() -> None:
    """A Python error in the callback stays a Python error."""

    def bad(_x: tuple[float, ...], _g: list[float]) -> float:
        msg = "boom"
        raise RuntimeError(msg)

    with pytest.raises(RuntimeError, match="boom"):
        p.lbfgs(bad, [1.0], 3, _options(1e-8), [0.0] * p.lbfgs_work_len(1, 3))
