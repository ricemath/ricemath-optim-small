"""Generate supplemental independent SVERIF values; never imports the Rust crate."""

from __future__ import annotations

import argparse
import csv
import importlib
import io
import math
import re
import sys
from contextlib import nullcontext
from datetime import UTC, datetime
from pathlib import Path
from types import SimpleNamespace
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
LOSSES = ("linear", "soft_l1", "huber", "cauchy", "arctan")


def reference(fn: str, p: float, q: float, dtype: type, fo: ModuleType) -> tuple:
    """Evaluate scalar-family definitions and independent derivative/root routes."""
    mp, np = fo.mp, fo.np
    scipy = importlib.import_module("scipy")
    a, b = mp.mpf(p), mp.mpf(q)
    o, cross = a, "-"
    eps = float(np.finfo(dtype).eps)
    tol = 1e-7 if dtype is np.float64 else 1e-4
    bound = 2 * tol * (1 + p) + 8 * eps * p
    if fn in ("gradient_fd", "jacobian_fd", "gradient_richardson", "derivative_richardson"):
        o = mp.diff(lambda z: z * z, a)
        bound = 16 * (eps ** (2 / 3) if fn == "gradient_fd" else eps**0.5) * max(1, p)
        assert abs(o - 2 * a) < mp.mpf("1e-60")
        cross = str(float(np.polynomial.Polynomial([0, 0, 1]).deriv()(p)))
    elif fn == "hessian_fd":
        o, bound, cross = mp.diff(lambda z: z * z, a, 2), 16 * eps**0.5, "2"
    elif fn.startswith("cholesky_") or fn in (
        "covariance",
        "covariance_unscaled",
        "standard_errors",
        "correlation",
    ):
        o = {
            "cholesky_factor": mp.sqrt(a),
            "cholesky_solve": b / a**2,
            "cholesky_logdet": 2 * mp.log(a),
            "cholesky_inverse": a**-2,
            "cholesky_rank1_update": mp.sqrt(a * a + b * b),
            "covariance": b / (3 * a * a),
            "covariance_unscaled": 1 / (3 * a * a),
            "standard_errors": mp.sqrt(a),
            "correlation": mp.mpf(1),
        }[fn]
        k = 4 if fn == "standard_errors" else 8 if fn == "correlation" else 16
        bound = k * eps * max(1, abs(float(o)))
        second, x = matrix_crosscheck(fn, p, q, fo)
        assert abs(o - second) <= mp.mpf("1e-60") * max(1, abs(o))
        assert abs(float(o) - x) <= 64 * eps * abs(float(o))
        cross = format(x, ".17g")
    elif fn == "bracket_min":
        o, bound = mp.mpf(0), 0.0
    elif fn.endswith("work_len"):
        n = int(p * 4) + 1
        o = {
            "nelder_mead_work_len": (n + 1) * n + n + 1 + 3 * n,
            "powell_work_len": n * n + 3 * n,
            "lm_work_len": 3 * n + 6 + 2 * n * n + 3 * n,
            "lm_robust_work_len": 3 * n + 6 + 2 * n * n + 3 * n + 6 + n,
        }[fn]
        bound = 0.0
    else:
        fit = scipy.optimize.minimize_scalar(
            lambda z: (z - p) ** 2, bounds=(p - 2, p + 2), method="bounded"
        )
        cross = format(float(fit.x), ".17g")
    return float(o), cross, bound


