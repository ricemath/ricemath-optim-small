"""Check the PyPI readme of the Python package: example output, links and text rules."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
STUBS = ROOT / "python" / "pyrmathoptimsmall" / "__init__.pyi"
EXAMPLE = re.compile(
    r"```python\n((?:(?!```).)+?)\n```\n\nOutput:\n\n```text\n(.*?)\n```",
    re.DOTALL,
)


def examples(document: str) -> list[tuple[str, str]]:
    """Return each python block with the text block that follows it."""
    found = [(m[1], m[2] + "\n") for m in EXAMPLE.finditer(document)]
    assert len(found) >= 2
    return found


def public_functions() -> list[str]:
    """Return the public function names of the type stubs, without the `_f32` forms."""
    names = re.findall(r"^def (\w+)\(", STUBS.read_text(), re.MULTILINE)
    return [name for name in names if not name.endswith("_f32")]


def test_readme_example_output() -> None:
    """Given the readme, when each example runs, then it prints the output on the page."""
    for code, expected in examples(README.read_text()):
        result = subprocess.run(
            [sys.executable, "-"],
            input=code,
            cwd=ROOT,
            env={**os.environ, "PYTHONPATH": str(ROOT / "python")},
            capture_output=True,
            text=True,
            check=True,
            timeout=20,
        )
        assert result.stderr == ""
        assert result.stdout == expected, code


def test_readme_function_sections() -> None:
    """Given the readme, when compared with the stubs, then each function has a full section."""
    document = README.read_text()
    stubs = STUBS.read_text()
    labels = (
        "In plain words",
        "Call",
        "Inputs",
        "Result",
        "Errors",
        "Example",
        "Method",
    )
    for name in public_functions():
        assert f"\n### `{name}`\n" in document, name
        section = document.split(f"\n### `{name}`\n", 1)[1].split("\n#", 1)[0]
        for label in labels:
            assert f"- **{label}:**" in section, (name, label)
        assert f"`def {name}(" in section, name
        if f"def {name}_f32(" in stubs:
            assert f"`{name}_f32`" in section, name


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and sections are in order."""
    document = README.read_text()
    assert document.splitlines()[0] == "# pyrmathoptimsmall"
    assert document.splitlines()[2].startswith("**Languages:**")
    install = document.split("## Install\n", 1)[1]
    assert "pip install pyrmathoptimsmall" in install
    assert "import pyrmathoptimsmall as optim" in install
    rest = document
    headings = (
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    )
    for heading in headings:
        assert f"\n## {heading}\n" in rest, heading
        rest = rest.split(f"\n## {heading}\n", 1)[1]
    assert "https://justanyone.com" in rest
    assert "MIT" in rest
    assert rest.rstrip().endswith("<!-- user-page -->")
    assert "### 0.1.2 (2026-12-14)" in document
    assert "### 0.1.1 (2026-12-13)" in document


def test_readme_links_absolute() -> None:
    """Given the readme, when its links are read, then each is absolute or an in-page link."""
    document = README.read_text()
    links = re.findall(r"\]\(([^)]+)\)", document) + re.findall(r"<([a-z]+:[^>]+)>", document)
    assert links
    anchors = set(re.findall(r"^#+ +`?(\w+)", document, re.MULTILINE))
    for link in links:
        if link.startswith("#"):
            assert link[1:] in anchors, link
        else:
            assert link.startswith("https://"), link


def test_readme_forbidden_text() -> None:
    """Given the readme, when read, then it has no repository work text."""
    document = README.read_text()
    for text in (
        "factory-progress",
        "dev-0",
        "owner",
        "path/to/",
        "fixture",
        "PLAN.md",
    ):
        assert text not in document, text


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names README.md and the project URLs."""
    text = (ROOT / "python" / "pyproject.toml").read_text()
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        assert urls[key].startswith("https://github.com/ricemath/ricemath-optim-small"), key


def test_python_guide_install() -> None:
    """Given docs/python.md, when read, then Install has pip and a build from source."""
    document = (ROOT / "docs" / "python.md").read_text()
    install = document.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathoptimsmall" in install
    assert "maturin build" in install
    assert "not published" not in document
    assert "not yet published" not in document
