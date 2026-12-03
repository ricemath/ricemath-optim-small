"""Given the part 2 C exports, verify precision, signatures and callback errors."""

import dataclasses
import inspect
import struct

import pytest
import ricemath_optim_small as optim


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    "name", ["lm_work_len", "lm_robust_work_len", "nelder_mead_work_len", "powell_work_len"]
)
def test_workspace_keywords(name: str, *, single: bool) -> None:
    """Given named dimensions, when called by keyword, then workspace sizes agree."""
    function = getattr(optim, name + ("_f32" if single else ""))
    dimensions = {parameter: 2 for parameter in inspect.signature(function).parameters}
    assert function(**dimensions) == function(*dimensions.values())


MINIMIZERS = [
    "levenberg_marquardt", "levenberg_marquardt_weighted", "levenberg_marquardt_fd",
    "levenberg_marquardt_robust", "nelder_mead", "nelder_mead_bounded", "powell", "powell_bounded",
]


def objective(x: tuple[float, ...]) -> float:
    """Evaluate the same single product as the Rust-core reference run."""
    return x[0] * x[0]


def residual(x: tuple[float, ...], out: list[float]) -> None:
    """Fill two identical linear residuals."""
    out[:] = [x[0]] * len(out)


def jacobian(_x: tuple[float, ...], out: list[float]) -> None:
    """Fill the exact linear Jacobian."""
    out[:] = [1.0] * len(out)


def arguments(name: str, z: float, *, single: bool = False) -> tuple[list, list[float]]:
    """Build valid inputs and return the observable output buffer."""
    x, out, work = [z], [0.0], [0.0] * 128
    options = optim.options_default_f32() if single else optim.options_default()
    if name.startswith("levenberg"):
        args = [residual, jacobian, x, 2, options, work]
        if name.endswith("_fd"):
            args.pop(1)
        elif name.endswith("_weighted"):
            args.insert(2, [1.0, 1.0])
        elif name.endswith("_robust"):
            args[2:2] = [2, 1.0]
        return args, x
    if name in MINIMIZERS:
        args = [objective, x, options, work]
        if name.endswith("_bounded"):
            args[2:2] = [[-4.0], [4.0]]
        return args, x
    args = {
        "covariance": [[z, 2 * z], 2, 1, z, out, work],
        "covariance_unscaled": [[z, 2 * z], 2, 1, out, work],
        "standard_errors": [[z * z], 1, out],
        "correlation": [[z * z], 1, out],
        "lm_work_len": [int(z) + 1, 1],
        "lm_robust_work_len": [int(z) + 1, 1],
        "nelder_mead_work_len": [int(z)],
        "powell_work_len": [int(z)],
    }[name]
    return args, out


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", MINIMIZERS)
@pytest.mark.parametrize("callback", ["residual", "jacobian"])
def test_callback_exception(name: str, callback: str, *, single: bool) -> None:
    """Given a failing callback, when C invokes it, then its exception object survives."""
    if callback == "jacobian" and (not name.startswith("levenberg") or name.endswith("_fd")):
        return
    error = LookupError("part 2 callback")

    def fail(*_args: object) -> None:
        raise error

    args, _ = arguments(name, 1.0, single=single)
    args[1 if callback == "jacobian" else 0] = fail
    with pytest.raises(LookupError) as caught:
        getattr(optim, name + ("_f32" if single else ""))(*args)
    assert caught.value is error


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", ["covariance", "levenberg_marquardt", "nelder_mead", "powell"])
def test_error_detail(name: str, *, single: bool) -> None:
    """Given invalid module inputs, when called, then the C error details survive."""
    args, _ = arguments(name, 1.0, single=single)
    if name == "covariance":
        args[3] = -1.0
        expected = (1281, "cost", 4, "must be finite and nonnegative")
    else:
        args[2 if name.startswith("levenberg") else 1] = []
        expected = (
            1025 if name.startswith("levenberg") else 769,
            "x", 3 if name.startswith("levenberg") else 2, "must be nonempty and finite",
        )
    with pytest.raises(optim.InvalidInputError) as caught:
        getattr(optim, name + ("_f32" if single else ""))(*args)
    error = caught.value
    assert (error.status, error.name, error.position, error.reason) == expected