def matrix_crosscheck(fn: str, p: float, q: float, fo: ModuleType) -> tuple:
    """Solve scalar matrix definitions through independent matrix library operations."""
    mp, np = fo.mp, fo.np
    a, b = mp.mpf(p), mp.mpf(q)
    matrix = mp.matrix([[a * a]])
    _, triangular = mp.qr(mp.matrix([a, a, a]))
    variance = 1 / triangular[0, 0] ** 2
    second = {
        "cholesky_factor": lambda: mp.cholesky(mp.matrix([[a]]))[0],
        "cholesky_solve": lambda: mp.lu_solve(matrix, mp.matrix([b]))[0],
        "cholesky_logdet": lambda: mp.log(mp.det(matrix)),
        "cholesky_inverse": lambda: mp.inverse(matrix)[0],
        "cholesky_rank1_update": lambda: mp.cholesky(matrix + mp.matrix([[b * b]]))[0],
        "covariance": lambda: b * variance,
        "covariance_unscaled": lambda: variance,
        "standard_errors": lambda: mp.findroot(lambda z: z * z - a, (a, 1)),
        "correlation": lambda: mp.mpf(1),
    }[fn]()
    nj = np.array([[p], [p], [p]])
    cross = {
        "cholesky_factor": lambda: np.linalg.cholesky([[p]])[0, 0],
        "cholesky_solve": lambda: np.linalg.solve([[p * p]], [q])[0],
        "cholesky_logdet": lambda: np.linalg.slogdet([[p * p]])[1],
        "cholesky_inverse": lambda: np.linalg.inv([[p * p]])[0, 0],
        "cholesky_rank1_update": lambda: np.linalg.cholesky([[p * p + q * q]])[0, 0],
        "covariance": lambda: q * np.linalg.inv(nj.T @ nj)[0, 0],
        "covariance_unscaled": lambda: np.linalg.inv(nj.T @ nj)[0, 0],
        "standard_errors": lambda: np.sqrt(p),
        "correlation": lambda: np.corrcoef([[p, q], [p, q]])[0, 0],
    }[fn]()
    return second, float(cross)


def coupled_objective(x: float, y: float) -> float:
    """Define the coupled polynomial independently of derivative formulas."""
    return 2 * x * x + x * y + 3 * y * y


def sweep(dtype: type, fo: ModuleType) -> list:
    """Bounded floating-position sweep: both signs, every fourth binade, two mantissas."""
    mp, np = fo.mp, fo.np
    precision = "f64" if dtype is np.float64 else "f32"
    eps = float(np.finfo(dtype).eps)
    slope = -1.28125
    rows = []
    for e in range(-10, 11, 4):
        for m in (1.0, 1.390625):
            for sign in (1.0, -1.0):
                point = sign * float(dtype(m * 2.0**e))
                for fn in (
                    "gradient_fd",
                    "gradient_richardson",
                    "derivative_richardson",
                    "jacobian_fd",
                    "hessian_fd",
                ):
                    order = 2 if fn == "hessian_fd" else 1
                    oracle = mp.mpf(0) if order == 2 else mp.mpf(slope)
                    second = mp.diff(lambda z: slope * z, mp.mpf(point), order, addprec=4096)
                    cross = np.polynomial.Polynomial([0, slope]).deriv(order)(point)
                    assert abs(oracle - second) <= mp.mpf("1e-60")
                    assert abs(float(oracle) - float(cross)) <= 64 * eps
                    bound = 32 * eps ** (2 / 3 if fn == "gradient_fd" else 0.5) * abs(slope)
                    values = (point, slope, oracle, cross, bound)
                    numbers = [format(float(v), ".17g") for v in values]
                    rows.append(["sweep_" + fn, precision, *numbers])
    return rows


