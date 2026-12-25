"""Generate reference data for odr_fit and its relatives with mpmath.

Each reference is the minimum of the FULL sum over the parameters and all corrections of x
(or, for an implicit curve, over the parameters and one curve parameter per point), found by a
damped Newton method with finite-difference derivatives at 80 digits. The crate formulas
(elimination of the corrections, Omega, Cholesky) are not used here.
"""

import argparse
import pathlib
import sys
from collections.abc import Callable
from dataclasses import dataclass
from typing import TypeAlias

import mpmath as mp

DPS = 80
Num: TypeAlias = float
Vec: TypeAlias = list[float]
Rows: TypeAlias = list[str]
Model: TypeAlias = Callable[[Vec, Vec], Vec]


def num(text: str) -> Num:
    """Return the mpf of a decimal text."""
    return mp.mpf(text)


def gradient(obj: Callable[[Vec], Num], v: Vec) -> Vec:
    """Return the gradient of obj at v by central differences with step 1e-28."""
    h = mp.mpf(10) ** -28
    out = []
    for k in range(len(v)):
        a, b = v.copy(), v.copy()
        a[k] += h
        b[k] -= h
        out.append((obj(a) - obj(b)) / (2 * h))
    return out


def hessian(obj: Callable[[Vec], Num], v: Vec, g: Vec) -> Num:
    """Return the symmetric Hessian of obj at v from differences of the gradient."""
    hh = mp.mpf(10) ** -20
    n = len(v)
    hess = mp.matrix(n, n)
    for k in range(n):
        w = v.copy()
        w[k] += hh
        gk = gradient(obj, w)
        for r in range(n):
            hess[r, k] = (gk[r] - g[r]) / hh
    return (hess + hess.T) / 2


def newton_step(obj: Callable[[Vec], Num], v: Vec, g: Vec) -> Vec:
    """Return v after one damped Newton step that does not raise obj."""
    hess = hessian(obj, v, g)
    f0 = obj(v)
    lam = mp.mpf(0)
    for _ in range(60):
        try:
            step = mp.lu_solve(hess + lam * mp.eye(len(v)), mp.matrix(g))
        except ZeroDivisionError:
            step = None
        if step is not None:
            w = [v[k] - step[k] for k in range(len(v))]
            if obj(w) <= f0:
                return w
        lam = lam * 10 + mp.mpf("1e-10")
    return v


def solve_min(obj: Callable[[Vec], Num], z0: Vec, free: list[bool]) -> Vec:
    """Minimize obj(z) over the free components of z by damped Newton; return z."""
    idx = [i for i in range(len(z0)) if free[i]]

    def sub(v: Vec) -> Vec:
        w = z0.copy()
        for k, i in enumerate(idx):
            w[i] = v[k]
        return w

    def part(v: Vec) -> Num:
        return obj(sub(v))

    v = [z0[i] for i in idx]
    for _ in range(200):
        g = gradient(part, v)
        if max(abs(t) for t in g) < mp.mpf(10) ** -40:
            break
        v = newton_step(part, v, g)
    return sub(v)


@dataclass
class Problem:
    """Data of an explicit fit: n points with m x values and q y values, inverse covariances."""

    f: Model
    x: Vec
    y: Vec
    cinv: list[list[Vec]]
    m: int
    q: int


