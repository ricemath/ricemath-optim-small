"""A float mirror of the methods of the crate and of the stub module docs.

Each function follows the method text of the module doc of its Rust item, operation by
operation, in the number type of `formulas.Num` (numpy float64 or float32; mpmath for the
bracket search in exact arithmetic). The generator uses the mirror to set the tolerance
factor `k` and the evaluation counts of each fixture row. It is not code under test.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol

GOLDEN_C = 0.3819660112501051
PHI = 1.618033988749895


class Arith(Protocol):
    """The number-type calls that the mirror uses (`formulas.Num` provides them)."""

    def c(self, v: float) -> float:
        """Return the constant v in the number type."""
        ...

    def finite(self, v: float) -> bool:
        """Return True for a finite value."""
        ...

    def inf(self) -> float:
        """Return the infinity of the number type."""
        ...

    def sqrt(self, v: float) -> float:
        """Return the square root."""
        ...

    def cbrt(self, v: float) -> float:
        """Return the cube root."""
        ...


NONFINITE = "NonFiniteValue"
LIMIT = "IterationLimit"
NOT_PD = "NotPositiveDefinite"


class OptError(Exception):
    """An error of a method: kind is the Error variant name (InvalidInput:<name> etc.)."""

    def __init__(self, kind: str, x: object = None, value: object = None) -> None:
        """Keep the kind and the best point and value of an IterationLimit."""
        super().__init__(kind)
        self.kind = kind
        self.x = x
        self.value = value


@dataclass
class Opts:
    """The fields of the crate's Options."""

    xtol_abs: float
    xtol_rel: float
    ftol_abs: float
    ftol_rel: float
    gtol: float = 0.0
    max_iter: int = 10_000
    max_evals: int = 100_000


def val(v: object, m: Arith) -> object:
    """Return v, or +infinity for a value that is not finite."""
    return v if m.finite(v) else m.inf()


@dataclass
class Scalar:
    """The result of a 1-D minimizer."""

    x: object
    value: object
    lo: object
    hi: object
    iterations: int
    evaluations: int
    stop: str


def golden(f: object, a: object, b: object, o: Opts, m: Arith) -> Scalar:
    """Golden-section search on [a, b] (module doc of src/golden.rs)."""
    c = m.c
    lo, hi = (a, b) if a <= b else (b, a)
    g = c(GOLDEN_C)
    xa, xb = c(o.xtol_abs), c(o.xtol_rel)
    x1 = lo + g * (hi - lo)
    x2 = hi - g * (hi - lo)
    f1, f2 = f(x1), f(x2)
    ev = 2
    if not m.finite(f1) and not m.finite(f2):
        raise OptError(NONFINITE)
    f1, f2 = val(f1, m), val(f2, m)
    it = 0
    while True:
        xbest, fbest = (x1, f1) if f1 <= f2 else (x2, f2)
        if hi - lo <= c(2.0) * (xa + xb * abs(xbest)):
            return Scalar(xbest, fbest, lo, hi, it, ev, "Tolerance")
        if it >= o.max_iter or ev >= o.max_evals:
            raise OptError(LIMIT, xbest, fbest)
        it += 1
        if f1 <= f2:
            hi, x2, f2 = x2, x1, f1
            x1 = lo + g * (hi - lo)
            if x1 >= x2:
                return Scalar(x2, f2, lo, hi, it, ev, "NoProgress")
            f1 = val(f(x1), m)
        else:
            lo, x1, f1 = x1, x2, f2
            x2 = hi - g * (hi - lo)
            if x2 <= x1:
                return Scalar(x1, f1, lo, hi, it, ev, "NoProgress")
            f2 = val(f(x2), m)
        ev += 1


def _brent_trial(pts: tuple, de: tuple, bounds: tuple, t1: float, m:Arith) -> tuple:
    """Return the new (d, e) of one Brent step: a parabolic step or a golden step."""
    c = m.c
    g, half, two, zero = c(GOLDEN_C), c(0.5), c(2.0), c(0.0)
    x, w, v, fx, fw, fv = pts
    d, e = de
    lo, hi = bounds
    mid = half * (lo + hi)
    t2 = two * t1
    if abs(e) > t1:
        r = (x - w) * (fx - fv)
        q = (x - v) * (fx - fw)
        p = (x - v) * q - (x - w) * r
        q = two * (q - r)
        if q > zero:
            p = -p
        else:
            q = -q
        if abs(p) < abs(half * q * e) and p > q * (lo - x) and p < q * (hi - x):
            e = d
            d = p / q
            u = x + d
            if u - lo < t2 or hi - u < t2:
                d = t1 if x < mid else -t1
            return d, e
    e = (hi - x) if x < mid else (lo - x)
    return g * e, e


