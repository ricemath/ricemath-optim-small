"""Four threads replay the fixture rows; the free-threaded module keeps the GIL off."""

from __future__ import annotations

import importlib
import sys
import threading

from test_replay import compare_call, load_rows, native_math

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads, when each runs all rows, then each result has the serial bits."""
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
            except AssertionError as error:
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
        # No free-threaded build, or the GIL was already on before the import: nothing to keep.
        assert sys.version_info >= (3, 11)
        return
    importlib.import_module("pyrmathoptimsmall")
    assert not probe()
