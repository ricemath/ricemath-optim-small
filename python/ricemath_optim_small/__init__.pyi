import enum
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from typing import TypeAlias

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
    "Minimum",
    "covariance",
    "covariance_f32",
    "covariance_unscaled",
    "covariance_unscaled_f32",
    "standard_errors",
    "standard_errors_f32",
    "correlation",
    "correlation_f32",
    "lm_work_len",
    "lm_work_len_f32",
    "levenberg_marquardt",
    "levenberg_marquardt_f32",
    "levenberg_marquardt_weighted",
    "levenberg_marquardt_weighted_f32",
    "levenberg_marquardt_fd",
    "levenberg_marquardt_fd_f32",
    "lm_robust_work_len",
    "lm_robust_work_len_f32",
    "levenberg_marquardt_robust",
    "levenberg_marquardt_robust_f32",
    "nelder_mead_work_len",
    "nelder_mead_work_len_f32",
    "nelder_mead",
    "nelder_mead_f32",
    "nelder_mead_bounded",
    "nelder_mead_bounded_f32",
    "powell_work_len",
    "powell_work_len_f32",
    "powell",
    "powell_f32",
    "powell_bounded",
    "powell_bounded_f32",
]
__version__: str

class OptimSmallError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

class InvalidInputError(OptimSmallError, ValueError): ...
class NonFiniteValueError(OptimSmallError, ArithmeticError): ...
class IterationLimitError(OptimSmallError, ArithmeticError): ...
class NotPositiveDefiniteError(OptimSmallError, ArithmeticError): ...
class NullPointerError(OptimSmallError, ValueError): ...
class PanicError(OptimSmallError, RuntimeError): ...
class UnknownError(OptimSmallError, RuntimeError): ...
class LibraryNotFoundError(OSError): ...

class Stop(enum.IntEnum):
    TOLERANCE = 0
    GRADIENT = 1
    SMALL_STEP = 2
    NO_PROGRESS = 3
    UNKNOWN = 4

@dataclass(frozen=True)
class Options:
    xtol_abs: float
    xtol_rel: float
    ftol_abs: float
    ftol_rel: float
    gtol: float
    max_iter: int
    max_evals: int

@dataclass(frozen=True)
class Scalar:
    x: float
    value: float
    lo: float
    hi: float
    iterations: int
    evaluations: int
    stop: Stop

@dataclass(frozen=True)
class Bracket:
    a: float
    b: float
    c: float
    fa: float
    fb: float
    fc: float
    evaluations: int

@dataclass(frozen=True)
class Minimum:
    value: float
    iterations: int
    evaluations: int
    jacobians: int
    stop: Stop

@dataclass(frozen=True)
class Derivative:
    value: float
    evaluations: int

Fn1: TypeAlias = Callable[[float], float]
FnN: TypeAlias = Callable[[tuple[float, ...]], float]
FnVec: TypeAlias = Callable[[tuple[float, ...], list[float]], None]