def supplemental(dtype: type, fo: ModuleType) -> list:
    """Use symbolic O, differentiation/linear solves S, and numpy/scipy X."""
    mp, np = fo.mp, fo.np
    precision = "f64" if dtype is np.float64 else "f32"
    eps = float(np.finfo(dtype).eps)
    rows = []

    def emit(name: str, p: float, q: float, values: tuple, bound: float) -> None:
        oracle, second, cross = values
        assert abs(oracle - second) <= mp.mpf("1e-60") * abs(oracle)
        assert abs(float(oracle) - float(cross)) <= 64 * eps * abs(float(oracle))
        numbers = [format(float(v), ".17g") for v in (p, q, oracle, cross, bound)]
        rows.append([name, precision, *numbers])

    tiny = float(np.nextafter(dtype(0), dtype(1)))
    large = 2.0 ** (500 if dtype is np.float64 else 100)
    for point in (0.0, -0.0, tiny, large):
        for slope in (0.0, -1.28125):
            a, b = mp.mpf(point), mp.mpf(slope)
            for fn in (
                "gradient_fd",
                "gradient_richardson",
                "derivative_richardson",
                "jacobian_fd",
                "hessian_fd",
            ):
                order = 2 if fn == "hessian_fd" else 1
                oracle = mp.mpf(0) if order == 2 else b
                second = mp.diff(lambda z, b=b: b * z, a, order, addprec=4096)
                # Polynomial coefficients provide X without a numerically unresolvable step.
                cross = np.polynomial.Polynomial([0, slope]).deriv(order)(point)
                power = 2 / 3 if fn == "gradient_fd" else 0.5
                bound = 32 * eps**power * max(1, abs(slope))
                emit("boundary_" + fn, point, slope, (oracle, second, cross), bound)

    for scale in (2.0**-40, 2.0**40):
        a = mp.matrix([[4, 1], [1, 3]]) * scale
        j = mp.matrix([[1, 2], [2, -1], [1, 1]]) * scale
        inv = mp.matrix([[3, -1], [-1, 4]]) / (11 * mp.mpf(scale))
        factor = mp.matrix([[2, 0], [mp.mpf("0.5"), mp.sqrt(11) / 2]]) * mp.sqrt(scale)
        v = mp.matrix([mp.sqrt(scale) / 2, -mp.sqrt(scale) / 4])
        updated = a + v * v.T
        root = mp.sqrt(updated[0, 0])
        update_factor = mp.matrix(
            [[root, 0], [updated[1, 0] / root, mp.sqrt(mp.det(updated)) / root]]
        )
        norm = mp.diag([1 / mp.sqrt(a[i, i]) for i in range(2)])
        na, nj = np.array(a.tolist(), dtype=float), np.array(j.tolist(), dtype=float)
        nv = np.array(list(v), dtype=float)
        nupdated = na + np.outer(nv, nv)
        _, ri = mp.qr(j)
        ri = ri[:2, :2]
        qr_inverse = ri**-1 * (ri.T) ** -1
        normal = j.T * j
        det = normal[0, 0] * normal[1, 1] - normal[0, 1] ** 2
        cov = mp.matrix([[normal[1, 1], -normal[0, 1]], [-normal[0, 1], normal[0, 0]]]) / det
        families = {
            "factor": (factor, mp.cholesky(a), np.linalg.cholesky(na)),
            "solve": (
                inv * mp.matrix([1, -2]),
                mp.lu_solve(a, mp.matrix([1, -2])),
                np.linalg.solve(na, [1, -2]),
            ),
            "inverse": (inv, mp.inverse(a), np.linalg.inv(na)),
            "update": (update_factor, mp.cholesky(updated), np.linalg.cholesky(nupdated)),
            "logdet": (
                [mp.log(11 * mp.mpf(scale) ** 2)],
                [mp.log(mp.det(a))],
                [np.linalg.slogdet(na)[1]],
            ),
            "covariance": tuple(v * 1.5 for v in (cov, qr_inverse, np.linalg.inv(nj.T @ nj))),
            "unscaled": (cov, qr_inverse, np.linalg.inv(nj.T @ nj)),
            "errors": (
                [mp.sqrt(4 * mp.mpf(scale)), mp.sqrt(3 * mp.mpf(scale))],
                [mp.sqrt(a[i, i]) for i in range(2)],
                np.sqrt(np.diag(na)),
            ),
            "correlation": (
                mp.matrix([[1, 1 / mp.sqrt(12)], [1 / mp.sqrt(12), 1]]),
                norm * a * norm,
                na / np.outer(np.sqrt(np.diag(na)), np.sqrt(np.diag(na))),
            ),
        }
        for name, (oracle, second, cross) in families.items():
            for index, values in enumerate(zip(oracle, second, np.array(cross).flat, strict=True)):
                emit("coupled_" + name, scale, index, values, 128 * eps * abs(float(values[0])))

    point = 0.81640625
    a, b = mp.mpf(point), mp.mpf("-0.421875")
    gradient = [4 * a + b, a + 6 * b]
    second_gradient = [
        mp.diff(lambda z, b=b: coupled_objective(z, b), a),
        mp.diff(lambda z, a=a: coupled_objective(a, z), b),
    ]
    gx = np.array([[4, 1], [1, 6]]) @ [point, float(b)]
    families = {
        "gradient_fd": (gradient, second_gradient, gx),
        "gradient_richardson": (gradient, second_gradient, gx),
        "jacobian_fd": (
            [2, 1, 1, -3],
            [
                mp.diff(f, (a, b), order)
                for f in (lambda x, y: 2 * x + y, lambda x, y: x - 3 * y)
                for order in ((1, 0), (0, 1))
            ],
            [2, 1, 1, -3],
        ),
        "hessian_fd": (
            [4, 1, 1, 6],
            [
                mp.diff(coupled_objective, (a, b), order)
                for order in ((2, 0), (1, 1), (1, 1), (0, 2))
            ],
            [4, 1, 1, 6],
        ),
    }
    for name, (oracle, second, cross) in families.items():
        power = {"gradient_fd": 2 / 3}.get(name, 0.5)
        for index, (o, check, x) in enumerate(zip(oracle, second, cross, strict=True)):
            bound = 64 * eps**power * max(1, abs(float(o)))
            emit("coupled_" + name, point, index, (o, check, x), bound)
    return rows + sweep(dtype, fo)


