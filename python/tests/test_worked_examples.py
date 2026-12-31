"""Run each Python block in the worked examples page and compare its output."""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EXAMPLE = re.compile(
    r"^## .+?\n(.*?```python\n(.*?)\n```\n\nResult:\n\n```text\n(.*?)\n```)",
    re.MULTILINE | re.DOTALL,
)


def test_worked_example_output() -> None:
    """Given each Python example, when it runs, then the page shows its output."""
    document = (ROOT / "docs/pages/examples.md").read_text(encoding="utf-8")
    examples = [(match[2], match[3] + "\n") for match in EXAMPLE.finditer(document)]
    assert len(examples) == 3
    for code, expected in examples:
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
