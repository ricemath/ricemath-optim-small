import array
import enum
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from fractions import Fraction
from typing import Any, TypeAlias

__version__: str

# A float, an int or a Fraction; numpy.float32 in every real argument takes the f32 form.
Real: TypeAlias = float | int | Fraction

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
FnGrad: TypeAlias = Callable[[tuple[float, ...], list[float]], float]
FnN: TypeAlias = Callable[[tuple[float, ...]], float]
Dyn: TypeAlias = Any
FnVec: TypeAlias = Callable[[tuple[float, ...], list[float]], None]

def options_default() -> Options: ...
def options_default_f32() -> Options: ...
def golden(f: Fn1, a: Real, b: Real, options: Options | None = None) -> Scalar: ...
def golden_f32(f: Fn1, a: float, b: float, options: Options | None = None) -> Scalar: ...
def bracket_min(f: Fn1, a: Real, b: Real, options: Options | None = None) -> Bracket: ...
def bracket_min_f32(f: Fn1, a: float, b: float, options: Options | None = None) -> Bracket: ...
def brent_min(f: Fn1, a: Real, b: Real, options: Options | None = None) -> Scalar: ...
def brent_min_f32(f: Fn1, a: float, b: float, options: Options | None = None) -> Scalar: ...
def gradient_richardson(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def gradient_richardson_f32(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def derivative_richardson(f: Fn1, x: Real) -> Derivative: ...
def derivative_richardson_f32(f: Fn1, x: float) -> Derivative: ...
def gradient_fd(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def gradient_fd_f32(f: FnN, x: Sequence[float], g: list[float]) -> int: ...
def jacobian_fd(
    f: FnVec,
    x: Sequence[float],
    r0: Sequence[float],
    jac: list[float],
    work: list[float],
) -> int: ...
def jacobian_fd_f32(
    f: FnVec,
    x: Sequence[float],
    r0: Sequence[float],
    jac: list[float],
    work: list[float],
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

_B: TypeAlias = list[float]
_V: TypeAlias = Sequence[float]
_Table: TypeAlias = Sequence[float] | memoryview | bytes | array.array[float]
_TableOut: TypeAlias = list[float] | memoryview | array.array[float]

def covariance(jac: _V, m: int, n: int, cost: float, cov: _B, work: _B) -> None: ...
def covariance_f32(jac: _V, m: int, n: int, cost: float, cov: _B, work: _B) -> None: ...
def covariance_unscaled(jac: _V, m: int, n: int, cov: _B, work: _B) -> None: ...
def covariance_unscaled_f32(jac: _V, m: int, n: int, cov: _B, work: _B) -> None: ...
def standard_errors(cov: _V, n: int, se: _B) -> None: ...
def standard_errors_f32(cov: _V, n: int, se: _B) -> None: ...
def correlation(cov: _V, n: int, corr: _B) -> None: ...
def correlation_f32(cov: _V, n: int, corr: _B) -> None: ...
def lm_work_len(m: int, n: int) -> int: ...
def lm_work_len_f32(m: int, n: int) -> int: ...
def lm_robust_work_len(m: int, n: int) -> int: ...
def lm_robust_work_len_f32(m: int, n: int) -> int: ...
def nelder_mead_work_len(n: int) -> int: ...
def nelder_mead_work_len_f32(n: int) -> int: ...
def bfgs(f: FnGrad, x: _B, options: Options, work: _B) -> Minimum: ...
def bfgs_fd(f: FnN, x: _B, options: Options, work: _B) -> Minimum: ...
def lbfgs(f: FnGrad, x: _B, history: int, options: Options, work: _B) -> Minimum: ...
def bfgs_work_len(n: int) -> int: ...
def bfgs_fd_work_len(n: int) -> int: ...
def lbfgs_work_len(n: int, history: int) -> int: ...
def bfgs_f32(f: FnGrad, x: _B, options: Options, work: _B) -> Minimum: ...
def bfgs_fd_f32(f: FnN, x: _B, options: Options, work: _B) -> Minimum: ...
def lbfgs_f32(f: FnGrad, x: _B, history: int, options: Options, work: _B) -> Minimum: ...
def bfgs_work_len_f32(n: int) -> int: ...
def bfgs_fd_work_len_f32(n: int) -> int: ...
def lbfgs_work_len_f32(n: int, history: int) -> int: ...
def powell_work_len(n: int) -> int: ...
def powell_work_len_f32(n: int) -> int: ...
def levenberg_marquardt(
    residual: FnVec, jacobian: FnVec, x: _B, m: int, options: Options, work: _B
) -> Minimum: ...
def levenberg_marquardt_f32(
    residual: FnVec, jacobian: FnVec, x: _B, m: int, options: Options, work: _B
) -> Minimum: ...
def levenberg_marquardt_weighted(
    residual: FnVec,
    jacobian: FnVec,
    weights: _V,
    x: _B,
    m: int,
    options: Options,
    work: _B,
) -> Minimum: ...
def levenberg_marquardt_weighted_f32(
    residual: FnVec,
    jacobian: FnVec,
    weights: _V,
    x: _B,
    m: int,
    options: Options,
    work: _B,
) -> Minimum: ...
def levenberg_marquardt_fd(
    residual: FnVec, x: _B, m: int, options: Options, work: _B
) -> Minimum: ...
def levenberg_marquardt_fd_f32(
    residual: FnVec, x: _B, m: int, options: Options, work: _B
) -> Minimum: ...
def levenberg_marquardt_robust(
    residual: FnVec,
    jacobian: FnVec,
    loss: int,
    f_scale: float,
    x: _B,
    m: int,
    options: Options,
    work: _B,
) -> Minimum: ...
def levenberg_marquardt_robust_f32(
    residual: FnVec,
    jacobian: FnVec,
    loss: int,
    f_scale: float,
    x: _B,
    m: int,
    options: Options,
    work: _B,
) -> Minimum: ...
def nelder_mead(f: FnN, x: _B, options: Options, work: _B) -> Minimum: ...
def nelder_mead_f32(f: FnN, x: _B, options: Options, work: _B) -> Minimum: ...
def nelder_mead_bounded(
    f: FnN, x: _B, lower: _V, upper: _V, options: Options, work: _B
) -> Minimum: ...
def nelder_mead_bounded_f32(
    f: FnN, x: _B, lower: _V, upper: _V, options: Options, work: _B
) -> Minimum: ...
def powell(f: FnN, x: _B, options: Options, work: _B) -> Minimum: ...
def powell_f32(f: FnN, x: _B, options: Options, work: _B) -> Minimum: ...
def powell_bounded(f: FnN, x: _B, lower: _V, upper: _V, options: Options, work: _B) -> Minimum: ...
def powell_bounded_f32(
    f: FnN, x: _B, lower: _V, upper: _V, options: Options, work: _B
) -> Minimum: ...
def nnls(a: Dyn, b: Dyn) -> tuple[Dyn, float]: ...
def nnls_weighted(a: Dyn, b: Dyn, sigma: Dyn) -> tuple[Dyn, float]: ...
def bounded_least_squares(a: Dyn, b: Dyn, lower: Dyn, upper: Dyn) -> tuple[Dyn, float]: ...
def nnls_covariance(a: Dyn, x: Dyn, residual_norm: float) -> Dyn: ...
def nnls_with_sum_constraint(a: Dyn, b: Dyn, total: float) -> tuple[Dyn, float]: ...
def nnls_f32(a: Dyn, b: Dyn) -> tuple[Dyn, float]: ...
def nnls_weighted_f32(a: Dyn, b: Dyn, sigma: Dyn) -> tuple[Dyn, float]: ...
def bounded_least_squares_f32(a: Dyn, b: Dyn, lower: Dyn, upper: Dyn) -> tuple[Dyn, float]: ...
def nnls_covariance_f32(a: Dyn, x: Dyn, residual_norm: float) -> Dyn: ...
def nnls_with_sum_constraint_f32(a: Dyn, b: Dyn, total: float) -> tuple[Dyn, float]: ...
def nnls_work_len(m: int, n: int) -> int: ...

class Curve(enum.IntEnum):
    LOGISTIC4 = 0
    LOGISTIC5 = 1
    MICHAELIS_MENTEN = 2

def curve_work_len(curve: int, m: int) -> int: ...
def curve_value(curve: int, p: _V, x: float, *, single: bool = False) -> float: ...
def curve_value_batch(curve: int, p: _V, x: _Table, out: _TableOut | None = None) -> _TableOut: ...
def curve_inverse_batch(
    curve: int, p: _V, y: _Table, out: _TableOut | None = None
) -> _TableOut: ...
def curve_gradient(curve: int, p: _V, x: float, grad: _B, *, single: bool = False) -> float: ...
def curve_start(curve: int, x: _V, y: _V, p: _B, *, single: bool = False) -> None: ...
def curve_fit(
    curve: int,
    data: tuple[_V, _V, _V],
    p: _B,
    options: Options | None = None,
    *,
    single: bool = False,
) -> Minimum: ...
def curve_covariance(
    curve: int, data: tuple[_V, _V], p: _V, cost: float, *, single: bool = False
) -> list[float]: ...
def curve_value_u(
    curve: int, p: _V, cov: _V, x: float, *, single: bool = False
) -> tuple[float, float]: ...
def curve_inverse(curve: int, p: _V, y: float, *, single: bool = False) -> float: ...
def curve_inverse_u(
    curve: int, p: _V, cov: _V, reading: tuple[float, float], *, single: bool = False
) -> tuple[float, float]: ...
def curve_half_response(curve: int, p: _V, *, single: bool = False) -> float: ...
def curve_half_response_u(
    curve: int, p: _V, cov: _V, *, single: bool = False
) -> tuple[float, float]: ...

@dataclass(frozen=True)
class OdrResult:
    beta: list[float]
    delta: list[float]
    cov: list[float]
    s: float
    dof: int
    scale: float
    iterations: int
    evaluations: int
    stop: Stop

def odr_work_len(n: int, p: int, m: int, q: int) -> int: ...
def odr_fit(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    sigma_x: Dyn,
    sigma_y: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
def odr_fit_implicit(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    sigma_x: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 2,
) -> OdrResult: ...
def odr_fit_fd(
    model: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    sigma_x: Dyn,
    sigma_y: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
def odr_fit_cov(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    err_cov: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
def odr_fixed(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    sigma_x: Dyn,
    sigma_y: Dyn,
    beta0: Sequence[float],
    fixed_mask: Sequence[bool] = (),
    lower: Sequence[float] = (),
    upper: Sequence[float] = (),
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
def odr_fit_f32(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    sigma_x: Dyn,
    sigma_y: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
def odr_fit_implicit_f32(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    sigma_x: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 2,
) -> OdrResult: ...
def odr_fit_fd_f32(
    model: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    sigma_x: Dyn,
    sigma_y: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
def odr_fit_cov_f32(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    err_cov: Dyn,
    beta0: Sequence[float],
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
def odr_fixed_f32(
    model: Callable[..., Any],
    deriv: Callable[..., Any],
    x: Dyn,
    y: Dyn,
    sigma_x: Dyn,
    sigma_y: Dyn,
    beta0: Sequence[float],
    fixed_mask: Sequence[bool] = (),
    lower: Sequence[float] = (),
    upper: Sequence[float] = (),
    options: object = None,
    *,
    m: int = 1,
    q: int = 1,
) -> OdrResult: ...
