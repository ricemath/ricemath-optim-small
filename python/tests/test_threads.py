"""Compare independent concurrent fixture calls with their serial results."""

from __future__ import annotations

import functools
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from typing import TYPE_CHECKING

import ricemath_optim_small as optim
from test_replay import FUNCTIONS, compare_call, load_rows, native_math

if TYPE_CHECKING:
    from collections.abc import Callable

    import pytest
    from test_replay import Row


def test_threads_equal_serial(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given eight workers, when all rows run four times, then bits and errors match."""
    # The C library has no state. Each call makes its own detail struct; ctypes
    # releases the lock during C calls and reacquires it for Python callbacks.
    rows, end = load_rows()
    assert len(rows) == end
    native_math()  # Build callback math once before concurrent use of the cached helper.
    local = threading.local()

    def recording(function: Callable) -> Callable:
        @functools.wraps(function)
        def call(*args: object, **kwargs: object) -> object:
            try:
                return function(*args, **kwargs)
            except optim.OptimSmallError as error:
                local.error = (type(error), error.status, error.name)
                raise

        return call

    for function, _ in FUNCTIONS.values():
        for suffix in ("", "_f32"):
            name = function.__name__ + suffix
            monkeypatch.setattr(optim, name, recording(getattr(optim, name)))

    def replay(row: Row) -> tuple | None:
        local.error = None
        # compare_call checks every result bit (including mutated outputs) against
        # the same immutable wire row in serial and in concurrent execution.
        compare_call(row)
        return local.error

    started = time.monotonic()
    serial = [replay(row) for row in rows]
    with ThreadPoolExecutor(max_workers=8) as pool:
        concurrent = list(pool.map(replay, rows * 4))
    assert concurrent == serial * 4
    assert time.monotonic() - started < 20
