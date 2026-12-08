"""Check the PyPI readme of the Python package: example output, links and text rules."""

import re
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"


def example_and_output(document: str) -> tuple[str, str]:
    """Return the first python block and the text block that follows it."""
    match = re.search(r"```python\n(.+?)\n```.*?```text\n(.*?)\n```", document, re.DOTALL)
    assert match is not None
    assert match[2].strip()
    return match[1], match[2] + "\n"


def test_readme_example_output() -> None:
    """Given the readme, when its example runs, then it prints the documented output."""
    code, expected = example_and_output(README.read_text())
    result = subprocess.run(
        ["/usr/bin/env", "python3", "-"],
        input=code,
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stderr == ""
    assert result.stdout == expected


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and sections are in order."""
    document = README.read_text()
    assert document.splitlines()[0] == "# pyrmathoptimsmall"
    assert "pip install pyrmathoptimsmall" in document.split("## Install\n", 1)[1]
    rest = document
    for heading in (
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ):
        assert f"\n## {heading}\n" in rest, heading
        rest = rest.split(f"\n## {heading}\n", 1)[1]
    assert "MIT OR Apache-2.0" in rest
    assert "https://crates.io/crates/ricemath-optim-small" in document


def test_readme_links_absolute() -> None:
    """Given the readme, when its links are read, then each starts with https://."""
    document = README.read_text()
    links = re.findall(r"\]\(([^)]+)\)", document) + re.findall(r"<([a-z]+:[^>]+)>", document)
    assert links
    for link in links:
        assert link.startswith("https://"), link


def test_readme_forbidden_text() -> None:
    """Given the readme, when read, then it has no repository work text."""
    document = README.read_text()
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in document, text


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names README.md and the project URLs."""
    text = (ROOT / "python" / "pyproject.toml").read_text()
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert urls[key].startswith("https://"), key


def test_python_guide_install() -> None:
    """Given docs/python.md, when read, then Install has pip and a build from source."""
    document = (ROOT / "docs" / "python.md").read_text()
    install = document.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathoptimsmall" in install
    assert "maturin build" in install
    assert "not published" not in document
    assert "not yet published" not in document