def _brent_update(u: object, fu: object, pts: tuple, bounds: tuple) -> tuple:
    """Return the new (pts, bounds) of Brent's method after the trial point u."""
    x, w, v, fx, fw, fv = pts
    lo, hi = bounds
    if fu <= fx:
        if u < x:
            hi = x
        else:
            lo = x
        return (u, x, w, fu, fx, fw), (lo, hi)
    if u < x:
        lo = u
    else:
        hi = u
    if fu <= fw or w == x:
        v, fv, w, fw = w, fw, u, fu
    elif fu <= fv or v in (x, w):
        v, fv = u, fu
    return (x, w, v, fx, fw, fv), (lo, hi)


def brent_min(f: object, a: object, b: object, o: Opts, m: Arith) -> Scalar:
    """Brent's minimization: golden steps and parabolic steps (module doc of src/brent.rs)."""
    c = m.c
    lo, hi = (a, b) if a <= b else (b, a)
    half, two = c(0.5), c(2.0)
    x = lo + c(GOLDEN_C) * (hi - lo)
    fx = f(x)
    ev, it = 1, 0
    if not m.finite(fx):
        raise OptError(NONFINITE)
    pts = (x, x, x, fx, fx, fx)
    de = (c(0.0), c(0.0))
    while True:
        x, fx = pts[0], pts[3]
        mid = half * (lo + hi)
        t1 = c(o.xtol_abs) + c(o.xtol_rel) * abs(x)
        t2 = two * t1
        if abs(x - mid) <= t2 - half * (hi - lo):
            return Scalar(x, fx, lo, hi, it, ev, "Tolerance")
        if it >= o.max_iter or ev >= o.max_evals:
            raise OptError(LIMIT, x, fx)
        it += 1
        de = _brent_trial(pts, de, (lo, hi), t1, m)
        d = de[0]
        u = x + d if abs(d) >= t1 else (x + t1 if d > c(0.0) else x - t1)
        fu = val(f(u), m)
        ev += 1
        pts, (lo, hi) = _brent_update(u, fu, pts, (lo, hi))


def bracket_min(f: object, a: object, b: object, o: Opts, m: Arith) -> list:
    """Downhill bracket search with golden-ratio growth (module doc of src/bracket.rs).

    Returns [a, b, c, fa, fb, fc] and the evaluation count.
    """
    c = m.c
    phi = c(PHI)
    fa = f(a)
    ev = 1
    if not m.finite(fa):
        raise OptError(NONFINITE)
    fb = val(f(b), m)
    ev += 1
    if fb > fa:
        a, b, fa, fb = b, a, fb, fa
    x = b + phi * (b - a)
    fx = val(f(x), m)
    ev += 1
    while fx < fb:
        if ev >= o.max_evals:
            raise OptError(LIMIT, x, fx)
        a, fa, b, fb = b, fb, x, fx
        x = b + phi * (b - a)
        if not m.finite(x):
            raise OptError(LIMIT, b, fb)
        fx = val(f(x), m)
        ev += 1
    return [a, b, x, fa, fb, fx], ev


@dataclass
class Minimum:
    """The result of a method on a slice."""

    x: list
    value: object
    iterations: int
    evaluations: int
    jacobians: int
    stop: str


def _nm_converged(simplex: list, fv: list, bw: tuple, o: Opts, m: Arith) -> bool:
    """Return True when the simplex size and the f spread are within the tolerances."""
    c = m.c
    n = len(simplex) - 1
    b, w = bw
    xb = simplex[b]
    size = max(abs(simplex[i][j] - xb[j]) for i in range(n + 1) for j in range(n))
    spread = fv[w] - fv[b]
    scale = max(abs(v) for v in xb)
    return bool(size <= c(o.xtol_abs) + c(o.xtol_rel) * scale and
                spread <= c(o.ftol_abs) + c(o.ftol_rel) * abs(fv[b]))


