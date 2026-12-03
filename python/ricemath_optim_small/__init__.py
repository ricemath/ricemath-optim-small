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

options_default = _functions.PUBLIC["options_default"]
options_default_f32 = _functions.PUBLIC["options_default_f32"]
golden = _functions.PUBLIC["golden"]
golden_f32 = _functions.PUBLIC["golden_f32"]
bracket_min = _functions.PUBLIC["bracket_min"]
bracket_min_f32 = _functions.PUBLIC["bracket_min_f32"]
brent_min = _functions.PUBLIC["brent_min"]
brent_min_f32 = _functions.PUBLIC["brent_min_f32"]
gradient_richardson = _functions.PUBLIC["gradient_richardson"]
gradient_richardson_f32 = _functions.PUBLIC["gradient_richardson_f32"]
derivative_richardson = _functions.PUBLIC["derivative_richardson"]
derivative_richardson_f32 = _functions.PUBLIC["derivative_richardson_f32"]
gradient_fd = _functions.PUBLIC["gradient_fd"]
gradient_fd_f32 = _functions.PUBLIC["gradient_fd_f32"]
jacobian_fd = _functions.PUBLIC["jacobian_fd"]
jacobian_fd_f32 = _functions.PUBLIC["jacobian_fd_f32"]
hessian_fd = _functions.PUBLIC["hessian_fd"]
hessian_fd_f32 = _functions.PUBLIC["hessian_fd_f32"]
cholesky_factor = _functions.PUBLIC["cholesky_factor"]
cholesky_factor_f32 = _functions.PUBLIC["cholesky_factor_f32"]
cholesky_solve = _functions.PUBLIC["cholesky_solve"]
cholesky_solve_f32 = _functions.PUBLIC["cholesky_solve_f32"]
cholesky_logdet = _functions.PUBLIC["cholesky_logdet"]
cholesky_logdet_f32 = _functions.PUBLIC["cholesky_logdet_f32"]
cholesky_inverse = _functions.PUBLIC["cholesky_inverse"]
cholesky_inverse_f32 = _functions.PUBLIC["cholesky_inverse_f32"]
cholesky_rank1_update = _functions.PUBLIC["cholesky_rank1_update"]
cholesky_rank1_update_f32 = _functions.PUBLIC["cholesky_rank1_update_f32"]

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
