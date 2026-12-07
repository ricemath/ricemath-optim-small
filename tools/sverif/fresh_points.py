"""Generate supplemental independent SVERIF values; never imports the Rust crate."""

from __future__ import annotations

import argparse
import csv
import importlib
import io
import re
import sys
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]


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


def optimizer_irls(
    problem: tuple, rho: object, scale: float, direct: object, mp: ModuleType
) -> object:
    """Independently solve robust normal equations by reweighting."""
    matrix, target = problem
    # Independent IRLS normal-equation iteration checks the derivative root.
    irls = direct
    for _ in range(2000):
        r = matrix * irls - target
        diagonal = mp.diag([mp.diff(rho, (v / scale) ** 2) for v in r])
        nxt = mp.lu_solve(matrix.T * diagonal * matrix, matrix.T * diagonal * target)
        if max(abs(v - w) for v, w in zip(nxt, irls, strict=True)) < mp.mpf("1e-65"):
            break
        irls = nxt
    return nxt


def optimizer_cost(
    problem: tuple, weights: object, scale: float, loss: str, mp: ModuleType
) -> tuple:
    """Bind the independent high-precision robust cost definition."""
    matrix, target = problem

    def rho(z: float, loss: str = loss) -> float:
        if loss == "soft_l1":
            return 2 * (mp.sqrt(1 + z) - 1)
        if loss == "huber":
            return z if z <= 1 else 2 * mp.sqrt(z) - 1
        if loss == "cauchy":
            return mp.log(1 + z)
        return mp.atan(z) if loss == "arctan" else z

    def cost(x: float, y: float) -> float:
        r = matrix * mp.matrix([x, y]) - target
        return sum(weights[i, i] * scale**2 * rho((v / scale) ** 2) for i, v in enumerate(r)) / 2

    return rho, cost


def optimizer_reference(
    name: str, regime: int, problem: tuple, center: float, mp: ModuleType
) -> tuple:
    """Compare normal-equation formulas and differentiated stationary roots."""
    matrix, target = problem
    weight_scale = mp.mpf(2) ** (regime * 4 - 4)
    weights = (
        mp.diag([weight_scale, 2 * weight_scale, weight_scale / 2, weight_scale])
        if name == "lm_weighted"
        else mp.eye(4)
    )
    scale = mp.mpf("0.5") + regime * mp.mpf("0.75")
    loss = name.removeprefix("lm_") if name.startswith("lm_") else "linear"
    if loss not in ("soft_l1", "huber", "cauchy", "arctan"):
        loss = "linear"

    rho, cost = optimizer_cost(problem, weights, scale, loss, mp)
    normal = matrix.T * weights * matrix
    direct = mp.lu_solve(normal, matrix.T * weights * target)
    bounded = name.endswith("bounded")
    if bounded:
        direct[0] = center + (mp.mpf("0.5") if regime == 1 else -mp.mpf("0.5"))
        direct[1] = (matrix.T * target)[1] / normal[1, 1] - normal[1, 0] * direct[0] / normal[1, 1]
        second_y = mp.findroot(lambda y: mp.diff(lambda y: cost(direct[0], y), y), direct[1])
        assert abs(second_y - direct[1]) < mp.mpf("1e-60")
        slope = mp.diff(lambda x: cost(x, direct[1]), direct[0])
        assert slope > 0 if regime == 1 else slope < 0
    else:
        seed = direct if loss == "linear" else optimizer_irls(problem, rho, scale, direct, mp)
        stationary = mp.findroot(
            lambda x, y: (mp.diff(lambda z: cost(z, y), x), mp.diff(lambda z: cost(x, z), y)),
            list(seed),
        )
        if loss == "linear":
            assert max(abs(v - w) for v, w in zip(direct, stationary, strict=True)) < mp.mpf(
                "1e-60"
            )
        else:
            assert max(abs(v - w) for v, w in zip(seed, stationary, strict=True)) < mp.mpf("1e-60")
        direct = stationary
    return direct, cost(*direct)


def optimizer_box(center: float, regime: int) -> list:
    """Use alternate lower/upper active faces in the independent SciPy check."""
    return (
        [(float(center + 0.5), float(center + 2)), (-3, 3)]
        if regime == 1
        else [(float(center - 2), float(center - 0.5)), (-3, 3)]
    )