def optimizer_irls(problem: SimpleNamespace, rho: Callable, scale: float) -> list:
    """Independently solve robust normal equations by reweighting."""
    mp, matrix, target = problem.mp, problem.matrix, problem.target
    irls = mp.lu_solve(matrix.T * matrix, matrix.T * target)
    for _ in range(2000):
        diagonal = mp.diag([mp.diff(rho, (v / scale) ** 2) for v in matrix * irls - target])
        normal = matrix.T * diagonal * matrix
        previous, irls = irls, mp.lu_solve(normal, matrix.T * diagonal * target)
        if max(abs(v - w) for v, w in zip(irls, previous, strict=True)) < mp.mpf("1e-65"):
            break
    return list(irls)


def optimizer_reference(name: str, regime: int, problem: SimpleNamespace) -> list:
    """Compare normal-equation formulas and differentiated stationary roots."""
    mp, matrix, target = problem.mp, problem.matrix, problem.target
    unit = mp.mpf(2) ** (regime * 4 - 4)
    weights = mp.diag([unit, 2 * unit, unit / 2, unit]) if name == "lm_weighted" else mp.eye(4)
    scale = mp.mpf("0.5") + regime * mp.mpf("0.75")
    loss = name.removeprefix("lm_")
    rho = {
        "soft_l1": lambda z: 2 * (mp.sqrt(1 + z) - 1),
        "huber": lambda z: z if z <= 1 else 2 * mp.sqrt(z) - 1,
        "cauchy": lambda z: mp.log(1 + z),
        "arctan": mp.atan,
    }.get(loss, lambda z: z)

    def cost(x: float, y: float) -> float:
        r = matrix * mp.matrix([x, y]) - target
        return sum(weights[i, i] * scale**2 * rho((v / scale) ** 2) for i, v in enumerate(r)) / 2

    normal = matrix.T * weights * matrix
    direct = mp.lu_solve(normal, matrix.T * weights * target)
    if name.endswith("bounded"):
        direct[0] = problem.center + (mp.mpf("0.5") if regime == 1 else -mp.mpf("0.5"))
        direct[1] = (matrix.T * target)[1] / normal[1, 1] - normal[1, 0] * direct[0] / normal[1, 1]
        free = mp.findroot(lambda y: mp.diff(lambda y: cost(direct[0], y), y), direct[1])
        assert abs(free - direct[1]) < mp.mpf("1e-60")
        slope = mp.diff(lambda x: cost(x, direct[1]), direct[0])
        assert slope > 0 if regime == 1 else slope < 0
    else:
        robust = loss in LOSSES[1:]
        seed = optimizer_irls(problem, rho, scale) if robust else direct
        direct = mp.findroot(
            lambda x, y: (mp.diff(lambda z: cost(z, y), x), mp.diff(lambda z: cost(x, z), y)),
            list(seed),
        )
        assert max(abs(v - w) for v, w in zip(seed, direct, strict=True)) < mp.mpf("1e-60")
    return [*direct, cost(*direct)]


