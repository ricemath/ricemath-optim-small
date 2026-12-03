"""The test problems and the oracle routes O and S of the fixtures (mpmath).

Each problem is written once, generic over the number type: `Num` gives the constants and the
functions (mpmath at DPS digits for the oracle, numpy float64 or float32 for the mirror). The
operation order is the order of `tests/common/problems.rs`, so the float mirror and the Rust
tests evaluate the same expressions.
"""

from __future__ import annotations

import mpmath as mp
import numpy as np

DPS = 70


class Num:
    """The number type of a run: a constant maker and the functions the problems need."""

    def __init__(self, dtype: object, round_to: object = None) -> None:
        """Use mpmath when dtype is None, else the numpy scalar type.

        With mpmath, round_to (a numpy scalar type) rounds each constant to that type first, so
        the oracle solves the problem that the float code of that type solves.
        """
        self.mp = dtype is None
        self.dtype = dtype
        self.round_to = round_to
        if self.mp:
            self.eps = mp.mpf(0)
        else:
            self.eps = dtype(np.finfo(dtype).eps)

    def c(self, v: float) -> object:
        """Return the value v (a float64 literal) in this type."""
        if self.mp:
            return mp.mpf(float(self.round_to(v))) if self.round_to else mp.mpf(v)
        return self.dtype(v)

    def exp(self, v: object) -> object:
        """Return e**v."""
        return mp.exp(v) if self.mp else np.exp(v)

    def cos(self, v: object) -> object:
        """Return the cosine."""
        return mp.cos(v) if self.mp else np.cos(v)

    def sqrt(self, v: object) -> object:
        """Return the square root."""
        return mp.sqrt(v) if self.mp else np.sqrt(v)

    def cbrt(self, v: object) -> object:
        """Return the cube root."""
        return mp.cbrt(v) if self.mp else np.cbrt(v)

    def finite(self, v: object) -> bool:
        """Return True for a finite value."""
        return bool(mp.isfinite(v)) if self.mp else bool(np.isfinite(v))

    def inf(self) -> object:
        """Return +infinity."""
        return mp.inf if self.mp else self.dtype(np.inf)


# ---------------------------------------------------------------------------------------------
# 1-D problems: name -> (f, interval [a, b], the minimizer in closed form or None, slope note)
# ---------------------------------------------------------------------------------------------


def f1(name: str, x: object, m: Num) -> object:
    """Return the 1-D problem `name` at x (the order of operations of problems.rs)."""
    c = m.c
    value = None
    if name == "parabola":
        d = x - c(2.0)
        value = d * d
    elif name == "cosine":
        value = m.cos(x)
    elif name == "exp_lin":
        value = m.exp(x) - c(2.0) * x
    elif name == "recip":
        value = x + c(1.0) / x
    elif name == "offset":
        d = x - c(0.3)
        value = c(1000.0) + d * d
    elif name == "far":
        d = x - c(1000.25)
        value = d * d
    elif name == "edge":
        value = x
    elif name == "nan_fn":
        value = mp.nan if m.mp else m.dtype(np.nan)
    else:
        raise ValueError(name)
    return value


# name -> (a, b, the closed-form minimizer of the problem with constants of the type)
P1 = {
    "parabola": (0.0, 5.0, lambda m: m.c(2.0)),
    "cosine": (2.0, 5.0, lambda _m: mp.pi),
    "exp_lin": (-1.0, 2.0, lambda m: mp.log(m.c(2.0))),
    "recip": (0.1, 10.0, lambda m: m.c(1.0)),
    "offset": (0.0, 1.0, lambda m: m.c(0.3)),
    "far": (990.0, 1010.0, lambda m: m.c(1000.25)),
    "edge": (1.0, 3.0, lambda m: m.c(1.0)),
}

# Start pairs of the bracket search: problem -> list of (a, b)
BRACKET_STARTS = {
    "parabola": [(0.0, 0.1), (5.0, 4.0)],
    "cosine": [(2.0, 2.1), (4.5, 4.4)],
    "exp_lin": [(-1.0, -0.9)],
    "recip": [(5.0, 4.5), (0.2, 0.25)],
    "far": [(990.0, 991.0)],
}


# ---------------------------------------------------------------------------------------------
# n-D problems
# ---------------------------------------------------------------------------------------------

ELL_W = (1.0, 10.0, 100.0, 1000.0)
ELL_C = (1.0, -1.0, 2.0, 0.5)


def _fn_sphere3(x: list, m: Num) -> object:
    c = m.c
    a, b, d = x[0] - c(1.0), x[1] + c(2.0), x[2] - c(0.5)
    return a * a + b * b + d * d


