"""Given the root and python/pyo3 manifests, verify the workspace exclude and the pyo3 package."""

from __future__ import annotations

import json
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PYO3 = ROOT / "python" / "pyo3"
ROOT_TOML = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))


def test_workspace_excludes_pyo3() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    out = subprocess.run(
        ["/usr/bin/env", "cargo", "metadata", "--offline", "--no-deps", "--format-version=1"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        timeout=50,
    ).stdout
    roots = [Path(p["manifest_path"]).parent for p in json.loads(out)["packages"]]
    assert sorted(r.relative_to(ROOT).as_posix() for r in roots) == [".", "capi", "wasm"]
    assert ROOT_TOML["workspace"]["members"] == ["capi", "wasm"]
    assert ROOT_TOML["workspace"]["exclude"] == ["python/pyo3"]


def test_pyo3_manifest() -> None:
    """Given python/pyo3/Cargo.toml, then cdylib, pinned pyo3, path crate and root lint tables."""
    pkg = tomllib.loads((PYO3 / "Cargo.toml").read_text(encoding="utf-8"))
    assert pkg["lib"]["crate-type"] == ["cdylib"]
    pyo3 = pkg["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert pyo3["version"].count(".") == 2
    assert pyo3["features"] == ["extension-module"]
    assert pkg["features"]["default"] == ["abi3"]
    assert pkg["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert pkg["features"]["free-threaded"] == []
    assert pkg["dependencies"]["ricemath-optim-small"] == {"path": "../.."}
    assert pkg["lints"] == {"workspace": True}
    assert pkg["workspace"]["lints"] == ROOT_TOML["workspace"]["lints"]
    assert (PYO3 / "Cargo.lock").is_file()
