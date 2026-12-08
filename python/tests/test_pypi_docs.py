"""Check the documents that the PyPI page links to."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ["python-install.md", "python-wheels.md", "python-notes.md"]
EXAMPLES = ["python-install.md", "python-notes.md"]
BASE = "https://github.com/ricemath/ricemath-optim-small/blob/main/"
FENCE = re.compile(r"^```python\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def read(name: str) -> str:
    """Return the text of a document in docs/."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", NAMES)
def test_document(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no internal words."""
    text = read(name)
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        target = link.split("#")[0]
        if target and "://" not in target:
            assert (ROOT / "docs" / target).is_file(), link
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text.lower(), word


def test_urls_and_readme() -> None:
    """Given the metadata and the readme, when read, then they link the documents."""
    with (ROOT / "python" / "pyproject.toml").open("rb") as file:
        urls = tomllib.load(file)["project"]["urls"]
    readme = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert urls[key] == f"{BASE}docs/{name}"
        assert f"({urls[key]})" in readme
    assert urls["Changelog"] == f"{BASE}CHANGELOG.md"
    assert (ROOT / "CHANGELOG.md").is_file()


@pytest.mark.parametrize("name", EXAMPLES)
def test_python_blocks(name: str) -> None:
    """Given the Python blocks, when run in the environment of the tests, then each succeeds."""
    blocks = FENCE.findall(read(name))
    assert blocks
    for block in blocks:
        if block.startswith("# not run\n"):
            continue
        done = subprocess.run(  # noqa: S603 - the code is a tracked document of this repository
            [sys.executable, "-c", block], capture_output=True, text=True, check=False, timeout=30
        )
        assert done.returncode == 0, f"{block}\n{done.stderr}"
