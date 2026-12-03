"""Given the native library, verify the public Python contract and callback safety."""

import ast
import dataclasses
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_optim_small as optim

ROOT = Path(__file__).resolve().parents[2]


def test_public_contract() -> None:
    """Given the stubs, when inspected, then exports and parameter names agree."""
    tree = ast.parse((ROOT / "python/ricemath_optim_small/__init__.pyi").read_text())
    definitions = {node.name: node for node in tree.body if hasattr(node, "name")}
    assert set(optim.__all__) - {"__version__"} <= definitions.keys()
    for name in optim.__all__:
        if isinstance(definitions.get(name), ast.FunctionDef):
            assert list(inspect.signature(getattr(optim, name)).parameters) == [
                arg.arg for arg in definitions[name].args.args
            ]
    assert f'version = "{optim.__version__}"' in (ROOT / "Cargo.toml").read_text()
    with pytest.raises(dataclasses.FrozenInstanceError):
        optim.options_default().max_iter = 1


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the loader names both locations."""
    missing = tmp_path / "absent.so"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_optim_small"],
        env={**os.environ, "RICEMATH_OPTIM_SMALL_LIB": str(missing)},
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
