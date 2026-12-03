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
from ._functions import Bracket, Derivative, Options, Scalar, Stop
from ._native import LIB, LibraryNotFoundError

globals().update({name: getattr(_functions, name) for name in _functions.NAMES})

__version__ = (LIB.rm_optimsmall_version() or b"").decode()
__all__ = [
    "Bracket",
    "Derivative",
    "InvalidInputError",
    "IterationLimitError",
    "LibraryNotFoundError",
    "NonFiniteValueError",
    "NotPositiveDefiniteError",
    "NullPointerError",
    "Options",
    "OptimSmallError",
    "PanicError",
    "Scalar",
    "Stop",
    "UnknownError",
    "__version__",
]

__all__ += _functions.NAMES
