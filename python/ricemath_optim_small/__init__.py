"""Pure-Python ctypes bindings for the C library of ricemath-optim-small."""

from __future__ import annotations

from . import _functions
from ._errors import (
    InvalidInputError,
    IterationLimitError,
    NonFiniteValueError,
    NotPositiveDefiniteError,
    NullPointerError,
    OptimSmallError,
    PanicError,
    UnknownError,
)
from ._functions import Bracket, Derivative, Minimum, Options, Scalar, Stop
from ._native import LIB, LibraryNotFoundError

globals().update(_functions.PUBLIC)

__version__ = (LIB.rm_optimsmall_version() or b"").decode()
__all__ = sorted(
    [
        "Bracket",
        "Derivative",
        "InvalidInputError",
        "IterationLimitError",
        "LibraryNotFoundError",
        "Minimum",
        "NonFiniteValueError",
        "NotPositiveDefiniteError",
        "NullPointerError",
        "OptimSmallError",
        "Options",
        "PanicError",
        "Scalar",
        "Stop",
        "UnknownError",
        "__version__",
        *_functions.PUBLIC,
    ]
)