def _nm_centroid(simplex: list, w: int, m: Arith) -> list:
    """Return the centroid of all vertices but the worst one (the order of the sum is kept)."""
    n = len(simplex) - 1
    inv_n = m.c(float(n))
    cen = []
    for j in range(n):
        t = m.c(0.0)
        for i in range(n + 1):
            if i != w:
                t = t + simplex[i][j]
        cen.append(t / inv_n)
    return cen


def _nm_move(f: object, state: tuple, bws: tuple, cen: list, m: Arith) -> int:
    """Replace the worst vertex (reflect, expand, contract) or shrink; return the evaluations."""
    simplex, fv = state
    b, w, s = bws
    n = len(simplex) - 1
    half, two = m.c(0.5), m.c(2.0)
    xb = simplex[b]
    xw = simplex[w]
    xr = [cen[j] + (cen[j] - xw[j]) for j in range(n)]
    fr = val(f(xr), m)
    ev = 1
    if fr < fv[b]:
        xe = [cen[j] + two * (cen[j] - xw[j]) for j in range(n)]
        fe = val(f(xe), m)
        ev += 1
        simplex[w], fv[w] = (xe, fe) if fe < fr else (xr, fr)
        return ev
    if fr < fv[s]:
        simplex[w], fv[w] = xr, fr
        return ev
    if fr < fv[w]:
        xc = [cen[j] + half * (xr[j] - cen[j]) for j in range(n)]
        fc = val(f(xc), m)
        ev += 1
        if fc <= fr:
            simplex[w], fv[w] = xc, fc
            return ev
    else:
        xc = [cen[j] + half * (xw[j] - cen[j]) for j in range(n)]
        fc = val(f(xc), m)
        ev += 1
        if fc < fv[w]:
            simplex[w], fv[w] = xc, fc
            return ev
    for i in range(n + 1):
        if i != b:
            simplex[i] = [xb[j] + half * (simplex[i][j] - xb[j]) for j in range(n)]
            fv[i] = val(f(simplex[i]), m)
            ev += 1
    return ev


def nelder_mead(f: object, x0: list, o: Opts, m: Arith) -> Minimum:
    """Run the Nelder-Mead simplex method (module doc of src/nelder_mead.rs)."""
    c = m.c
    n = len(x0)
    simplex = [list(x0)]
    for i in range(n):
        v = list(x0)
        v[i] = v[i] + c(0.05) * max(abs(x0[i]), c(1.0))
        simplex.append(v)
    f0 = f(simplex[0])
    if not m.finite(f0):
        raise OptError(NONFINITE)
    fv = [f0] + [val(f(v), m) for v in simplex[1:]]
    ev, it = n + 1, 0
    while True:
        b = min(range(n + 1), key=lambda i: (fv[i], i))
        w = max(range(n + 1), key=lambda i: (fv[i], i))
        s = max((i for i in range(n + 1) if i != w), key=lambda i: (fv[i], -i))
        if _nm_converged(simplex, fv, (b, w), o, m):
            return Minimum(simplex[b].copy(), fv[b], it, ev, 0, "Tolerance")
        if it >= o.max_iter or ev >= o.max_evals:
            raise OptError(LIMIT, simplex[b].copy(), fv[b])
        it += 1
        cen = _nm_centroid(simplex, w, m)
        ev += _nm_move(f, (simplex, fv), (b, w, s), cen, m)


LINE_MAX_ITER = 100
LINE_MAX_EVALS = 200


def _line(f: object, point: tuple, u: list, o: Opts, m: Arith) -> tuple:
    """Powell's line minimization along u from point (x, fx); return (x, fx, evaluations)."""
    x, fx = point
    lo = Opts(o.xtol_abs, o.xtol_rel, o.ftol_abs, o.ftol_rel, o.gtol, LINE_MAX_ITER,
              LINE_MAX_EVALS)
    n = len(x)

    def g(alpha: object) -> object:
        return f([x[j] + alpha * u[j] for j in range(n)])

    br, ev1 = bracket_min(g, m.c(0.0), m.c(1.0), lo, m)
    a, cc = br[0], br[2]
    s = brent_min(g, a, cc, lo, m)
    ev = ev1 + s.evaluations
    if s.value < fx:
        return [x[j] + s.x * u[j] for j in range(n)], s.value, ev
    return x, fx, ev


