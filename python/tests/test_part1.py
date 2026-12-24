"""Given the native library, verify the public Python contract and callback safety."""

import ast
import dataclasses
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pyrmathoptimsmall as optim
import pytest
from pyrmathoptimsmall._errors import check
from pyrmathoptimsmall._native import Detail

ROOT = Path(__file__).resolve().parents[2]


def test_public_contract() -> None:
    """Given the stubs, when inspected, then exports and parameter names agree."""
    tree = ast.parse((ROOT / "python/pyrmathoptimsmall/__init__.pyi").read_text())
    definitions = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    exported: list[str] = vars(optim)["__all__"]
    assert set(exported) - {"__version__"} <= definitions.keys()
    for name in exported:
        definition = definitions.get(name)
        if isinstance(definition, ast.FunctionDef):
            assert list(inspect.signature(getattr(optim, name)).parameters) == [
                arg.arg for arg in definition.args.args + definition.args.kwonlyargs
            ]
    assert f'version = "{optim.__version__}"' in (ROOT / "Cargo.toml").read_text()
    options = optim.options_default()
    for field in dataclasses.fields(options):
        with pytest.raises(dataclasses.FrozenInstanceError):
            setattr(options, field.name, getattr(options, field.name))


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the loader names both locations."""
    missing = tmp_path / "absent.so"
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathoptimsmall"],
        env=os.environ | {"RICEMATH_OPTIM_SMALL_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert "target/release" in result.stderr


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    ("name", "arguments"),
    [
        ("golden", [0.0, 4.0]),
        ("bracket_min", [0.0, 1.0]),
        ("brent_min", [0.0, 4.0]),
        ("derivative_richardson", [2.0]),
        ("gradient_richardson", [[2.0], [0.0]]),
        ("gradient_fd", [[2.0], [0.0]]),
        ("hessian_fd", [[2.0], [0.0]]),
        ("jacobian_fd", [[2.0], [2.0], [0.0], [0.0]]),
    ],
)
def test_callback_exception(name: str, arguments: list, *, single: bool) -> None:
    """Given a failing callable, when C calls it, then the original exception survives."""
    error = LookupError("callback failed")

    def fail(*_args: object) -> None:
        raise error

    with pytest.raises(LookupError) as caught:
        getattr(optim, name + ("_f32" if single else ""))(fail, *arguments)
    assert caught.value is error


def identity(x: tuple[float, ...]) -> float:
    """Return the first component without arithmetic in the callback."""
    return x[0]


def residual(x: tuple[float, ...], out: list[float]) -> None:
    """Fill a linear residual for the forward Jacobian."""
    out[0] = x[0]


def square(x: float) -> float:
    """Return the quadratic objective with one rounded product."""
    return x * x


# Hex bits from one direct Rust-core run; these are not oracle fixtures.
CORE_BITS = [
    (
        False,
        1,
        "golden",
        (
            "be1cad66a7a4a890,3c49b31f449e1b83,be4ac8fe37667eb2,"
            "3e50fa2beb5ffd44,4043800000000000,4044800000000000,"
            "0000000000000000"
        ),
    ),
    (
        False,
        1,
        "brent_min",
        (
            "bc9c000000000000,3948800000000000,be50000001c00000,"
            "3e4ffffffc800000,4014000000000000,4018000000000000,"
            "0000000000000000"
        ),
    ),
    (
        False,
        1,
        "bracket_min",
        (
            "3ff0000000000000,bfe3c6ef372fe950,c009e3779b97f4a8,"
            "3ff0000000000000,3fd8722191a02d62,4024f1bbcdcbfa54,"
            "4010000000000000"
        ),
    ),
    (False, 1, "gradient_richardson", ("3ff0000000000000,4010000000000000")),
    (False, 1, "derivative_richardson", ("3ff0000000000000,4010000000000000")),
    (False, 1, "gradient_fd", ("3ff0000000000000,4000000000000000")),
    (False, 1, "jacobian_fd", ("3ff0000000000000,3ff0000000000000")),
    (False, 1, "hessian_fd", ("0000000000000000,4008000000000000")),
    (False, 1, "cholesky_factor", ("4000000000000000")),
    (False, 1, "cholesky_solve", ("3fd0000000000000")),
    (False, 1, "cholesky_logdet", ("3ff62e42fefa39ef")),
    (False, 1, "cholesky_inverse", ("3fd0000000000000")),
    (False, 1, "cholesky_rank1_update", ("4001e3779b97f4a8,3ff0000000000000")),
    (
        False,
        2,
        "golden",
        (
            "3e1e4685b32811b0,3c4ca4d61b098d9f,be48e495dc33fd99,"
            "3e45820ce8a5fbbe,4044800000000000,4045800000000000,"
            "0000000000000000"
        ),
    ),
    (
        False,
        2,
        "brent_min",
        (
            "bcac000000000000,3968800000000000,be50000003800001,"
            "3e4ffffff9000002,4014000000000000,4018000000000000,"
            "0000000000000000"
        ),
    ),
    (
        False,
        2,
        "bracket_min",
        (
            "4000000000000000,bff3c6ef372fe950,c019e3779b97f4a8,"
            "4010000000000000,3ff8722191a02d62,4044f1bbcdcbfa54,"
            "4010000000000000"
        ),
    ),
    (False, 2, "gradient_richardson", ("3ff0000000000000,4010000000000000")),
    (False, 2, "derivative_richardson", ("3ff0000000000000,4010000000000000")),
    (False, 2, "gradient_fd", ("3ff0000000000000,4000000000000000")),
    (False, 2, "jacobian_fd", ("3ff0000000000000,3ff0000000000000")),
    (False, 2, "hessian_fd", ("0000000000000000,4008000000000000")),
    (False, 2, "cholesky_factor", ("4010000000000000")),
    (False, 2, "cholesky_solve", ("3fc0000000000000")),
    (False, 2, "cholesky_logdet", ("40062e42fefa39ef")),
    (False, 2, "cholesky_inverse", ("3fb0000000000000")),
    (False, 2, "cholesky_rank1_update", ("4011e3779b97f4a8,4000000000000000")),
    (True, 1, "golden", ("b720ecb0,2eca516e,b9356ba0,39859b3b,41980000,41a80000,00000000")),
    (True, 1, "brent_min", ("b2800000,25800000,b9b506f3,39b502f3,40a00000,40c00000,00000000")),
    (True, 1, "bracket_min", ("3f800000,bf1e377a,c04f1bbe,3f800000,3ec3910d,41278de0,40800000")),
    (True, 1, "gradient_richardson", ("3f800000,40800000")),
    (True, 1, "derivative_richardson", ("3f800000,40800000")),
    (True, 1, "gradient_fd", ("3f800000,40000000")),
    (True, 1, "jacobian_fd", ("3f800000,3f800000")),
    (True, 1, "hessian_fd", ("00000000,40400000")),
    (True, 1, "cholesky_factor", ("40000000")),
    (True, 1, "cholesky_solve", ("3e800000")),
    (True, 1, "cholesky_logdet", ("3fb17218")),
    (True, 1, "cholesky_inverse", ("3e800000")),
    (True, 1, "cholesky_rank1_update", ("400f1bbd,3f800000")),
    (True, 2, "golden", ("b7a0ecb0,2fca516e,b9b56ba0,393fb210,41a00000,41b00000,00000000")),
    (True, 2, "brent_min", ("b3000000,26800000,b9b508f3,39b500f3,40a00000,40c00000,00000000")),
    (True, 2, "bracket_min", ("40000000,bf9e377a,c0cf1bbe,40800000,3fc3910d,42278de0,40800000")),
    (True, 2, "gradient_richardson", ("3f800000,40800000")),
    (True, 2, "derivative_richardson", ("3f800000,40800000")),
    (True, 2, "gradient_fd", ("3f800000,40000000")),
    (True, 2, "jacobian_fd", ("3f800000,3f800000")),
    (True, 2, "hessian_fd", ("00000000,40400000")),
    (True, 2, "cholesky_factor", ("40800000")),
    (True, 2, "cholesky_solve", ("3e000000")),
    (True, 2, "cholesky_logdet", ("40317218")),
    (True, 2, "cholesky_inverse", ("3d800000")),
    (True, 2, "cholesky_rank1_update", ("408f1bbd,40000000")),
]


@pytest.mark.parametrize(("single", "variant", "name", "expected"), CORE_BITS)
def test_core_bits(name: str, variant: int, expected: str, *, single: bool) -> None:
    """Given two valid inputs per precision, when called, then all core result bits agree."""
    z = float(variant)
    x, output, vector = [z], [0.0], [z]
    lower = [2 * z]
    arguments = {
        "golden": [square, -z, 3 * z],
        "brent_min": [square, -z, 3 * z],
        "bracket_min": [square, z, 2 * z],
        "gradient_richardson": [identity, x, output],
        "derivative_richardson": [lambda x: x, z],
        "gradient_fd": [identity, x, output],
        "hessian_fd": [identity, x, output],
        "jacobian_fd": [residual, x, [z], output, [0.0]],
        "cholesky_factor": [[4 * z * z], 1],
        "cholesky_solve": [lower, 1, output],
        "cholesky_logdet": [lower, 1],
        "cholesky_inverse": [lower, 1, output],
        "cholesky_rank1_update": [lower, 1, vector],
    }[name]
    if name == "cholesky_solve":
        output[0] = z
    result = getattr(optim, name + ("_f32" if single else ""))(*arguments)
    if dataclasses.is_dataclass(result) and not isinstance(result, type):
        values = dataclasses.astuple(result)
    elif name.startswith(("gradient", "hessian", "jacobian")):
        values = (*output, result)
    elif name == "cholesky_factor":
        values = arguments[0]
    elif name == "cholesky_rank1_update":
        values = (*lower, *vector)
    else:
        values = output if result is None else [result]
    # Pack f32 directly rather than comparing its promoted Python float bits.
    bits = [
        int.from_bytes(struct.pack("<f" if single else "<d", value), "little") for value in values
    ]
    assert bits == [int(word, 16) for word in expected.split(",")]
    assert x == [z]


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    "name", ["golden", "brent_min", "bracket_min", "gradient_fd", "cholesky_factor"]
)
def test_error_detail(name: str, *, single: bool) -> None:
    """Given invalid inputs in each module, when called, then error metadata stays intact."""
    options = dataclasses.replace(optim.options_default(), xtol_abs=-1)
    if name in {"golden", "brent_min"}:
        args = [square, 0.0, 1.0, options]
        status, field, position, reason = 1281, "xtol_abs", 4, "must be finite and at least 0"
    else:
        args, status, field, position, reason = {
            "bracket_min": ([square, 1.0, 1.0], 1025, "b", 3, "must differ from a"),
            "gradient_fd": ([identity, [], []], 769, "x", 2, "must be nonempty and finite"),
            "cholesky_factor": ([[-1.0], 1], 4, "", None, ""),
        }[name]
    error_type = optim.NotPositiveDefiniteError if status == 4 else optim.InvalidInputError
    with pytest.raises(error_type) as caught:
        getattr(optim, name + ("_f32" if single else ""))(*args)
    error = caught.value
    assert (error.status, error.name, error.position, error.reason) == (
        status,
        field,
        position,
        reason,
    )
    assert error.kind == status & 255
    assert error.index == (0 if name == "cholesky_factor" else None)
    assert error.found is None


@pytest.mark.parametrize("single", [False, True])
def test_numeric_errors_and_signed_zero(*, single: bool) -> None:
    """Given numeric failure or negative zero, when called, then metadata and sign survive."""
    suffix = "_f32" if single else ""
    with pytest.raises(optim.NonFiniteValueError) as caught:
        getattr(optim, "gradient_fd" + suffix)(lambda _x: float("nan"), [1.0], [0.0])
    assert caught.value.found == 2
    assert caught.value.kind_name == "non_finite_value"
    options = dataclasses.replace(optim.options_default(), max_iter=1)
    with pytest.raises(optim.IterationLimitError) as caught:
        getattr(optim, "golden" + suffix)(square, 0.0, 4.0, options)
    assert caught.value.found == 1
    assert caught.value.position is None
    result = getattr(optim, "golden" + suffix)(lambda _x: -0.0, 0.0, 1.0)
    assert struct.pack("<d", result.value) == struct.pack("<d", -0.0)


@pytest.mark.parametrize(
    ("kind", "error_type"),
    list(
        enumerate(
            [
                optim.InvalidInputError,
                optim.NonFiniteValueError,
                optim.IterationLimitError,
                optim.NotPositiveDefiniteError,
                optim.NullPointerError,
                optim.PanicError,
                optim.UnknownError,
            ],
            start=1,
        )
    ),
)
def test_error_kinds_and_presence(kind: int, error_type: type[optim.OptimSmallError]) -> None:
    """Given C presence flags, when decoded, then zero is present and unset fields are absent."""
    detail = Detail(set=31, field=b"x", reason=b"failure")
    with pytest.raises(error_type) as caught:
        check(kind, detail)
    error = caught.value
    assert (error.expected, error.found, error.index) == (0, 0, 0)
    assert (error.expected_value, error.found_value) == (0.0, 0.0)
    assert (error.name, error.reason, error.position) == ("x", "failure", None)
    check(0, detail)
