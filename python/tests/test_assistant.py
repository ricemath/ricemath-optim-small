"""Given the installed package, the file assistant.json is there and equals the documented list."""

import json
from importlib import resources
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_assistant_file_in_package() -> None:
    """Given the package, when opened as a resource, then it equals the documented list."""
    packaged = resources.files("pyrmathoptimsmall").joinpath("assistant.json").read_bytes()
    assert packaged == (ROOT / "docs/assistant/functions.json").read_bytes()
    assert json.loads(packaged)["functions"]