def powell(f: object, x0: list, o: Opts, m: Arith) -> Minimum:
    """Powell's direction-set method (module doc of src/powell.rs)."""
    c = m.c
    n = len(x0)
    dirs = [[c(1.0) if i == j else c(0.0) for j in range(n)] for i in range(n)]
    x = list(x0)
    fx = f(x)
    if not m.finite(fx):
        raise OptError(NONFINITE)
    ev, it = 1, 0
    while True:
        if it >= o.max_iter or ev >= o.max_evals:
            raise OptError(LIMIT, list(x), fx)
        it += 1
        xs, fs = list(x), fx
        big, ib = c(0.0), 0
        for i in range(n):
            fp = fx
            x, fx, e = _line(f, (x, fx), dirs[i], o, m)
            ev += e
            if fp - fx > big:
                big, ib = fp - fx, i
        if c(2.0) * (fs - fx) <= c(o.ftol_rel) * (abs(fs) + abs(fx)) + c(o.ftol_abs):
            return Minimum(list(x), fx, it, ev, 0, "Tolerance")
        d = [x[j] - xs[j] for j in range(n)]
        xt = [x[j] + d[j] for j in range(n)]
        ft = val(f(xt), m)
        ev += 1
        if ft < fs:
            t = c(2.0) * (fs - c(2.0) * fx + ft) * ((fs - fx - big) * (fs - fx - big)) - \
                big * ((fs - ft) * (fs - ft))
            if t < c(0.0):
                x, fx, e = _line(f, (x, fx), d, o, m)
                ev += e
                dirs[ib] = dirs[n - 1]
                dirs[n - 1] = d


def cholesky_factor(a: list, n: int, m: Arith) -> list:
    """Cholesky factor in place, lower triangle (module doc of src/linalg.rs)."""
    a = list(a)
    for j in range(n):
        s = a[j * n + j]
        for k in range(j):
            s = s - a[j * n + k] * a[j * n + k]
        if not s > m.c(0.0):
            raise OptError(NOT_PD)
        d = m.sqrt(s)
        a[j * n + j] = d
        for i in range(j + 1, n):
            s = a[i * n + j]
            for k in range(j):
                s = s - a[i * n + k] * a[j * n + k]
            a[i * n + j] = s / d
    return a


def cholesky_solve(lw: list, n: int, b: list) -> list:
    """Forward and back substitution with the factor (module doc of src/linalg.rs)."""
    y = list(b)
    for i in range(n):
        s = y[i]
        for k in range(i):
            s = s - lw[i * n + k] * y[k]
        y[i] = s / lw[i * n + i]
    for i in range(n - 1, -1, -1):
        s = y[i]
        for k in range(i + 1, n):
            s = s - lw[k * n + i] * y[k]
        y[i] = s / lw[i * n + i]
    return y


def gradient_fd(f: object, x: list, m: Arith) -> list:
    """Central-difference gradient (module doc of src/diff.rs)."""
    h0 = m.cbrt(m.eps)
    g = []
    x = list(x)
    for j in range(len(x)):
        xj = x[j]
        h = h0 * abs(xj)
        if h == m.c(0.0):
            h = h0
        xp, xm = xj + h, xj - h
        x[j] = xp
        fp = f(x)
        x[j] = xm
        fm = f(x)
        x[j] = xj
        g.append((fp - fm) / (xp - xm))
    return g


def jacobian_fd(res: object, x: list, r0: list, m: Arith) -> list:
    """Forward-difference Jacobian, row-major (module doc of src/diff.rs)."""
    h0 = m.sqrt(m.eps)
    n, mm = len(x), len(r0)
    jac = [None] * (mm * n)
    x = list(x)
    for j in range(n):
        xj = x[j]
        h = h0 * abs(xj)
        if h == m.c(0.0):
            h = h0
        x[j] = xj + h
        h = x[j] - xj
        rp = res(x)
        x[j] = xj
        for k in range(mm):
            jac[k * n + j] = (rp[k] - r0[k]) / h
    return jac