def _fn_rosenbrock(x: list, m: Num) -> object:
    c = m.c
    a = x[1] - x[0] * x[0]
    b = c(1.0) - x[0]
    return c(100.0) * (a * a) + b * b


def _fn_beale(x: list, m: Num) -> object:
    c = m.c
    y = x[1]
    a = c(1.5) - x[0] + x[0] * y
    b = c(2.25) - x[0] + x[0] * (y * y)
    d = c(2.625) - x[0] + x[0] * (y * y * y)
    return a * a + b * b + d * d


def _fn_booth(x: list, m: Num) -> object:
    c = m.c
    a = x[0] + c(2.0) * x[1] - c(7.0)
    b = c(2.0) * x[0] + x[1] - c(5.0)
    return a * a + b * b


def _fn_ellipse4(x: list, m: Num) -> object:
    c = m.c
    s = c(0.0)
    for xi, w, ci in zip(x, ELL_W, ELL_C, strict=True):
        d = xi - c(ci)
        s = s + c(w) * (d * d)
    return s


def _fn_far2(x: list, m: Num) -> object:
    c = m.c
    a, b = x[0] - c(100.5), x[1] + c(50.25)
    return a * a + c(2.0) * (b * b)


def _fn_offset2(x: list, m: Num) -> object:
    c = m.c
    a, b = x[0] - c(0.5), x[1] - c(0.25)
    return c(100.0) + (a * a + b * b)


def _fn_nan(_x: list, m: Num) -> object:
    return mp.nan if m.mp else m.dtype(np.nan)


FN_TABLE = {
    "sphere3": _fn_sphere3, "rosenbrock": _fn_rosenbrock, "beale": _fn_beale,
    "booth": _fn_booth, "ellipse4": _fn_ellipse4, "far2": _fn_far2,
    "offset2": _fn_offset2, "nan_fn": _fn_nan,
}


def fn(name: str, x: list, m: Num) -> object:
    """Return the n-D problem `name` at x (the order of operations of problems.rs)."""
    if name not in FN_TABLE:
        raise ValueError(name)
    return FN_TABLE[name](x, m)


# name -> (start point, closed-form minimizer: float64 literals or exact decimal texts)
PN = {
    "sphere3": ([0.0, 0.0, 0.0], [1, -2, "0.5"]),
    "rosenbrock": ([-1.2, 1.0], [1, 1]),
    "beale": ([1.0, 1.0], [3, "0.5"]),
    "booth": ([0.0, 0.0], [1, 3]),
    "ellipse4": ([0.0, 0.0, 0.0, 0.0], list(ELL_C)),
    "far2": ([100.0, -50.0], ["100.5", "-50.25"]),
    "offset2": ([1.0, 1.0], ["0.5", "0.25"]),
}


# ---------------------------------------------------------------------------------------------
# Least-squares problems: residuals r(x) (m values) and the Jacobian
# ---------------------------------------------------------------------------------------------

EXP_Y = (2.05, 1.18, 0.75, 0.43, 0.29, 0.15, 0.10, 0.06)
QUAD_Y = (1.1, 1.9, 3.2, 4.8, 7.1, 9.9)
CIRCLE = ((4.0, 2.1), (3.1, 4.2), (1.0, 5.0), (-1.9, 2.9), (-2.1, 0.8), (1.2, -1.0))

# name -> (m, start point, closed-form minimizer or None)
PLS = {
    "rosen_ls": (2, [-1.2, 1.0], [1, 1]),
    "exp_fit": (8, [1.0, -0.1], None),
    "quad_fit": (6, [0.0, 0.0, 0.0], None),
    "circle": (6, [0.0, 0.0, 1.0], None),
}


def residual(name: str, x: list, m: Num) -> list:
    """Return the residuals of the least-squares problem `name` at x."""
    c = m.c
    if name == "rosen_ls":
        return [c(10.0) * (x[1] - x[0] * x[0]), c(1.0) - x[0]]
    if name == "exp_fit":
        return [x[0] * m.exp(x[1] * c(float(k))) - c(y) for k, y in enumerate(EXP_Y)]
    if name == "quad_fit":
        out = []
        for k, y in enumerate(QUAD_Y):
            t = c(float(k))
            out.append(x[0] + t * (x[1] + t * x[2]) - c(y))
        return out
    if name == "circle":
        out = []
        for px, py in CIRCLE:
            dx, dy = c(px) - x[0], c(py) - x[1]
            out.append(m.sqrt(dx * dx + dy * dy) - x[2])
        return out
    raise ValueError(name)


