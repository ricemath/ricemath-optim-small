"""Generate reference data for odr_fit and its relatives with mpmath (shares no code with the crate).

Each reference is the minimum of the FULL sum over the parameters and all corrections of x
(or, for an implicit curve, over the parameters and one curve parameter per point), found by a
damped Newton method with finite-difference derivatives at 80 digits. The crate formulas
(elimination of the corrections, Omega, Cholesky) are not used here.
"""
import argparse
import pathlib
import sys

import mpmath as mp

DPS = 80


def solve_min(obj, z0, free):
    """Minimize obj(z) over the free components of z by damped Newton; return z."""
    z = list(z0)
    idx = [i for i in range(len(z)) if free[i]]
    h = mp.mpf(10) ** -28

    def sub(v):
        w = list(z)
        for k, i in enumerate(idx):
            w[i] = v[k]
        return w

    def grad(v):
        g = []
        for k in range(len(v)):
            a, b = list(v), list(v)
            a[k] += h
            b[k] -= h
            g.append((obj(sub(a)) - obj(sub(b))) / (2 * h))
        return g

    v = [z[i] for i in idx]
    hh = mp.mpf(10) ** -20
    for _ in range(200):
        g = grad(v)
        if max(abs(t) for t in g) < mp.mpf(10) ** -40:
            break
        n = len(v)
        hess = mp.matrix(n, n)
        for k in range(n):
            w = list(v)
            w[k] += hh
            gk = grad(w)
            for r in range(n):
                hess[r, k] = (gk[r] - g[r]) / hh
        hess = (hess + hess.T) / 2
        lam = mp.mpf(0)
        f0 = obj(sub(v))
        for _try in range(60):
            m = hess + lam * mp.eye(n)
            try:
                step = mp.lu_solve(m, mp.matrix(g))
            except ZeroDivisionError:
                lam = lam * 10 + mp.mpf("1e-10")
                continue
            w = [v[k] - step[k] for k in range(n)]
            if obj(sub(w)) <= f0:
                v = w
                break
            lam = lam * 10 + mp.mpf("1e-10")
    return sub(v)


def explicit(f, x, y, cinv, beta0, free_beta, m, q):
    """Full sum over beta and all corrections; cinv[i] is the inverse of the (m+q) covariance.

    The true x is x + d, so the error of x is -d; the joint error vector is (-d, y - f(x + d)).
    """
    n = len(x) // m
    p = len(beta0)

    def obj(z):
        beta, tot = z[:p], mp.mpf(0)
        for i in range(n):
            d = z[p + i * m:p + (i + 1) * m]
            xt = [x[i * m + a] + d[a] for a in range(m)]
            fv = f(xt, beta)
            r = [-t for t in d] + [y[i * q + b] - fv[b] for b in range(q)]
            for a in range(m + q):
                for b in range(m + q):
                    tot += r[a] * cinv[i][a][b] * r[b]
        return tot

    z = solve_min(obj, list(beta0) + [mp.mpf(0)] * (n * m), list(free_beta) + [True] * (n * m))
    return z[:p], obj(z), z[p:]


def diag_cinv(sx, sy, n, m, q):
    out = []
    for i in range(n):
        d = [1 / sx[i * m + a] ** 2 for a in range(m)] + [1 / sy[i * q + b] ** 2 for b in range(q)]
        out.append([[d[a] if a == b else mp.mpf(0) for b in range(m + q)] for a in range(m + q)])
    return out


def fmt(v):
    return ",".join(mp.nstr(t, 25) for t in v)


def emit(name, **kw):
    return [f"{name}\t{k}\t{v if isinstance(v, str) else fmt(v)}" for k, v in kw.items()]


YX = [0, 0.9, 1.8, 2.6, 3.3, 4.4, 5.2, 6.1, 6.5, 7.4]
YY = [5.9, 5.4, 4.4, 4.6, 3.5, 3.7, 2.8, 2.8, 2.4, 1.5]
YWX = [1000, 1000, 500, 800, 200, 80, 60, 20, 1.8, 1]
YWY = [1, 1.8, 4, 8, 20, 20, 70, 70, 100, 500]


def line(x, b):
    return [b[0] + b[1] * x[0]]


def york_rows():
    x, y = [mp.mpf(str(v)) for v in YX], [mp.mpf(str(v)) for v in YY]
    sx = [1 / mp.sqrt(mp.mpf(str(w))) for w in YWX]
    sy = [1 / mp.sqrt(mp.mpf(str(w))) for w in YWY]
    n = 10
    cinv = diag_cinv(sx, sy, n, 1, 1)
    b0 = [mp.mpf(5), mp.mpf(-0.5)]
    rows = []
    b, s, d = explicit(line, x, y, cinv, b0, [True, True], 1, 1)
    rows += emit("york", n=str(n), m="1", q="1", x=x, y=y, sx=sx, sy=sy, start=b0, beta=b, s=[s], delta=d)
    # one parameter fixed
    b, s, d = explicit(line, x, y, cinv, [mp.mpf(5.5), mp.mpf(-0.5)], [False, True], 1, 1)
    rows += emit("york_fixed", fixed="1,0", start=[mp.mpf(5.5), mp.mpf(-0.5)], beta=b, s=[s])
    # active upper bound on the slope: the minimum is on the bound
    b, s, d = explicit(line, x, y, cinv, [mp.mpf(5.5), mp.mpf(-0.5)], [True, False], 1, 1)
    rows += emit("york_bound", upper="1e30,-0.5", start=[mp.mpf(5), mp.mpf(-0.3)], beta=b, s=[s])
    # large units: x times 1e6 (slope divided by 1e6)
    k = mp.mpf(10) ** 6
    xs, sxs = [t * k for t in x], [t * k for t in sx]
    cinv2 = diag_cinv(sxs, sy, n, 1, 1)
    b, s, d = explicit(line, xs, y, cinv2, [mp.mpf(5), mp.mpf(-0.5) / k], [True, True], 1, 1)
    rows += emit("york_scaled", x=xs, sx=sxs, start=[mp.mpf(5), mp.mpf(-0.4) / k], beta=b, s=[s])
    return rows