def _normal(jac: list, r: list, n: int, m: Arith) -> tuple:
    """Return J^T J (full, row-major) and J^T r, sums over the rows in order."""
    mm = len(r)
    a, g = [], []
    for i in range(n):
        for j in range(n):
            s = m.c(0.0)
            for k in range(mm):
                s = s + jac[k * n + i] * jac[k * n + j]
            a.append(s)
        s = m.c(0.0)
        for k in range(mm):
            s = s + jac[k * n + i] * r[k]
        g.append(s)
    return a, g


def _half_sq(r: list, m: Arith) -> float:
    s = m.c(0.0)
    for v in r:
        s = s + v * v
    return m.c(0.5) * s


def _lm_step(a: list, g: list, mu: float, m: Arith) -> list | None:
    """Solve (A + mu I) dx = -g; return None when the damped matrix is not positive definite."""
    n = len(g)
    damped = a.copy()
    for i in range(n):
        damped[i * n + i] = damped[i * n + i] + mu
    try:
        lw = cholesky_factor(damped, n, m)
    except OptError:
        return None
    return cholesky_solve(lw, n, [-v for v in g])


def _lm_predicted(dx: list, g: list, mu: float, m: Arith) -> float:
    """Return the predicted decrease of the model (the order of the sum is kept)."""
    pred = m.c(0.0)
    for i in range(len(dx)):
        pred = pred + dx[i] * (mu * dx[i] - g[i])
    return m.c(0.5) * pred


def levenberg_marquardt(res: object, jacf: object, x0: list, o: Opts, m: Arith) -> Minimum:
    """Levenberg-Marquardt with the gain-ratio damping rule (module doc of src/lm.rs).

    jacf is None for the finite-difference form (levenberg_marquardt_fd).
    """
    c = m.c
    n = len(x0)
    x = list(x0)
    r = res(x)
    ev, nj, it = 1, 0, 0
    if not all(m.finite(v) for v in r):
        raise OptError(NONFINITE)
    fcost = _half_sq(r, m)

    def jac_at(x: list, r: list) -> tuple:
        if jacf is None:
            return jacobian_fd(res, x, r, m), n
        return jacf(x), 0

    jac, e = jac_at(x, r)
    ev += e
    nj += 1
    a, g = _normal(jac, r, n, m)
    mu = c(1e-3) * max(a[i * n + i] for i in range(n))
    nu = c(2.0)
    while True:
        if max(abs(v) for v in g) <= c(o.gtol):
            return Minimum(x, fcost, it, ev, nj, "Gradient")
        if it >= o.max_iter or ev >= o.max_evals:
            raise OptError(LIMIT, x, fcost)
        it += 1
        dx = _lm_step(a, g, mu, m)
        if dx is None:
            mu, nu = mu * nu, nu * c(2.0)
            continue
        if max(abs(v) for v in dx) <= c(o.xtol_abs) + c(o.xtol_rel) * max(abs(v) for v in x):
            return Minimum(x, fcost, it, ev, nj, "SmallStep")
        xn = [x[i] + dx[i] for i in range(n)]
        rn = res(xn)
        ev += 1
        cn = _half_sq(rn, m) if all(m.finite(v) for v in rn) else m.inf()
        pred = _lm_predicted(dx, g, mu, m)
        rho = (fcost - cn) / pred
        if m.finite(cn) and rho > c(0.0):
            x, r, fcost = xn, rn, cn
            jac, e = jac_at(x, r)
            ev += e
            nj += 1
            a, g = _normal(jac, r, n, m)
            t = c(2.0) * rho - c(1.0)
            mu = mu * max(c(1.0) / c(3.0), c(1.0) - t * t * t)
            nu = c(2.0)
        else:
            mu, nu = mu * nu, nu * c(2.0)


def covariance(jac: list, mm: int, n: int, fcost: float, m: Arith) -> list:
    """s^2 (J^T J)^-1 with s^2 = 2 cost / (m - n), row-major (module doc of src/covariance.rs)."""
    a, _ = _normal(jac, [m.c(0.0)] * mm, n, m)
    lw = cholesky_factor(a, n, m)
    s2 = (fcost + fcost) / m.c(float(mm - n))
    cov = [None] * (n * n)
    for j in range(n):
        e = [m.c(1.0) if i == j else m.c(0.0) for i in range(n)]
        col = cholesky_solve(lw, n, e)
        for i in range(n):
            cov[i * n + j] = s2 * col[i]
    return cov