def explicit_obj(pr: Problem, p: int, z: Vec) -> Num:
    """Return the full sum at z = (beta, corrections); the error of x is minus the correction."""
    m, q = pr.m, pr.q
    tot = mp.mpf(0)
    for i in range(len(pr.x) // m):
        d = z[p + i * m : p + (i + 1) * m]
        fv = pr.f([pr.x[i * m + a] + d[a] for a in range(m)], z[:p])
        r = [-t for t in d] + [pr.y[i * q + b] - fv[b] for b in range(q)]
        for a in range(m + q):
            for b in range(m + q):
                tot += r[a] * pr.cinv[i][a][b] * r[b]
    return tot


def explicit(pr: Problem, beta0: Vec, free_beta: list[bool]) -> tuple[Vec, Num, Vec]:
    """Return beta, the minimum of the full sum and the corrections."""
    p = len(beta0)
    nd = len(pr.x)

    def obj(z: Vec) -> Num:
        return explicit_obj(pr, p, z)

    z = solve_min(obj, [*beta0, *([mp.mpf(0)] * nd)], [*free_beta, *([True] * nd)])
    return z[:p], obj(z), z[p:]


def point_term(pr: Problem, i: int, beta: Vec, d: Vec) -> Num:
    """Return the term of point i of the full sum at the corrections d."""
    m, q = pr.m, pr.q
    fv = pr.f([pr.x[i * m + a] + d[a] for a in range(m)], beta)
    r = [-t for t in d] + [pr.y[i * q + b] - fv[b] for b in range(q)]
    return sum(
        r[a] * pr.cinv[i][a][b] * r[b] for a in range(m + q) for b in range(m + q)
    )


def reduced_explicit(
    pr: Problem, beta0: Vec, free_beta: list[bool]
) -> tuple[Vec, Num]:
    """Return beta and the minimum of the REDUCED sum.

    For each beta, each point is minimized over its own corrections first
    (a nested search), then the result over beta only.
    """

    def obj(beta: Vec) -> Num:
        tot = mp.mpf(0)
        for i in range(len(pr.x) // pr.m):

            def term(d: Vec, i: int = i) -> Num:
                return point_term(pr, i, beta, d)

            d = solve_min(term, [mp.mpf(0)] * pr.m, [True] * pr.m)
            tot += term(d)
        return tot

    b = solve_min(obj, beta0, free_beta)
    return b, obj(b)


def both_ways(
    pr: Problem, beta0: Vec, free_beta: list[bool]
) -> tuple[Vec, Num, Vec, Vec, Num]:
    """Return beta, S, the corrections, and beta and S of the reduced sum; stop when they differ."""
    b, s, d = explicit(pr, beta0, free_beta)
    b2, s2 = reduced_explicit(pr, beta0, free_beta)
    tol = mp.mpf(10) ** -18
    if abs(s - s2) > tol * abs(s) or any(
        abs(u - v) > tol * max(1, abs(u)) for u, v in zip(b, b2, strict=True)
    ):
        msg = f"the two ways differ: {b} {s} / {b2} {s2}"
        raise SystemExit(msg)
    return b, s, d, b2, s2


def diag_cinv(sx: Vec, sy: Vec, m: int, q: int) -> list[list[Vec]]:
    """Return the inverse covariance blocks for independent errors."""
    out = []
    for i in range(len(sx) // m):
        d = [1 / sx[i * m + a] ** 2 for a in range(m)] + [
            1 / sy[i * q + b] ** 2 for b in range(q)
        ]
        out.append(
            [
                [d[a] if a == b else mp.mpf(0) for b in range(m + q)]
                for a in range(m + q)
            ]
        )
    return out


def fmt(v: Vec) -> str:
    """Return the values with 25 digits, comma separated."""
    return ",".join(str(mp.nstr(t, 25)) for t in v)


def emit(name: str, **kw: str | Vec) -> Rows:
    """Return the rows `name<TAB>field<TAB>values`."""
    return [
        f"{name}\t{k}\t{v if isinstance(v, str) else fmt(v)}" for k, v in kw.items()
    ]


YX = [0, 0.9, 1.8, 2.6, 3.3, 4.4, 5.2, 6.1, 6.5, 7.4]
YY = [5.9, 5.4, 4.4, 4.6, 3.5, 3.7, 2.8, 2.8, 2.4, 1.5]
YWX = [1000, 1000, 500, 800, 200, 80, 60, 20, 1.8, 1]
YWY = [1, 1.8, 4, 8, 20, 20, 70, 70, 100, 500]


def line(x: Vec, b: Vec) -> Vec:
    """Return the straight line b0 + b1 x."""
    return [b[0] + b[1] * x[0]]


def york_rows() -> Rows:
    """Return the York line, with one parameter fixed, with a bound, and with x scaled."""
    x, y = [num(str(v)) for v in YX], [num(str(v)) for v in YY]
    sx = [1 / mp.sqrt(num(str(w))) for w in YWX]
    sy = [1 / mp.sqrt(num(str(w))) for w in YWY]
    pr = Problem(line, x, y, diag_cinv(sx, sy, 1, 1), 1, 1)
    b0 = [mp.mpf(5), mp.mpf(-0.5)]
    b, s, d, br, sr = both_ways(pr, b0, [True, True])
    rows = emit(
        "york",
        n="10",
        m="1",
        q="1",
        x=x,
        y=y,
        sx=sx,
        sy=sy,
        start=b0,
        beta=b,
        s=[s],
        delta=d,
        beta_red=br,
        s_red=[sr],
    )
    start = [num("5.5"), mp.mpf(-0.5)]
    b, s, _, br, sr = both_ways(pr, start, [False, True])
    rows += emit(
        "york_fixed", fixed="1,0", start=start, beta=b, s=[s], beta_red=br, s_red=[sr]
    )
    b, s, _, br, sr = both_ways(pr, start, [True, False])
    rows += emit(
        "york_bound",
        upper="1e30,-0.5",
        start=[mp.mpf(5), num("-0.3")],
        beta=b,
        s=[s],
        beta_red=br,
        s_red=[sr],
    )
    k = mp.mpf(10) ** 6
    xs, sxs = [t * k for t in x], [t * k for t in sx]
    pr2 = Problem(line, xs, y, diag_cinv(sxs, sy, 1, 1), 1, 1)
    b, s, _ = explicit(pr2, [mp.mpf(5), mp.mpf(-0.5) / k], [True, True])
    rows += emit(
        "york_scaled", x=xs, sx=sxs, start=[mp.mpf(5), num("-0.4") / k], beta=b, s=[s]
    )
    return rows


def expo(x: Vec, b: Vec) -> Vec:
    """Return b0 exp(b1 x)."""
    return [b[0] * mp.exp(b[1] * x[0])]


def expo_rows() -> Rows:
    """Return the exponential fit rows."""
    n = 8
    x = [mp.mpf(i) * num("0.3") for i in range(n)]
    noise = [num("0.04") * (-1) ** i * (i % 3 - 1) for i in range(n)]
    y = [2 * mp.exp(-num("0.7") * x[i]) * (1 + noise[i]) for i in range(n)]
    sx = [num("0.05")] * n
    sy = [num("0.05") * (1 + mp.mpf(i) / 4) for i in range(n)]
    b0 = [num("1.8"), num("-0.6")]
    pr = Problem(expo, x, y, diag_cinv(sx, sy, 1, 1), 1, 1)
    b, s, d, br, sr = both_ways(pr, b0, [True, True])
    return emit(
        "expo",
        n=str(n),
        m="1",
        q="1",
        x=x,
        y=y,
        sx=sx,
        sy=sy,
        start=b0,
        beta=b,
        s=[s],
        delta=d,
        beta_red=br,
        s_red=[sr],
    )


def rational(x: Vec, b: Vec) -> Vec:
    """Return (b0 + b1 x) / (1 + b2 x)."""
    return [(b[0] + b[1] * x[0]) / (1 + b[2] * x[0])]


def sine(x: Vec, b: Vec) -> Vec:
    """Return b0 sin(b1 x)."""
    return [b[0] * mp.sin(b[1] * x[0])]


def shaped_rows(
    name: str, f: Model, truth_start: tuple[Vec, Vec], step: str, n: int
) -> Rows:
    """Return the rows of a one-x, one-y problem: data near f(truth), with fixed wobble."""
    truth, start = truth_start
    x = [mp.mpf(i) * num(step) + num("0.1") for i in range(n)]
    y = [
        f([x[i]], truth)[0] + num("0.03") * (-1) ** i * (1 + mp.mpf(i % 3) / 2)
        for i in range(n)
    ]
    sx = [num("0.04") + mp.mpf(i % 2) / 100 for i in range(n)]
    sy = [num("0.05") * (1 + mp.mpf(i) / 8) for i in range(n)]
    pr = Problem(f, x, y, diag_cinv(sx, sy, 1, 1), 1, 1)
    b, s, d, br, sr = both_ways(pr, start, [True] * len(start))
    return emit(
        name,
        n=str(n),
        m="1",
        q="1",
        x=x,
        y=y,
        sx=sx,
        sy=sy,
        start=start,
        beta=b,
        s=[s],
        delta=d,
        beta_red=br,
        s_red=[sr],
    )


def shape_rows() -> Rows:
    """Return the rational function and the sine rows."""
    return shaped_rows(
        "rational",
        rational,
        (
            [mp.mpf(1), mp.mpf(2), num("0.5")],
            [num("0.9"), num("1.8"), num("0.4")],
        ),
        "0.3",
        9,
    ) + shaped_rows(
        "sine", sine, ([mp.mpf(2), num("1.5")], [num("1.8"), num("1.45")]), "0.35", 8
    )


def two(x: Vec, b: Vec) -> Vec:
    """Return the two responses (b0 + b1 x, b0 + b2 x^2)."""
    return [b[0] + b[1] * x[0], b[0] + b[2] * x[0] ** 2]


def two_response_rows() -> Rows:
    """Return the fit of two responses with correlated errors."""
    n = 6
    x = [mp.mpf(i) * num("0.5") for i in range(n)]
    y: Vec = []
    for i in range(n):
        y += [
            1 + 2 * x[i] + num("0.03") * (-1) ** i,
            1 + num("0.5") * x[i] ** 2 - num("0.02") * i,
        ]
    cov: Vec = []
    cinv = []
    for i in range(n):
        c = mp.matrix(
            [
                [num("0.04") + mp.mpf(i) / 100, num("0.01"), 0],
                [num("0.01"), num("0.05"), num("0.02")],
                [0, num("0.02"), num("0.06")],
            ]
        )
        cov += [c[a, b] for a in range(3) for b in range(3)]
        ci = c**-1
        cinv.append([[ci[a, b] for b in range(3)] for a in range(3)])
    b0 = [num("0.9"), num("1.9"), num("0.6")]
    b, s, d, br, sr = both_ways(Problem(two, x, y, cinv, 1, 2), b0, [True] * 3)
    return emit(
        "two_response",
        n=str(n),
        m="1",
        q="2",
        x=x,
        y=y,
        cov=cov,
        start=b0,
        beta=b,
        s=[s],
        delta=d,
        beta_red=br,
        s_red=[sr],
    )


def circle(b: Vec, t: Num) -> tuple[Num, Num]:
    """Return the point at angle t of the circle with centre (b0, b1) and radius b2."""
    return b[0] + b[2] * mp.cos(t), b[1] + b[2] * mp.sin(t)


def ellipse(b: Vec, t: Num) -> tuple[Num, Num]:
    """Return the point at angle t of the axis-parallel ellipse (centre b0, b1; axes b2, b3)."""
    return b[0] + b[2] * mp.cos(t), b[1] + b[3] * mp.sin(t)


def implicit(
    curve: Callable[[Vec, Num], tuple[Num, Num]],
    pts: Vec,
    sx: Num,
    start: tuple[Vec, Vec],
) -> tuple[Vec, Num, Vec, Num]:
    """Return beta and the minimum over beta and one curve parameter per point."""
    b0, t0 = start
    p, n = len(b0), len(pts) // 2

    def obj(z: Vec) -> Num:
        tot = mp.mpf(0)
        for i in range(n):
            px, py = curve(z[:p], z[p + i])
            tot += ((px - pts[2 * i]) / sx) ** 2 + ((py - pts[2 * i + 1]) / sx) ** 2
        return tot

    z = solve_min(obj, [*b0, *t0], [True] * (p + n))
    b, s = z[:p], obj(z)
    # the reduced sum: each point is minimized over its own curve parameter first
    def reduced(beta: Vec) -> Num:
        tot = mp.mpf(0)
        for i in range(n):

            def term(t: Vec, i: int = i) -> Num:
                px, py = curve(beta, t[0])
                return ((px - pts[2 * i]) / sx) ** 2 + ((py - pts[2 * i + 1]) / sx) ** 2

            tot += term(solve_min(term, [t0[i]], [True]))
        return tot

    b2 = solve_min(reduced, b0, [True] * p)
    s2 = reduced(b2)
    tol = mp.mpf(10) ** -18
    if abs(s - s2) > tol * abs(s) or any(
        abs(u - v) > tol * max(1, abs(u)) for u, v in zip(b, b2, strict=True)
    ):
        msg = f"the two ways differ (implicit): {b} {s} / {b2} {s2}"
        raise SystemExit(msg)
    return b, s, b2, s2


def curve_rows() -> Rows:
    """Return the circle and the ellipse rows."""
    n = 8
    sx = num("0.02")
    pts: Vec = []
    for i in range(n):
        t, r = 2 * mp.pi * i / n, 1 + num("0.03") * (-1) ** i
        pts += [num("0.3") + r * mp.cos(t), num("-0.2") + r * mp.sin(t)]
    angles = [2 * mp.pi * i / n for i in range(n)]
    b0 = [num("0.2"), num("-0.1"), num("1.1")]
    b, s, br, sr = implicit(circle, pts, sx, (b0, angles))
    rows = emit(
        "circle",
        n=str(n),
        m="2",
        x=pts,
        sx=[sx] * (2 * n),
        start=b0,
        beta=b,
        s=[s],
        beta_red=br,
        s_red=[sr],
    )
    n2 = 9
    sx2 = num("0.03")
    pts2: Vec = []
    for i in range(n2):
        t = 2 * mp.pi * i / n2
        pts2 += [
            1 + 2 * mp.cos(t) + num("0.04") * (-1) ** i,
            -1 + num("1.2") * mp.sin(t) + num("0.03") * (i % 3 - 1),
        ]
    e0 = [num("0.9"), num("-0.9"), num("1.9"), num("1.3")]
    angles2 = [2 * mp.pi * i / n2 for i in range(n2)]
    b, s, br, sr = implicit(ellipse, pts2, sx2, (e0, angles2))
    return rows + emit(
        "ellipse",
        n=str(n2),
        m="2",
        x=pts2,
        sx=[sx2] * (2 * n2),
        start=e0,
        beta=b,
        s=[s],
        beta_red=br,
        s_red=[sr],
    )


def main() -> None:
    """Write tests/data/odr.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(DPS):
        head = (
            f"# gen_odr.py 1.0; date {args.date}; Python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; precision {DPS} digits; values printed with 25 digits"
        )
        lines = [
            head,
            "case\tfield\tvalues",
            *york_rows(),
            *expo_rows(),
            *shape_rows(),
            *two_response_rows(),
            *curve_rows(),
        ]
        dest = pathlib.Path(__file__).resolve().parents[2] / "tests/data/odr.tsv"
        dest.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