def optimizer_cross(name: str, regime: int, problem: tuple, center: float, fo: ModuleType) -> list:
    """Call SciPy for optimizer-family cross checks, without reading its code."""
    na, ny = problem
    start = [float(center + (1.25 if regime == 1 else -1.25)), 0.75]
    np = fo.np
    opt = importlib.import_module("scipy.optimize")
    bounded = name.endswith("bounded")
    scale = 0.5 + regime * 0.75
    loss = name.removeprefix("lm_")
    if loss not in ("soft_l1", "huber", "cauchy", "arctan"):
        loss = "linear"
    nw = (
        np.sqrt(np.array([1, 2, 0.5, 1]) * 2.0 ** (regime * 4 - 4))
        if name == "lm_weighted"
        else np.ones(4)
    )
    if name.startswith(("nelder_mead", "powell")):
        method = "Nelder-Mead" if name.startswith("nelder") else "Powell"
        settings = (
            {"xatol": 1e-11, "fatol": 1e-13}
            if method == "Nelder-Mead"
            else {"xtol": 1e-11, "ftol": 1e-13}
        )
        bounds = optimizer_box(center, regime) if bounded else None
        fit = opt.minimize(
            lambda x: float(np.sum((na @ x - ny) ** 2) / 2),
            start,
            method=method,
            bounds=bounds,
            options=settings,
        )
        cross_cost = fit.fun
    else:
        fit = opt.least_squares(
            lambda x: nw * (na @ x - ny),
            start,
            jac=lambda _: nw[:, None] * na,
            loss=loss,
            f_scale=float(scale),
            xtol=1e-13,
            ftol=1e-13,
            gtol=1e-13,
        )
        cross_cost = fit.cost
    return [*fit.x, cross_cost]


def optimizer_sweeps(dtype: type, fo: ModuleType) -> list:
    """Generate exploratory optimizer bounds from O/S stationary points and SciPy X."""
    mp, np = fo.mp, fo.np
    opt = importlib.import_module("scipy.optimize")
    precision = "f64" if dtype is np.float64 else "f32"
    eps = float(np.finfo(dtype).eps)
    tol = 1e-7 if dtype is np.float64 else 1e-4
    rows = []

    def emit(name: str, regime: int, oracle: list, cross: list, cost: float) -> None:
        for index, (value, x) in enumerate(zip(oracle, cross, strict=True)):
            # Exploratory parameter scale includes nonzero-cost rounding resolution.
            bound = 16 * (tol * (1 + abs(float(value))) + (8 * eps * cost) ** 0.5)
            assert abs(float(value) - float(x)) <= bound, (name, regime, value, x)
            numbers = [format(float(v), ".17g") for v in (regime, index, value, x, bound)]
            rows.append(["sweep_" + name, precision, *numbers])

    matrix = mp.matrix([[1, 2], [2, -1], [1, -1], [1, 1]])
    noise = mp.matrix([mp.mpf(1) / 8, -mp.mpf(3) / 16, mp.mpf(1) / 4, mp.mpf(3) / 2])
    na = np.array(matrix.tolist(), dtype=float)
    for regime in range(3):
        center = mp.mpf("0.37109375") + regime * mp.mpf("0.21875")
        for name in ("golden", "brent_min", "bracket_min"):

            def scalar(
                z: float, regime: int = regime, center: float = float(center), name: str = name
            ) -> float:
                d = z - center
                if regime == 2 and name != "bracket_min":
                    return 16 + d
                return 3 + d * d + d**4 / 8 if regime == 1 else d * d + regime * 8

            optimum = center - 2 if regime == 2 and name != "bracket_min" else center
            if optimum == center:
                second = mp.findroot(lambda z: mp.diff(scalar, z), center)
                assert abs(second - center) < mp.mpf("1e-60")
            else:
                assert mp.diff(scalar, optimum) > 0
            if name == "bracket_min":
                emit(name, regime, [0], [0], 0)
            else:
                cross = opt.minimize_scalar(
                    scalar,
                    bounds=(float(center - 2), float(center + 2)),
                    method="bounded",
                    options={"xatol": 1e-12},
                )
                emit(
                    name, regime, [optimum, scalar(optimum)], [cross.x, cross.fun], scalar(optimum)
                )
        truth = mp.matrix([center, -mp.mpf("0.421875")])
        target = matrix * truth + noise
        ny = np.array(list(target), dtype=float)
        for name in (
            "nelder_mead",
            "powell",
            "nelder_mead_bounded",
            "powell_bounded",
            "lm",
            "lm_fd",
            "lm_weighted",
            "lm_linear",
            "lm_soft_l1",
            "lm_huber",
            "lm_cauchy",
            "lm_arctan",
        ):
            direct, value = optimizer_reference(name, regime, (matrix, target), center, mp)
            cross = optimizer_cross(name, regime, (na, ny), center, fo)
            emit(name, regime, [*direct, value], cross, float(value))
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