def options_default() -> Options: ...
def options_default_f32() -> Options: ...
def golden(f: Fn1, a: float, b: float, options: Options | None = None) -> Scalar: ...
def golden_f32(f: Fn1, a: float, b: float, options: Options | None = None) -> Scalar: ...
def bracket_min(f: Fn1, a: float, b: float, options: Options | None = None) -> Bracket: ...
def bracket_min_f32(f: Fn1, a: float, b: float, options: Options | None = None) -> Bracket: ...
def brent_min(f: Fn1, a: float, b: float, options: Options | None = None) -> Scalar: ...
def brent_min_f32(f: Fn1, a: float, b: float, options: Options | None = None) -> Scalar: ...
def gradient_richardson(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def gradient_richardson_f32(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def derivative_richardson(f: Fn1, x: float) -> Derivative: ...
def derivative_richardson_f32(f: Fn1, x: float) -> Derivative: ...
def gradient_fd(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def gradient_fd_f32(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def jacobian_fd(
    f: FnVec, x: Sequence[float], r0: Sequence[float], jac: list[float], work: list[float]
) -> int: ...
def jacobian_fd_f32(
    f: FnVec, x: Sequence[float], r0: Sequence[float], jac: list[float], work: list[float]
) -> int: ...
def hessian_fd(f: FnN, x: Sequence[float], hess: list[float]) -> int: ...
def hessian_fd_f32(f: FnN, x: Sequence[float], hess: list[float]) -> int: ...
def cholesky_factor(a: list[float], n: int) -> None: ...
def cholesky_factor_f32(a: list[float], n: int) -> None: ...
def cholesky_solve(l: Sequence[float], n: int, b: list[float]) -> None: ...
def cholesky_solve_f32(l: Sequence[float], n: int, b: list[float]) -> None: ...
def cholesky_logdet(l: Sequence[float], n: int) -> float: ...
def cholesky_logdet_f32(l: Sequence[float], n: int) -> float: ...
def cholesky_inverse(l: Sequence[float], n: int, out: list[float]) -> None: ...
def cholesky_inverse_f32(l: Sequence[float], n: int, out: list[float]) -> None: ...
def cholesky_rank1_update(l: list[float], n: int, v: list[float]) -> None: ...
def cholesky_rank1_update_f32(l: list[float], n: int, v: list[float]) -> None: ...
def covariance(
    jac: Sequence[float], m: int, n: int, cost: float, cov: list[float], work: list[float]
) -> None: ...
def covariance_f32(
    jac: Sequence[float], m: int, n: int, cost: float, cov: list[float], work: list[float]
) -> None: ...
def covariance_unscaled(
    jac: Sequence[float], m: int, n: int, cov: list[float], work: list[float]
) -> None: ...
def covariance_unscaled_f32(
    jac: Sequence[float], m: int, n: int, cov: list[float], work: list[float]
) -> None: ...
def standard_errors(cov: Sequence[float], n: int, se: list[float]) -> None: ...
def standard_errors_f32(cov: Sequence[float], n: int, se: list[float]) -> None: ...
def correlation(cov: Sequence[float], n: int, corr: list[float]) -> None: ...
def correlation_f32(cov: Sequence[float], n: int, corr: list[float]) -> None: ...
def lm_work_len(m: int, n: int) -> int: ...
def lm_work_len_f32(m: int, n: int) -> int: ...
def lm_robust_work_len(m: int, n: int) -> int: ...
def lm_robust_work_len_f32(m: int, n: int) -> int: ...
def nelder_mead_work_len(n: int) -> int: ...
def nelder_mead_work_len_f32(n: int) -> int: ...
def powell_work_len(n: int) -> int: ...
def powell_work_len_f32(n: int) -> int: ...
def levenberg_marquardt(
    residual: FnVec,
    jacobian: FnVec,
    x: list[float],
    m: int,
    options: Options,
    work: list[float],
) -> Minimum: ...
def levenberg_marquardt_f32(
    residual: FnVec,
    jacobian: FnVec,
    x: list[float],
    m: int,
    options: Options,
    work: list[float],
) -> Minimum: ...
def levenberg_marquardt_weighted(
    residual: FnVec,
    jacobian: FnVec,
    weights: Sequence[float],
    x: list[float],
    m: int,
    options: Options,
    work: list[float],
) -> Minimum: ...
def levenberg_marquardt_weighted_f32(
    residual: FnVec,
    jacobian: FnVec,
    weights: Sequence[float],
    x: list[float],
    m: int,
    options: Options,
    work: list[float],
) -> Minimum: ...
def levenberg_marquardt_fd(
    residual: FnVec, x: list[float], m: int, options: Options, work: list[float]
) -> Minimum: ...
def levenberg_marquardt_fd_f32(
    residual: FnVec, x: list[float], m: int, options: Options, work: list[float]
) -> Minimum: ...
def levenberg_marquardt_robust(
    residual: FnVec,
    jacobian: FnVec,
    loss: int,
    f_scale: float,
    x: list[float],
    m: int,
    options: Options,
    work: list[float],
) -> Minimum: ...
def levenberg_marquardt_robust_f32(
    residual: FnVec,
    jacobian: FnVec,
    loss: int,
    f_scale: float,
    x: list[float],
    m: int,
    options: Options,
    work: list[float],
) -> Minimum: ...
def nelder_mead(
    f: FnN, x: list[float], options: Options, work: list[float]
) -> Minimum: ...
def nelder_mead_f32(
    f: FnN, x: list[float], options: Options, work: list[float]
) -> Minimum: ...
def nelder_mead_bounded(
    f: FnN,
    x: list[float],
    lower: Sequence[float],
    upper: Sequence[float],
    options: Options,
    work: list[float],
) -> Minimum: ...
def nelder_mead_bounded_f32(
    f: FnN,
    x: list[float],
    lower: Sequence[float],
    upper: Sequence[float],
    options: Options,
    work: list[float],
) -> Minimum: ...
def powell(
    f: FnN, x: list[float], options: Options, work: list[float]
) -> Minimum: ...
def powell_f32(
    f: FnN, x: list[float], options: Options, work: list[float]
) -> Minimum: ...
def powell_bounded(
    f: FnN,
    x: list[float],
    lower: Sequence[float],
    upper: Sequence[float],
    options: Options,
    work: list[float],
) -> Minimum: ...
def powell_bounded_f32(
    f: FnN,
    x: list[float],
    lower: Sequence[float],
    upper: Sequence[float],
    options: Options,
    work: list[float],
) -> Minimum: ...
