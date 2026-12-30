"""Check that the import of the package does not turn the GIL on."""

from __future__ import annotations

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
PROBE = ROOT / "python/tests/gil_probe.py"


def same_or_off(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the pair is right for this kind of Python."""
    return (not before and not after) if free_threaded else before == after


def test_import_keeps_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is right."""
    done = subprocess.run(
        [sys.executable, "-"],
        input=PROBE.read_text(encoding="utf-8"),
        env={**os.environ, "PYTHONPATH": str(ROOT / "python")},
        capture_output=True,
        text=True,
        check=True,
        timeout=20,
    )
    before, after = (word == "True" for word in done.stdout.split())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert same_or_off(before=before, after=after, free_threaded=free)


def test_compare_rejects_wrong_pair() -> None:
    """Given a wrong pair, when compared, then it is refused."""
    assert not same_or_off(before=False, after=True, free_threaded=False)
    assert not same_or_off(before=True, after=False, free_threaded=False)
    assert not same_or_off(before=False, after=True, free_threaded=True)
    assert not same_or_off(before=True, after=True, free_threaded=True)
    assert same_or_off(before=False, after=False, free_threaded=True)