def optimizer_cross(name: str, regime: int, problem: SimpleNamespace) -> list:
    """Call SciPy for optimizer-family cross checks, without reading its code."""
    opt = importlib.import_module("scipy.optimize")
    np, na, ny, center = problem.np, problem.na, problem.ny, float(problem.center)
    sign = 1 if regime == 1 else -1
    start = [center + sign * 1.25, 0.75]
    if name.startswith(("nelder_mead", "powell")):
        simplex = name.startswith("nelder")
        face = sorted((center + sign * 0.5, center + sign * 2))
        keys = ("xatol", "fatol") if simplex else ("xtol", "ftol")
        fit = opt.minimize(
            lambda x: float(np.sum((na @ x - ny) ** 2) / 2),
            start,
            method="Nelder-Mead" if simplex else "Powell",
            bounds=[face, (-3, 3)] if name.endswith("bounded") else None,
            options=dict(zip(keys, (1e-11, 1e-13), strict=True)),
        )
        return [*fit.x, fit.fun]
    weights = np.array([1, 2, 0.5, 1]) * 2.0 ** (regime * 4 - 4)
    nw = np.sqrt(weights) if name == "lm_weighted" else np.ones(4)
    loss = name.removeprefix("lm_")
    fit = opt.least_squares(
        lambda x: nw * (na @ x - ny),
        start,
        jac=lambda _: nw[:, None] * na,
        loss=loss if loss in LOSSES else "linear",
        f_scale=0.5 + regime * 0.75,
        xtol=1e-13,
        ftol=1e-13,
        gtol=1e-13,
    )
    return [*fit.x, fit.cost]


def optimizer_scalar(name: str, regime: int, center: float, mp: ModuleType) -> tuple:
    """Check one scalar objective by derivative and SciPy; return O, X and optimum cost."""
    endpoint = regime == 2 and name != "bracket_min"

    def scalar(z: float) -> float:
        d = z - center
        if endpoint:
            return 16 + d
        return 3 + d * d + d**4 / 8 if regime == 1 else d * d + regime * 8

    optimum = center - 2 if endpoint else center
    if endpoint:
        assert mp.diff(scalar, optimum) > 0
    else:
        assert abs(mp.findroot(lambda z: mp.diff(scalar, z), center) - center) < mp.mpf("1e-60")
    if name == "bracket_min":
        return [0], [0], 0
    cross = importlib.import_module("scipy.optimize").minimize_scalar(
        scalar, bounds=(center - 2, center + 2), method="bounded", options={"xatol": 1e-12}
    )
    return [optimum, scalar(optimum)], [cross.x, cross.fun], scalar(optimum)


def mirror_scalar(name: str, regime: int, center: float, dtype: type, fo: ModuleType) -> list:
    """Run the float mirror of golden or brent_min in the type; return x and value."""
    if name not in ("golden", "brent_min"):
        return []
    mirror = importlib.import_module("mirror")
    m, c = fo.Num(None, dtype), dtype(center)
    tol = 1e-7 if dtype is fo.np.float64 else 1e-4
    two = dtype(2.0)

    def scalar(z: object) -> object:
        d = z - c
        if regime == 2:
            return dtype(16.0) + d
        if regime == 1:
            return dtype(3.0) + d * d + d * d * d * d / dtype(8.0)
        return d * d + dtype(regime * 8.0)

    lo, hi = (c + two, c - two) if regime == 1 else (c - two, c + two)
    opts = mirror.Opts(tol, tol, 0.0, 0.0)
    run = mirror.golden if name == "golden" else mirror.brent_min
    r = run(scalar, lo, hi, opts, m)
    return [r.x, r.value]


