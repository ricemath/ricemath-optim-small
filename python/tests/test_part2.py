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
    dimensions = dict.fromkeys(inspect.signature(function).parameters, 2)
    assert function(**dimensions) == function(*dimensions.values())


MINIMIZERS = [
    "levenberg_marquardt",
    "levenberg_marquardt_weighted",
    "levenberg_marquardt_fd",
    "levenberg_marquardt_robust",
    "nelder_mead",
    "nelder_mead_bounded",
    "powell",
    "powell_bounded",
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
            "x",
            3 if name.startswith("levenberg") else 2,
            "must be nonempty and finite",
        )
    with pytest.raises(optim.InvalidInputError) as caught:
        getattr(optim, name + ("_f32" if single else ""))(*args)
    error = caught.value
    assert (error.status, error.name, error.position, error.reason) == expected


# Hex bits from one direct Rust-core run; these are not generated oracle fixtures.
CORE_BITS = [
    (False, 1, "covariance", "3fd9999999999999"),
    (False, 1, "covariance_unscaled", "3fc9999999999999"),
    (False, 1, "standard_errors", "3ff0000000000000"),
    (False, 1, "correlation", "3ff0000000000000"),
    (False, 1, "lm_work_len", "4026000000000000"),
    (False, 1, "lm_robust_work_len", "4030000000000000"),
    (False, 1, "nelder_mead_work_len", "401c000000000000"),
    (False, 1, "powell_work_len", "4010000000000000"),
    (
        False,
        1,
        "levenberg_marquardt",
        (
            "3dc454fa90002000,3b99d635be3c2a64,4010000000000000,"
            "4010000000000000,4010000000000000,4000000000000000"
        ),
    ),
    (
        False,
        1,
        "levenberg_marquardt_weighted",
        (
            "3dc454fa90002000,3b99d635be3c2a64,4010000000000000,"
            "4010000000000000,4010000000000000,4000000000000000"
        ),
    ),
    (
        False,
        1,
        "levenberg_marquardt_fd",
        (
            "3dc454fa90002000,3b99d635be3c2a64,4010000000000000,"
            "4020000000000000,4010000000000000,4000000000000000"
        ),
    ),
    (
        False,
        1,
        "levenberg_marquardt_robust",
        (
            "3dc454fa90002000,3b99d635be3c2a64,4000000000000000,"
            "4020000000000000,4014000000000000,0000000000000000"
        ),
    ),
    (
        False,
        1,
        "nelder_mead",
        (
            "bcd0000000000000,39b0000000000000,403d000000000000,"
            "404e000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (
        False,
        1,
        "nelder_mead_bounded",
        (
            "bcd0000000000000,39b0000000000000,403d000000000000,"
            "404e000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (
        False,
        1,
        "powell",
        (
            "0000000000000000,0000000000000000,4000000000000000,"
            "4033000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (
        False,
        1,
        "powell_bounded",
        (
            "0000000000000000,0000000000000000,4000000000000000,"
            "402c000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (False, 2, "covariance", "3fc9999999999999"),
    (False, 2, "covariance_unscaled", "3fa9999999999999"),
    (False, 2, "standard_errors", "4000000000000000"),
    (False, 2, "correlation", "3ff0000000000000"),
    (False, 2, "lm_work_len", "402c000000000000"),
    (False, 2, "lm_robust_work_len", "4035000000000000"),
    (False, 2, "nelder_mead_work_len", "402e000000000000"),
    (False, 2, "powell_work_len", "4024000000000000"),
    (
        False,
        2,
        "levenberg_marquardt",
        (
            "3dd454fa90002000,3bb9d635be3c2a64,4010000000000000,"
            "4010000000000000,4010000000000000,4000000000000000"
        ),
    ),
    (
        False,
        2,
        "levenberg_marquardt_weighted",
        (
            "3dd454fa90002000,3bb9d635be3c2a64,4010000000000000,"
            "4010000000000000,4010000000000000,4000000000000000"
        ),
    ),
    (
        False,
        2,
        "levenberg_marquardt_fd",
        (
            "3dd454fa90002000,3bb9d635be3c2a64,4010000000000000,"
            "4020000000000000,4010000000000000,4000000000000000"
        ),
    ),
    (
        False,
        2,
        "levenberg_marquardt_robust",
        (
            "3dd454fa90004000,3bb9d635be3c7bb8,4000000000000000,"
            "4020000000000000,4014000000000000,0000000000000000"
        ),
    ),
    (
        False,
        2,
        "nelder_mead",
        (
            "bce0000000000000,39d0000000000000,403e000000000000,"
            "404f000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (
        False,
        2,
        "nelder_mead_bounded",
        (
            "bce0000000000000,39d0000000000000,403e000000000000,"
            "404f000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (
        False,
        2,
        "powell",
        (
            "0000000000000000,0000000000000000,4000000000000000,"
            "4034000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (
        False,
        2,
        "powell_bounded",
        (
            "0000000000000000,0000000000000000,4000000000000000,"
            "402c000000000000,0000000000000000,0000000000000000"
        ),
    ),
    (True, 1, "covariance", "3ecccccc"),
    (True, 1, "covariance_unscaled", "3e4ccccc"),
    (True, 1, "standard_errors", "3f800000"),
    (True, 1, "correlation", "3f800000"),
    (True, 1, "lm_work_len", "41300000"),
    (True, 1, "lm_robust_work_len", "41800000"),
    (True, 1, "nelder_mead_work_len", "40e00000"),
    (True, 1, "powell_work_len", "40800000"),
    (True, 1, "levenberg_marquardt", "34b2c000,29f99f20,40400000,40400000,40400000,40000000"),
    (
        True,
        1,
        "levenberg_marquardt_weighted",
        "34b2c000,29f99f20,40400000,40400000,40400000,40000000",
    ),
    (True, 1, "levenberg_marquardt_fd", "34b2c000,29f99f20,40400000,40c00000,40400000,40000000"),
    (
        True,
        1,
        "levenberg_marquardt_robust",
        "34b2c000,29f99f20,40000000,40e00000,40800000,00000000",
    ),
    (True, 1, "nelder_mead", "35800000,2b800000,41700000,42000000,00000000,00000000"),
    (True, 1, "nelder_mead_bounded", "35800000,2b800000,41700000,42000000,00000000,00000000"),
    (True, 1, "powell", "00000000,00000000,40000000,41980000,00000000,00000000"),
    (True, 1, "powell_bounded", "00000000,00000000,40000000,41600000,00000000,00000000"),
    (True, 2, "covariance", "3e4ccccc"),
    (True, 2, "covariance_unscaled", "3d4ccccc"),
    (True, 2, "standard_errors", "40000000"),
    (True, 2, "correlation", "3f800000"),
    (True, 2, "lm_work_len", "41600000"),
    (True, 2, "lm_robust_work_len", "41a80000"),
    (True, 2, "nelder_mead_work_len", "41700000"),
    (True, 2, "powell_work_len", "41200000"),
    (True, 2, "levenberg_marquardt", "3532c000,2af99f20,40400000,40400000,40400000,40000000"),
    (
        True,
        2,
        "levenberg_marquardt_weighted",
        "3532c000,2af99f20,40400000,40400000,40400000,40000000",
    ),
    (True, 2, "levenberg_marquardt_fd", "3532c000,2af99f20,40400000,40c00000,40400000,40000000"),
    (
        True,
        2,
        "levenberg_marquardt_robust",
        "3532c000,2af99f20,40000000,40e00000,40800000,00000000",
    ),
    (True, 2, "nelder_mead", "36000000,2c800000,41800000,42080000,00000000,00000000"),
    (True, 2, "nelder_mead_bounded", "36000000,2c800000,41800000,42080000,00000000,00000000"),
    (True, 2, "powell", "00000000,00000000,40000000,41a00000,00000000,00000000"),
    (True, 2, "powell_bounded", "00000000,00000000,40000000,41600000,00000000,00000000"),
]


@pytest.mark.parametrize(("single", "variant", "name", "expected"), CORE_BITS)
def test_core_bits(name: str, variant: int, expected: str, *, single: bool) -> None:
    """Given two inputs per precision, when called, then the Rust-core result bits agree."""
    args, out = arguments(name, float(variant), single=single)
    result = getattr(optim, name + ("_f32" if single else ""))(*args)
    if name in MINIMIZERS:
        values = (*out, *dataclasses.astuple(result))
    else:
        values = out if result is None else [result]
    # Pack f32 directly to compare native precision rather than promoted float64 bits.
    bits = [
        int.from_bytes(struct.pack("<f" if single else "<d", value), "little") for value in values
    ]
    assert bits == [int(word, 16) for word in expected.split(",")]
