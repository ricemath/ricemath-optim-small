"""Given / When / Then checks of the maturin wheel: pyo3 module, ctypes layer, workflow and docs."""

from __future__ import annotations

import os
import re
import tomllib
import zipfile
from pathlib import Path

import pyrmathoptimsmall as optim
import pytest
from pyrmathoptimsmall import _errors, _functions

ROOT = Path(__file__).resolve().parents[2]
REQUIRE = os.environ.get("RICEMATH_OPTIM_SMALL_REQUIRE_PYO3") == "1"
WHEEL = os.environ.get("RICEMATH_OPTIM_SMALL_WHEEL")
NATIVE = vars(optim)["_native_pyo3"]


def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when pyrmathoptimsmall imports, then _native_pyo3 is compiled."""
    if not REQUIRE:
        pytest.skip("RICEMATH_OPTIM_SMALL_REQUIRE_PYO3 is not 1 (the gate wheel step sets it)")
    assert NATIVE is not None, "pyrmathoptimsmall._native_pyo3 did not import"
    path = Path(NATIVE.__file__)
    assert path.suffix in {".so", ".pyd"}, path
    assert path.parent == Path(optim.__file__).parent, (path, optim.__file__)
    used = [
        name for name in _functions.PUBLIC if getattr(optim, name) is getattr(NATIVE, name, None)
    ]
    assert used, "no public name comes from the pyo3 module"


def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, when its file list is read, then it has the pyo3 and ctypes layers."""
    if not WHEEL:
        pytest.skip("RICEMATH_OPTIM_SMALL_WHEEL is not set (the gate wheel step sets it)")
    names = zipfile.ZipFile(WHEEL).namelist()
    module = re.compile(r"pyrmathoptimsmall/_native_pyo3\.(abi3\.so|pyd)")
    assert any(module.fullmatch(n) for n in names), names
    for name in ("__init__.py", "__init__.pyi", "_errors.py", "_functions.py", "_native.py"):
        assert f"pyrmathoptimsmall/{name}" in names, name
    assert "pyrmathoptimsmall/py.typed" in names
    libs = [n for n in names if n.startswith("pyrmathoptimsmall/_lib/")]
    assert any("ricemath_optim_small_capi" in n for n in libs), names


def test_maturin_config() -> None:
    """Given python/pyproject.toml, when read, then maturin builds pyo3 abi3 _native_pyo3."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text())
    assert data["build-system"]["build-backend"] == "maturin"
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathoptimsmall._native_pyo3"
    assert "pyo3/extension-module" in maturin["features"]  # abi3 is the default feature
    cargo = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text())
    assert cargo["features"]["abi3"] == ["pyo3/abi3-py311"]


def test_workflow_builds_without_publish() -> None:
    """Given wheels.yml, when read, then the builds cover all platforms; only publish uploads."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
    assert "maturin build --release --locked" in text
    assert "cibuildwheel" not in text
    runners = (
        "ubuntu-24.04",
        "ubuntu-24.04-arm",
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    )
    for runner in runners:
        assert f"os: {runner}," in text, runner
    assert "secrets" not in text
    jobs_part = text.partition("\njobs:\n")[2]
    build_part, _, publish_part = jobs_part.partition("\n  publish:\n")
    assert publish_part, "the publish job must exist"
    rest = build_part.replace("upload-artifact", "")
    assert not re.search(r"publish|twine|upload\b", rest)


def test_docs_name_pyo3_and_overhead() -> None:
    """Given docs/python.md, when read, then it names the pyo3 wheel and a call-overhead note."""
    text = (ROOT / "docs" / "python.md").read_text()
    assert "pyrmathoptimsmall._native_pyo3" in text
    assert "call overhead" in text.lower()


def test_public_names_in_both_layers() -> None:
    """Given both layers, when names are compared, then pyo3 names win and errors are shared."""
    if NATIVE is None:
        pytest.skip("the pyo3 module is not built in this run")
    names = [name for name in _functions.PUBLIC if hasattr(NATIVE, name)]
    assert names, "the pyo3 module exports no public name"
    for name in names:
        assert getattr(optim, name) is getattr(NATIVE, name), name
    assert vars(NATIVE)["_ERRORS"] is _errors
