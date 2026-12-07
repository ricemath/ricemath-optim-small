"""Given the root and python/pyo3 manifests, verify the workspace exclude and the pyo3 package."""

from __future__ import annotations

import json
import shutil
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PYO3 = ROOT / "python" / "pyo3"


def manifest(path: Path) -> dict:
    """Read one Cargo.toml."""
    return tomllib.loads(path.read_text(encoding="utf-8"))


def test_workspace_excludes_pyo3() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    cargo = shutil.which("cargo")
    assert cargo, "cargo is not on PATH"
    out = subprocess.run(  # noqa: S603
        [cargo, "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
        timeout=50,
    ).stdout
    metadata = json.loads(out)
    names = sorted(p["name"] for p in metadata["packages"])
    assert names == [
        "ricemath-optim-small",
        "ricemath-optim-small-capi",
        "ricemath-optim-small-wasm",
    ]
    roots = sorted(
        Path(p["manifest_path"]).parent.relative_to(ROOT).as_posix() for p in metadata["packages"]
    )
    assert roots == [".", "capi", "wasm"]
    workspace = manifest(ROOT / "Cargo.toml")["workspace"]
    assert workspace["members"] == ["capi", "wasm"]
    assert workspace["exclude"] == ["python/pyo3"]


def test_pyo3_manifest() -> None:
    """Given python/pyo3/Cargo.toml, then cdylib, pinned pyo3, path crate and root lint tables."""
    pkg = manifest(PYO3 / "Cargo.toml")
    assert pkg["lib"]["crate-type"] == ["cdylib"]
    pyo3 = pkg["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert pyo3["version"].count(".") == 2
    assert sorted(pyo3["features"]) == ["abi3-py311", "extension-module"]
    assert pkg["dependencies"]["ricemath-optim-small"] == {"path": "../.."}
    assert pkg["lints"] == {"workspace": True}
    assert pkg["workspace"]["lints"] == manifest(ROOT / "Cargo.toml")["workspace"]["lints"]
    assert (PYO3 / "Cargo.lock").is_file()
