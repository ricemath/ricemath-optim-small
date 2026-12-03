"""Check the executable Python example and the documented public API."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_optim_small as optim

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read the nonempty output block immediately after its example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    match = re.match(r"\s*```text\n(.+?)\n```", document.split(marker)[1], re.DOTALL)
    assert match is not None
    assert match[1].strip()
    return match[1] + "\n"


def test_example_output() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = output_block(document, "python/examples/example.py")
    native = output_block((ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c")
    result = subprocess.run(
        ["/usr/bin/env", sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stderr == ""
    assert result.stdout == expected == native


def test_documented_api() -> None:
    """Given the guide, when read, then required sections and all exports are present."""
    document = (ROOT / "docs/python.md").read_text()
    headings = ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example")
    rest = document
    for heading in headings:
        _, rest = rest.split(f"## {heading}", 1)
    api = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    table_names = set(
        re.findall(
            r"`([^`]+)`",
            "\n".join(line.split("|")[1] for line in api.splitlines() if line.startswith("| ")),
        )
    )
    assert set(optim.__all__) <= table_names