def expo_rows():
    n = 8
    x = [mp.mpf(i) * mp.mpf("0.3") for i in range(n)]
    y = [2 * mp.exp(-mp.mpf("0.7") * x[i]) * (1 + mp.mpf("0.04") * (-1) ** i * (i % 3 - 1)) for i in range(n)]
    sx = [mp.mpf("0.05")] * n
    sy = [mp.mpf("0.05") * (1 + mp.mpf(i) / 4) for i in range(n)]

    def f(xt, b):
        return [b[0] * mp.exp(b[1] * xt[0])]

    b0 = [mp.mpf("1.8"), mp.mpf("-0.6")]
    b, s, d = explicit(f, x, y, diag_cinv(sx, sy, n, 1, 1), b0, [True, True], 1, 1)
    return emit("expo", n=str(n), m="1", q="1", x=x, y=y, sx=sx, sy=sy, start=b0, beta=b, s=[s], delta=d)


def two_response_rows():
    n, m, q = 6, 1, 2
    x = [mp.mpf(i) * mp.mpf("0.5") for i in range(n)]
    y = []
    for i in range(n):
        t = x[i]
        y += [1 + 2 * t + mp.mpf("0.03") * (-1) ** i, 1 + mp.mpf("0.5") * t * t - mp.mpf("0.02") * i]

    def f(xt, b):
        return [b[0] + b[1] * xt[0], b[0] + b[2] * xt[0] ** 2]

    cov, cinv = [], []
    for i in range(n):
        sxx, s1, s2 = mp.mpf("0.04") + mp.mpf(i) / 100, mp.mpf("0.05"), mp.mpf("0.06")
        c = mp.matrix([[sxx, mp.mpf("0.01"), 0], [mp.mpf("0.01"), s1, mp.mpf("0.02")], [0, mp.mpf("0.02"), s2]])
        cov += [c[a, b] for a in range(3) for b in range(3)]
        ci = c ** -1
        cinv.append([[ci[a, b] for b in range(3)] for a in range(3)])
    b0 = [mp.mpf("0.9"), mp.mpf("1.9"), mp.mpf("0.6")]
    b, s, d = explicit(f, x, y, cinv, b0, [True] * 3, m, q)
    return emit("two_response", n=str(n), m="1", q="2", x=x, y=y, cov=cov, start=b0, beta=b, s=[s], delta=d)


def implicit(g, pts, sx, p, b0, nt):
    """Minimum over beta and one curve parameter per point; g(beta, t) gives the curve point."""
    n = len(pts) // 2

    def obj(z):
        beta, tot = z[:p], mp.mpf(0)
        for i in range(n):
            px, py = g(beta, z[p + i])
            tot += ((px - pts[2 * i]) / sx[2 * i]) ** 2 + ((py - pts[2 * i + 1]) / sx[2 * i + 1]) ** 2
        return tot

    z = solve_min(obj, list(b0) + list(nt), [True] * (p + n))
    return z[:p], obj(z)


def curve_rows():
    n = 8
    sx = [mp.mpf("0.02")] * (2 * n)
    pts = []
    for i in range(n):
        t = 2 * mp.pi * i / n
        r = 1 + mp.mpf("0.03") * (-1) ** i
        pts += [mp.mpf("0.3") + r * mp.cos(t), mp.mpf("-0.2") + r * mp.sin(t)]
    t0 = [2 * mp.pi * i / n for i in range(n)]

    def circ(b, t):
        return b[0] + b[2] * mp.cos(t), b[1] + b[2] * mp.sin(t)

    b0 = [mp.mpf("0.2"), mp.mpf("-0.1"), mp.mpf("1.1")]
    b, s = implicit(circ, pts, sx, 3, b0, t0)
    rows = emit("circle", n=str(n), m="2", x=pts, sx=sx, start=b0, beta=b, s=[s])
    n2 = 9
    sx2 = [mp.mpf("0.03")] * (2 * n2)
    pts2 = []
    for i in range(n2):
        t = 2 * mp.pi * i / n2
        pts2 += [1 + 2 * mp.cos(t) + mp.mpf("0.04") * (-1) ** i, -1 + mp.mpf("1.2") * mp.sin(t) + mp.mpf("0.03") * (i % 3 - 1)]

    def ell(b, t):
        return b[0] + b[2] * mp.cos(t), b[1] + b[3] * mp.sin(t)

    e0 = [mp.mpf("0.9"), mp.mpf("-0.9"), mp.mpf("1.9"), mp.mpf("1.3")]
    b, s = implicit(ell, pts2, sx2, 4, e0, [2 * mp.pi * i / n2 for i in range(n2)])
    return rows + emit("ellipse", n=str(n2), m="2", x=pts2, sx=sx2, start=e0, beta=b, s=[s])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = DPS
    head = (f"# gen_odr.py 1.0; date {args.date}; Python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; precision {DPS} digits; values printed with 25 digits")
    lines = [head, "case\tfield\tvalues",
             *york_rows(), *expo_rows(), *two_response_rows(), *curve_rows()]
    dest = pathlib.Path(__file__).resolve().parents[2] / "tests/data/odr.tsv"
    dest.write_text("\n".join(lines) + "\n", encoding="utf-8")
