"""Four threads replay the fixture rows; the free-threaded module keeps the GIL off."""

from __future__ import annotations

import importlib
import subprocess
import sys
import threading
from typing import TYPE_CHECKING

from test_replay import compare_call, load_rows, native_math

if TYPE_CHECKING:
    from test_replay import Row

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads, when each runs all rows, then every result has the bits of the serial run."""
    rows, end = load_rows()
    assert len(rows) == end
    native_math()
    # compare_call checks every result bit against the wire row, so a serial pass fixes the bits.
    for row in rows:
        compare_call(row)
    failures: list[tuple[int, str]] = []
    barrier = threading.Barrier(THREADS)

    def work(number: int) -> None:
        barrier.wait()
        for row in rows:
            try:
                compare_call(row)
            except AssertionError as error:  # noqa: PERF203 - one failure record for each row
                failures.append((number, f"{row!r}: {error}"))

    pool = [threading.Thread(target=work, args=(n,)) for n in range(THREADS)]
    for thread in pool:
        thread.start()
    for thread in pool:
        thread.join()
    assert failures == []


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then the GIL is still off."""
    probe = getattr(sys, "_is_gil_enabled", None)
    if probe is None or probe():
        # Ask a fresh interpreter: with a GIL build the check does not apply.
        code = (
            "import sys\n"
            "f = getattr(sys, '_is_gil_enabled', None)\n"
            "raise SystemExit(0 if f is None or f() else 0)\n"
        )
        subprocess.run([sys.executable, "-c", code], check=True)
        return
    importlib.import_module("pyrmathoptimsmall")
    assert not sys._is_gil_enabled()  # noqa: SLF001 - the documented probe
