"""Replay the ODR reference file through the Python functions and test invalid input."""

from __future__ import annotations

from pathlib import Path

import pyrmathoptimsmall as optim
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "odr.tsv"


def case(name: str) -> dict[str, list[float]]:
    """Read the fields of the york case and of the named case."""
    out: dict[str, list[float]] = {}
    for base in ("york", name):
        for line in DATA.read_text().splitlines():
            f = line.split("\t")
            if f[0] == base and not line.startswith("#"):
                out[f[1]] = [float(v) for v in f[2].split(",")]
    return out


def line(x: list[float], b: list[float]) -> list[float]:
    """Straight line."""
    return [b[0] + b[1] * x[0]]


def line_d(x: list[float], b: list[float]) -> tuple[list[float], list[float]]:
    """Slopes of the straight line."""
    return [1.0, x[0]], [b[1]]


def tight() -> optim.Options:
    """Tight tolerances of the Rust test."""
    return optim.Options(
        xtol_abs=1e-14,
        xtol_rel=1e-14,
        ftol_abs=0.0,
        ftol_rel=1e-15,
        gtol=1e-15,
        max_iter=200,
        max_evals=100000,
    )


def test_given_the_york_data_when_odr_fit_then_matches_the_reference() -> None:
    """Test given the york data when odr_fit then matches the reference."""
    f = case("york")
    r = optim.odr_fit(line, line_d, f["x"], f["y"], f["sx"], f["sy"], f["start"], tight())
    for got, want in zip(r.beta, f["beta"], strict=True):
        assert abs(got - want) <= 1e-9 * max(abs(want), 1.0)
    assert abs(r.s - f["s"][0]) <= 1e-9 * f["s"][0]
    assert r.dof == len(f["x"]) - 2


def test_given_the_york_data_when_odr_fit_fd_then_matches_the_reference() -> None:
    """Test given the york data when odr_fit_fd then matches the reference."""
    f = case("york")
    r = optim.odr_fit_fd(line, f["x"], f["y"], f["sx"], f["sy"], f["start"], tight())
    assert abs(r.s - f["s"][0]) <= 1e-6 * f["s"][0]


def test_given_a_model_that_raises_when_odr_fit_then_the_error_is_raised_after_the_call() -> None:
    """Test given a model that raises when odr_fit then the error is raised after the call."""
    f = case("york")

    def bad(_x: list[float], _b: list[float]) -> list[float]:
        message = "model failed"
        raise RuntimeError(message)

    with pytest.raises(RuntimeError, match="model failed"):
        optim.odr_fit(bad, line_d, f["x"], f["y"], f["sx"], f["sy"], f["start"], tight())


def test_given_too_many_parameters_when_odr_fit_then_invalid_input_is_raised() -> None:
    """Test given too many parameters when odr_fit then invalid input is raised."""
    f = case("york")
    with pytest.raises(optim.InvalidInputError):
        optim.odr_fit(line, line_d, f["x"], f["y"], f["sx"], f["sy"], [1.0] * 40, tight())