def jacobian(name: str, x: list, m: Num) -> list:
    """Return the Jacobian of the residuals (row-major, m rows, n columns)."""
    c = m.c
    if name == "rosen_ls":
        return [-c(20.0) * x[0], c(10.0), -c(1.0), c(0.0)]
    if name == "exp_fit":
        out = []
        for k in range(len(EXP_Y)):
            t = c(float(k))
            e = m.exp(x[1] * t)
            out += [e, x[0] * t * e]
        return out
    if name == "quad_fit":
        out = []
        for k in range(len(QUAD_Y)):
            t = c(float(k))
            out += [c(1.0), t, t * t]
        return out
    if name == "circle":
        out = []
        for px, py in CIRCLE:
            dx, dy = c(px) - x[0], c(py) - x[1]
            d = m.sqrt(dx * dx + dy * dy)
            out += [-dx / d, -dy / d, -c(1.0)]
        return out
    raise ValueError(name)


def cost(name: str, x: list, m: Num) -> object:
    """Return half the sum of squares of the residuals (summed in order)."""
    s = m.c(0.0)
    for r in residual(name, x, m):
        s = s + r * r
    return m.c(0.5) * s


# ---------------------------------------------------------------------------------------------
# Routes O and S (m: an mpmath Num whose constants are rounded to the type of the row)
# ---------------------------------------------------------------------------------------------


def hessian(f: object, x: list) -> mp.matrix:
    """Return the Hessian of f at x (mpmath numerical differentiation)."""
    n = len(x)
    h = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            order = [0] * n
            order[i] += 1
            order[j] += 1
            h[i, j] = mp.diff(lambda *v: f(list(v)), x, tuple(order))
    return h


def eig_range(h: mp.matrix) -> tuple:
    """Return the smallest and the largest eigenvalue of a symmetric matrix."""
    ev = mp.eigsy(h, eigvals_only=True)
    vals = [ev[i] for i in range(h.rows)]
    return min(vals), max(vals)


def min1_o(name: str, m: Num) -> mp.mpf:
    """Route O of a 1-D minimizer: the closed form."""
    return P1[name][2](m)


def min1_s(name: str, m: Num) -> mp.mpf:
    """Route S of a 1-D minimizer: the root of the derivative (mpmath.findroot, bisection)."""
    if name == "edge":
        return m.c(P1[name][0])
    lo, hi = P1[name][0], P1[name][1]
    return mp.findroot(lambda v: mp.diff(lambda u: f1(name, u, m), v), (lo + 0.01, hi - 0.01),
                       solver="anderson")


def grad_mp(name: str, x: list, m: Num) -> list:
    """Return the gradient of an n-D problem at x (mpmath numerical differentiation)."""
    n = len(x)
    return [mp.diff(lambda *u: fn(name, list(u), m), list(x),
                    tuple(1 if k == i else 0 for k in range(n))) for i in range(n)]


def minn_s(name: str, start: list, m: Num) -> list:
    """Route S of an n-D minimizer: mpmath.findroot of the gradient from a start nearby."""
    return list(mp.findroot(lambda *v: grad_mp(name, list(v), m), start,
                            tol=mp.mpf(10) ** (-(DPS - 15))))


def ls_grad(name: str, x: list, m: Num) -> list:
    """Return J^T r of a least-squares problem at x (mpmath)."""
    r = residual(name, x, m)
    j = jacobian(name, x, m)
    n = len(x)
    return [mp.fsum(j[k * n + i] * r[k] for k in range(len(r))) for i in range(n)]


def ls_o(name: str, start: list, m: Num) -> list:
    """Route O of a least-squares minimizer: the root of J^T r (mpmath.findroot)."""
    return list(mp.findroot(lambda *v: ls_grad(name, list(v), m), start,
                            tol=mp.mpf(10) ** (-(DPS - 15))))


def ls_s(name: str, start: list, m: Num, iters: int = 200) -> list:
    """Route S of a least-squares minimizer: Gauss-Newton iterations in mpmath."""
    x = [mp.mpf(v) for v in start]
    n = len(x)
    for _ in range(iters):
        r = residual(name, x, m)
        j = jacobian(name, x, m)
        jm = mp.matrix(len(r), n)
        for k in range(len(r)):
            for i in range(n):
                jm[k, i] = j[k * n + i]
        dx = mp.lu_solve(jm.T * jm, -(jm.T * mp.matrix(r)))
        x = [x[i] + dx[i] for i in range(n)]
    return x