def optimizer_sweeps(dtype: type, fo: ModuleType) -> list:
    """Generate exploratory optimizer bounds from O/S stationary points and SciPy X."""
    mp, np = fo.mp, fo.np
    precision = "f64" if dtype is np.float64 else "f32"
    eps = float(np.finfo(dtype).eps)
    tol = 1e-7 if dtype is np.float64 else 1e-4
    rows = []

    mirrors: dict = {}

    def emit(name: str, regime: int, oracle: list, cross: list, cost: float) -> None:
        mirrored = mirrors.get((name, regime))
        for index, (value, x) in enumerate(zip(oracle, cross, strict=True)):
            # Unit scale: spec formula at k=1 (xtol (1 + |o|) + sqrt(8 eps F)); k from the mirror.
            unit = tol * (1 + abs(float(value))) + (8 * eps * cost) ** 0.5
            k = 16.0
            if mirrored:
                ratio = abs(float(mirrored[index]) - float(value)) / unit
                k = 2.0 ** math.ceil(math.log2(max(16.0, 4.0 * ratio)))
            bound = k * unit
            assert abs(float(value) - float(x)) <= bound, (name, regime, value, x)
            numbers = [format(float(v), ".17g") for v in (regime, index, value, x, bound)]
            rows.append(["opt_" + name, precision, *numbers])

    matrix = mp.matrix([[1, 2], [2, -1], [1, -1], [1, 1]])
    noise = mp.matrix([mp.mpf(1) / 8, -mp.mpf(3) / 16, mp.mpf(1) / 4, mp.mpf(3) / 2])
    na = np.array(matrix.tolist(), dtype=float)
    fits = ("nelder_mead", "powell", "nelder_mead_bounded", "powell_bounded", "lm", "lm_fd")
    for regime in range(3):
        center = mp.mpf("0.37109375") + regime * mp.mpf("0.21875")
        for name in ("golden", "brent_min", "bracket_min"):
            scalar_out = optimizer_scalar(name, regime, float(center), mp)
            mirrors[name, regime] = mirror_scalar(name, regime, float(center), dtype, fo)
            emit(name, regime, *scalar_out)
        target = matrix * mp.matrix([center, -mp.mpf("0.421875")]) + noise
        ny = np.array(list(target), dtype=float)
        problem = SimpleNamespace(
            mp=mp, np=np, matrix=matrix, target=target, na=na, ny=ny, center=center
        )
        for name in (*fits, "lm_weighted", *("lm_" + loss for loss in LOSSES)):
            values = optimizer_reference(name, regime, problem)
            cross = optimizer_cross(name, regime, problem)
            emit(name, regime, values, cross, float(values[-1]))
    return rows


TRACE_LIMIT = 48


def trace_scalar_f(regime: int, m: object) -> Callable:
    """Return the 1-D trace objective of a regime in the number type m."""
    c = m.c
    center = c(0.37109375) + c(regime) * c(0.21875)

    def scalar(z: object) -> object:
        d = z - center
        if regime == 1:
            return c(3.0) + d * d + d * d * d * d / c(8.0)
        return d * d + c(regime * 8.0)

    return scalar


TRACE_TOL = {"f64": 1e-7, "f32": 1e-4}


def trace_scalar_run(mirror: ModuleType, method: str, regime: int) -> Callable:
    """Return a runner of golden or brent_min on the trace objective of a regime."""

    def run(m: object, precision: str, record: Callable) -> None:
        f = trace_scalar_f(regime, m)
        center = m.c(0.37109375) + m.c(regime) * m.c(0.21875)
        lo, hi = center - m.c(2.0), center + m.c(2.0)
        if regime == 1:
            lo, hi = hi, lo
        o = mirror.Opts(TRACE_TOL[precision], TRACE_TOL[precision], 0.0, 0.0)
        getattr(mirror, method)(lambda z: f(record([z])[0]), lo, hi, o, m)

    return run


def trace_bracket_run(mirror: ModuleType, regime: int) -> Callable:
    """Return a runner of bracket_min on a far parabola from two start orders."""

    def run(m: object, precision: str, record: Callable) -> None:
        c = m.c
        top = c(0.37109375) + c(9.0)

        def f(z: object) -> object:
            d = z - top
            return d * d + c(8.0)

        a, b = c(0.37109375), c(0.87109375)
        if regime == 1:
            a, b = b, a
        o = mirror.Opts(TRACE_TOL[precision], TRACE_TOL[precision], 0.0, 0.0)
        mirror.bracket_min(lambda z: f(record([z])[0]), a, b, o, m)

    return run


