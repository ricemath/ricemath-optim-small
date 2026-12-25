"""Replay the NNLS reference file through the Python functions and test invalid input."""

from __future__ import annotations

from pathlib import Path

import pyrmathoptimsmall as optim
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "nnls.tsv"


def nums(s: str) -> list[float]:
    """Read a comma list of numbers."""
    return [float(v) for v in s.split(",")]


def rows(kind: str) -> list[list[str]]:
    """Read the reference rows of one kind."""
    return [ln.split("\t") for ln in DATA.read_text().splitlines() if ln.startswith(kind + "\t")]


def matrix(f: list[str]) -> list[list[float]]:
    """Read the matrix of a reference row."""
    m, n = int(f[2]), int(f[3])
    flat = nums(f[4])
    return [flat[i * n : (i + 1) * n] for i in range(m)]


def test_given_reference_cases_when_nnls_then_matches_x_and_residual() -> None:
    """Test given reference cases when nnls then matches x and residual."""
    cases = rows("nnls")
    assert len(cases) == 80
    for f in cases:
        x, rnorm = optim.nnls(matrix(f), nums(f[5]))
        want = nums(f[7])
        top = max([1.0, *map(abs, want)])
        for got, w in zip(x, want, strict=True):
            assert abs(got - w) <= 1e-10 * (abs(w) + 1e-10 * top), f[1]
        assert abs(rnorm - float(f[9])) <= 1e-10 * float(f[9]) + 1e-9, f[1]


def test_given_reference_bounds_when_bounded_then_matches_x() -> None:
    """Test given reference bounds when bounded then matches x."""
    cases = rows("bounded")
    assert len(cases) == 363
    for f in cases:
        lo, hi = (nums(s) for s in f[6].split(";"))
        x, _ = optim.bounded_least_squares(matrix(f), nums(f[5]), lo, hi)
        for got, w in zip(x, nums(f[7]), strict=True):
            assert abs(got - w) <= 1e-9 * (1 + abs(w)), f[1]


def test_given_numpy_array_when_nnls_then_arrays_and_scipy_order() -> None:
    """Test given numpy array when nnls then arrays and scipy order."""
    np = pytest.importorskip("numpy")
    x, rnorm = optim.nnls(np.array([[1.0, 0.0], [0.0, 1.0]]), np.array([1.0, -1.0]))
    assert isinstance(x, np.ndarray)
    assert x.tolist() == [1.0, 0.0]
    assert abs(rnorm - 1.0) < 1e-15


def test_given_small_problem_when_other_functions_then_values() -> None:
    """Test given small problem when other functions then values."""
    a = [[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]
    cov = optim.nnls_covariance(a, [1.0, 0.0], 2.0)
    assert abs(cov[0][0] - 1.0) < 1e-14
    assert cov[0][1] == cov[1][0] == cov[1][1] == 0.0
    x, _ = optim.nnls_with_sum_constraint(a, [0.9, 0.5, 1.2], 1.0)
    assert abs(sum(x) - 1.0) < 1e-6
    x, _ = optim.nnls_weighted(a, [1.0, 1.0, 2.0], [1.0, 1.0, 1.0])
    assert min(x) >= 0.0
    x32, _ = optim.nnls_f32([[1.0, 0.0], [1.0, 1.0], [1.0, 2.0]], [4.0, 2.0, 1.0])
    assert abs(x32[0] - 7.0 / 3.0) < 1e-5
    assert optim.nnls_work_len(3, 2) == 3 * 2 + 2 * 3 + 4 * 2


def test_given_invalid_input_when_nnls_then_invalid_input_error() -> None:
    """Test given invalid input when nnls then invalid input error."""
    with pytest.raises(optim.InvalidInputError):
        optim.nnls([[1.0, float("nan")], [0.0, 1.0]], [1.0, 1.0])
    with pytest.raises(ValueError, match="different lengths"):
        optim.nnls([[1.0, 0.0], [0.0]], [1.0, 1.0])
