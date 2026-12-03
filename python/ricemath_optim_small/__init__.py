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
    "OptimSmallError",
    "Options",
    "PanicError",
    "Scalar",
    "Stop",
    "UnknownError",
    "__version__",
    "bracket_min",
    "bracket_min_f32",
    "brent_min",
    "brent_min_f32",
    "cholesky_factor",
    "cholesky_factor_f32",
    "cholesky_inverse",
    "cholesky_inverse_f32",
    "cholesky_logdet",
    "cholesky_logdet_f32",
    "cholesky_rank1_update",
    "cholesky_rank1_update_f32",
    "cholesky_solve",
    "cholesky_solve_f32",
    "derivative_richardson",
    "derivative_richardson_f32",
    "golden",
    "golden_f32",
    "gradient_fd",
    "gradient_fd_f32",
    "gradient_richardson",
    "gradient_richardson_f32",
    "hessian_fd",
    "hessian_fd_f32",
    "jacobian_fd",
    "jacobian_fd_f32",
    "options_default",
    "options_default_f32",
]