def trace_simplex_run(mirror: ModuleType) -> Callable:
    """Return a runner of nelder_mead on the Rosenbrock function."""

    def run(m: object, precision: str, record: Callable) -> None:
        c = m.c

        def f(v: list) -> object:
            x, y = record(v)
            a, b = c(1.0) - x, y - x * x
            return a * a + c(100.0) * (b * b)

        t = TRACE_TOL[precision]
        mirror.nelder_mead(f, [c(-1.2), c(1.0)], mirror.Opts(t, t, t, t), m)

    return run


def trace_lm_run(mirror: ModuleType) -> Callable:
    """Return a runner of levenberg_marquardt on the Rosenbrock residuals."""

    def run(m: object, precision: str, record: Callable) -> None:
        c = m.c

        def res(v: list) -> list:
            x, y = record(v)
            return [c(10.0) * (y - x * x), c(1.0) - x]

        def jac(v: list) -> list:
            return [c(-20.0) * v[0], c(10.0), c(-1.0), c(0.0)]

        o = mirror.Opts(TRACE_TOL[precision], TRACE_TOL[precision], 0.0, 0.0)
        mirror.levenberg_marquardt(res, jac, [c(-1.2), c(1.0)], o, m)

    return run


def trace_problems(mirror: ModuleType) -> list:
    """Return (name, runner) pairs; runner(m, precision, record) runs one mirror method."""
    return [
        *((f"golden_{r}", trace_scalar_run(mirror, "golden", r)) for r in (0, 1)),
        *((f"brent_min_{r}", trace_scalar_run(mirror, "brent_min", r)) for r in (0, 1)),
        *((f"bracket_min_{r}", trace_bracket_run(mirror, r)) for r in (0, 1)),
        ("nelder_mead_0", trace_simplex_run(mirror)),
        ("levenberg_marquardt_0", trace_lm_run(mirror)),
    ]


def trace_rows(dtype: type, fo: ModuleType) -> list:
    """Trace every callback point of the mirror in exact arithmetic (70 digits) and in the type.

    The row is trace_<method>_<problem>, precision, call index, coordinate, exact point, "-",
    bound. The bound is from the spacing of the type and the drift of the mirror in the type.
    """
    mp, np = fo.mp, fo.np
    mirror = importlib.import_module("mirror")
    precision = "f64" if dtype is np.float64 else "f32"
    eps = float(np.finfo(dtype).eps)
    rows = []
    for name, runner in trace_problems(mirror):
        traces = []
        for m in (fo.Num(None, dtype), fo.Num(dtype)):
            points: list = []

            def record(v: list, points: list = points) -> list:
                points.append(list(v))
                return list(v)

            with mp.workdps(70) if m.mp else nullcontext():
                runner(m, precision, record)
            traces.append(points[:TRACE_LIMIT])
        exact, drift = traces
        if name.startswith("brent_min"):
            # A parabolic step divides by differences of rounded values, so the type may leave
            # the exact path; keep the points where it is within half a step tolerance.
            tol = 1e-7 if dtype is np.float64 else 1e-4
            keep = 0
            for point, other in zip(exact, drift, strict=False):
                if any(abs(float(v) - float(w)) > 0.5 * tol * (1 + abs(float(v)))
                       for v, w in zip(point, other, strict=True)):
                    break
                keep += 1
            exact, drift = exact[:keep], drift[:keep]
            assert keep > 1, (name, keep)
        assert len(exact) == len(drift) > 1, (name, len(exact), len(drift))
        for index, (point, other) in enumerate(zip(exact, drift, strict=True)):
            for coord, (v, w) in enumerate(zip(point, other, strict=True)):
                scale = max(1.0, abs(float(v)))
                unit = 16 * eps * scale * (index + 2)
                ratio = abs(float(w) - float(v)) / unit
                bound = unit * 2.0 ** math.ceil(math.log2(max(1.0, 4.0 * ratio)))
                numbers = [format(float(v), ".17g"), "-", format(bound, ".17g")]
                rows.append([f"trace_{name}", precision, str(index), str(coord), *numbers])
    return rows


