"""Python bindings for ricemath-optim-small: the pyo3 module when present, else ctypes."""

from __future__ import annotations

import importlib

from . import _errors, _forms, _functions
from ._batch import curve_inverse_batch, curve_value_batch
from ._curves import (
    Curve,
    curve_covariance,
    curve_fit,
    curve_gradient,
    curve_half_response,
    curve_half_response_u,
    curve_inverse,
    curve_inverse_u,
    curve_start,
    curve_value,
    curve_value_u,
    curve_work_len,
)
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
from ._nnls import PUBLIC as _NNLS
from ._odr import PUBLIC as _ODR

try:
    _native_pyo3 = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _native_pyo3 = None
else:
    # The pyo3 functions raise the classes of _errors.py, so one `except` catches both layers.
    vars(_native_pyo3)["_ERRORS"] = _errors
# Each public name comes from the pyo3 module when it has it, else from the ctypes layer.
_PUBLIC = _forms.apply(
    {name: getattr(_native_pyo3, name, f) for name, f in _functions.PUBLIC.items()}
)

odr_fit = _ODR["odr_fit"]
odr_fit_f32 = _ODR["odr_fit_f32"]
odr_fit_cov = _ODR["odr_fit_cov"]
odr_fit_cov_f32 = _ODR["odr_fit_cov_f32"]
odr_fit_fd = _ODR["odr_fit_fd"]
odr_fit_fd_f32 = _ODR["odr_fit_fd_f32"]
odr_fit_implicit = _ODR["odr_fit_implicit"]
odr_fit_implicit_f32 = _ODR["odr_fit_implicit_f32"]
odr_fixed = _ODR["odr_fixed"]
odr_fixed_f32 = _ODR["odr_fixed_f32"]
odr_work_len = _ODR["odr_work_len"]
nnls = _NNLS["nnls"]
nnls_f32 = _NNLS["nnls_f32"]
nnls_weighted = _NNLS["nnls_weighted"]
nnls_weighted_f32 = _NNLS["nnls_weighted_f32"]
bounded_least_squares = _NNLS["bounded_least_squares"]
bounded_least_squares_f32 = _NNLS["bounded_least_squares_f32"]
nnls_covariance = _NNLS["nnls_covariance"]
nnls_covariance_f32 = _NNLS["nnls_covariance_f32"]
nnls_with_sum_constraint = _NNLS["nnls_with_sum_constraint"]
nnls_with_sum_constraint_f32 = _NNLS["nnls_with_sum_constraint_f32"]
nnls_work_len = _NNLS["nnls_work_len"]
bracket_min = _PUBLIC["bracket_min"]
bracket_min_f32 = _PUBLIC["bracket_min_f32"]
brent_min = _PUBLIC["brent_min"]
brent_min_f32 = _PUBLIC["brent_min_f32"]
cholesky_factor = _PUBLIC["cholesky_factor"]
cholesky_factor_f32 = _PUBLIC["cholesky_factor_f32"]
cholesky_inverse = _PUBLIC["cholesky_inverse"]
cholesky_inverse_f32 = _PUBLIC["cholesky_inverse_f32"]
cholesky_logdet = _PUBLIC["cholesky_logdet"]
cholesky_logdet_f32 = _PUBLIC["cholesky_logdet_f32"]
cholesky_rank1_update = _PUBLIC["cholesky_rank1_update"]
cholesky_rank1_update_f32 = _PUBLIC["cholesky_rank1_update_f32"]
cholesky_solve = _PUBLIC["cholesky_solve"]
cholesky_solve_f32 = _PUBLIC["cholesky_solve_f32"]
correlation = _PUBLIC["correlation"]
correlation_f32 = _PUBLIC["correlation_f32"]
covariance = _PUBLIC["covariance"]
covariance_f32 = _PUBLIC["covariance_f32"]
covariance_unscaled = _PUBLIC["covariance_unscaled"]
covariance_unscaled_f32 = _PUBLIC["covariance_unscaled_f32"]
derivative_richardson = _PUBLIC["derivative_richardson"]
derivative_richardson_f32 = _PUBLIC["derivative_richardson_f32"]
golden = _PUBLIC["golden"]
golden_f32 = _PUBLIC["golden_f32"]
gradient_fd = _PUBLIC["gradient_fd"]
gradient_fd_f32 = _PUBLIC["gradient_fd_f32"]
gradient_richardson = _PUBLIC["gradient_richardson"]
gradient_richardson_f32 = _PUBLIC["gradient_richardson_f32"]
hessian_fd = _PUBLIC["hessian_fd"]
hessian_fd_f32 = _PUBLIC["hessian_fd_f32"]
jacobian_fd = _PUBLIC["jacobian_fd"]
jacobian_fd_f32 = _PUBLIC["jacobian_fd_f32"]
levenberg_marquardt = _PUBLIC["levenberg_marquardt"]
levenberg_marquardt_f32 = _PUBLIC["levenberg_marquardt_f32"]
levenberg_marquardt_fd = _PUBLIC["levenberg_marquardt_fd"]
levenberg_marquardt_fd_f32 = _PUBLIC["levenberg_marquardt_fd_f32"]
levenberg_marquardt_robust = _PUBLIC["levenberg_marquardt_robust"]
levenberg_marquardt_robust_f32 = _PUBLIC["levenberg_marquardt_robust_f32"]
levenberg_marquardt_weighted = _PUBLIC["levenberg_marquardt_weighted"]
levenberg_marquardt_weighted_f32 = _PUBLIC["levenberg_marquardt_weighted_f32"]
lm_robust_work_len = _PUBLIC["lm_robust_work_len"]
lm_robust_work_len_f32 = _PUBLIC["lm_robust_work_len_f32"]
lm_work_len = _PUBLIC["lm_work_len"]
lm_work_len_f32 = _PUBLIC["lm_work_len_f32"]
nelder_mead = _PUBLIC["nelder_mead"]
bfgs = _PUBLIC["bfgs"]
bfgs_f32 = _PUBLIC["bfgs_f32"]
bfgs_work_len = _PUBLIC["bfgs_work_len"]
bfgs_work_len_f32 = _PUBLIC["bfgs_work_len_f32"]
bfgs_fd = _PUBLIC["bfgs_fd"]
bfgs_fd_f32 = _PUBLIC["bfgs_fd_f32"]
bfgs_fd_work_len = _PUBLIC["bfgs_fd_work_len"]
bfgs_fd_work_len_f32 = _PUBLIC["bfgs_fd_work_len_f32"]
lbfgs = _PUBLIC["lbfgs"]
lbfgs_f32 = _PUBLIC["lbfgs_f32"]
lbfgs_work_len = _PUBLIC["lbfgs_work_len"]
lbfgs_work_len_f32 = _PUBLIC["lbfgs_work_len_f32"]
nelder_mead_bounded = _PUBLIC["nelder_mead_bounded"]
nelder_mead_bounded_f32 = _PUBLIC["nelder_mead_bounded_f32"]
nelder_mead_f32 = _PUBLIC["nelder_mead_f32"]
nelder_mead_work_len = _PUBLIC["nelder_mead_work_len"]
nelder_mead_work_len_f32 = _PUBLIC["nelder_mead_work_len_f32"]
options_default = _PUBLIC["options_default"]
options_default_f32 = _PUBLIC["options_default_f32"]
powell = _PUBLIC["powell"]
powell_bounded = _PUBLIC["powell_bounded"]
powell_bounded_f32 = _PUBLIC["powell_bounded_f32"]
powell_f32 = _PUBLIC["powell_f32"]
powell_work_len = _PUBLIC["powell_work_len"]
powell_work_len_f32 = _PUBLIC["powell_work_len_f32"]
standard_errors = _PUBLIC["standard_errors"]
standard_errors_f32 = _PUBLIC["standard_errors_f32"]