def fixture_inputs(dtype: type) -> set:
    """Collect rounded scalar and coordinate inputs from both protected fixtures."""
    used = set()
    for fixture in (ROOT / "tests/fixtures").glob("cases*.tsv"):
        lines = (s for s in fixture.read_text().splitlines() if not s.startswith("#"))
        for row in csv.DictReader(lines, delimiter="\t"):
            for key in ("a", "b", "x0"):
                used.update(float(dtype(float(v))) for v in row[key].split(",") if v != "-")
    return used


def main() -> None:
    """Round inputs before high precision O/S evaluation and check fixture exclusion."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        sys.path.insert(0, str(args.upstream_src))
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    modules = [
        importlib.import_module(p.stem) for p in sorted((ROOT / "tools/oracle").glob("*.py"))
    ]
    fo = next(m for m in modules if m.__name__ == "formulas")
    mp, np = fo.mp, fo.np
    scipy = importlib.import_module("scipy")
    assert (mp.__version__, np.__version__, scipy.__version__) == ("1.4.1", "2.5.5", "1.18.1"), (
        "pinned oracle package versions required"
    )
    functions = re.findall(
        r"^pub (?:const )?fn (\w+)",
        "\n".join(p.read_text() for p in (ROOT / "src").glob("*.rs")),
        re.MULTILINE,
    )
    rows = []
    for dtype in (np.float64, np.float32):
        used = fixture_inputs(dtype)
        for raw in (0.37109375, 0.81640625, 1.12890625):
            p, q = float(dtype(raw)), float(dtype(raw + 0.21875))
            assert p not in used, "input collides after rounding"
            assert q not in used, "input collides after rounding"
            with mp.workdps(70):
                a = mp.mpf(p)
                stationary = mp.findroot(lambda z, a=a: 2 * (z - a), (a - 1, a + 1))
                assert abs(stationary - a) < mp.mpf("1e-60")
                for fn in functions:
                    o, cross, bound = reference(fn, p, q, dtype, fo)
                    numbers = [format(v, ".17g") for v in (p, q, o)]
                    precision = "f64" if dtype is np.float64 else "f32"
                    rows.append([fn, precision, *numbers, cross, format(bound, ".17g")])
        with mp.workdps(100):
            rows.extend(supplemental(dtype, fo))
            rows.extend(optimizer_sweeps(dtype, fo))
            rows.extend(trace_rows(dtype, fo))
        for raw in (1e-30, 1e30) if dtype is np.float32 else (1e-200, 1e200):
            p, q = float(dtype(raw)), float(dtype(raw / 2))
            with mp.workdps(70):
                o = mp.mpf(q) / mp.sqrt(mp.mpf(p) ** 2)
            numbers = [format(v, ".17g") for v in (p, q, float(o))]
            precision = "f64" if dtype is np.float64 else "f32"
            bound = format(8 * float(np.finfo(dtype).eps), ".17g")
            rows.append(["correlation_extreme", precision, *numbers, "-", bound])
    dest = ROOT / "tests/sverif/generated/fresh_points.tsv"
    body = io.StringIO()
    writer = csv.writer(body, delimiter="\t", lineterminator="\n")
    writer.writerow(["function", "precision", "p", "q", "oracle", "upstream", "bound"])
    writer.writerows(rows)
    payload = body.getvalue()
    checksum = 14695981039346656037
    for byte in payload.encode():
        checksum = ((checksum ^ byte) * 1099511628211) % (1 << 64)
    dest.write_text(
        f"# generator: tools/sverif/fresh_points.py {datetime.now(UTC).date()} "
        f"mpmath {mp.__version__} upstream scipy {scipy.__version__} numpy {np.__version__}\n"
        "# O/S agreement: scalar closed forms/differentiation, matrix formulas/LU/QR, "
        "optimizer roots/IRLS/active-face derivatives; "
        "X: numpy polynomial/linalg and scipy scalar/ND/least-squares optimizers.\n"
        "# Supplemental bounds are exploratory; spec bounds unchanged.\n"
        f"# payload-fnv1a64: {checksum:016x}\n" + payload,
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