__version__ = (LIB.rm_optimsmall_version() or b"").decode()
__all__ = [
    "Bracket",
    "Curve",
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
    "bfgs",
    "bfgs_f32",
    "bfgs_fd",
    "bfgs_fd_f32",
    "bfgs_fd_work_len",
    "bfgs_fd_work_len_f32",
    "bfgs_work_len",
    "bfgs_work_len_f32",
    "bounded_least_squares",
    "bounded_least_squares_f32",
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
    "correlation",
    "correlation_f32",
    "covariance",
    "covariance_f32",
    "covariance_unscaled",
    "covariance_unscaled_f32",
    "curve_covariance",
    "curve_fit",
    "curve_gradient",
    "curve_half_response",
    "curve_half_response_u",
    "curve_inverse",
    "curve_inverse_batch",
    "curve_inverse_u",
    "curve_start",
    "curve_value",
    "curve_value_batch",
    "curve_value_u",
    "curve_work_len",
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
    "lbfgs",
    "lbfgs_f32",
    "lbfgs_work_len",
    "lbfgs_work_len_f32",
    "levenberg_marquardt",
    "levenberg_marquardt_f32",
    "levenberg_marquardt_fd",
    "levenberg_marquardt_fd_f32",
    "levenberg_marquardt_robust",
    "levenberg_marquardt_robust_f32",
    "levenberg_marquardt_weighted",
    "levenberg_marquardt_weighted_f32",
    "lm_robust_work_len",
    "lm_robust_work_len_f32",
    "lm_work_len",
    "lm_work_len_f32",
    "nelder_mead",
    "nelder_mead_bounded",
    "nelder_mead_bounded_f32",
    "nelder_mead_f32",
    "nelder_mead_work_len",
    "nelder_mead_work_len_f32",
    "nnls",
    "nnls_covariance",
    "nnls_covariance_f32",
    "nnls_f32",
    "nnls_weighted",
    "nnls_weighted_f32",
    "nnls_with_sum_constraint",
    "nnls_with_sum_constraint_f32",
    "nnls_work_len",
    "odr_fit",
    "odr_fit_cov",
    "odr_fit_cov_f32",
    "odr_fit_f32",
    "odr_fit_fd",
    "odr_fit_fd_f32",
    "odr_fit_implicit",
    "odr_fit_implicit_f32",
    "odr_fixed",
    "odr_fixed_f32",
    "odr_work_len",
    "options_default",
    "options_default_f32",
    "powell",
    "powell_bounded",
    "powell_bounded_f32",
    "powell_f32",
    "powell_work_len",
    "powell_work_len_f32",
    "standard_errors",
    "standard_errors_f32",
]
