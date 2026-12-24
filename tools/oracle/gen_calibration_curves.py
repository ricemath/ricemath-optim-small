"""Generate reference values for the calibration curves (src/calibration.rs).

Shares no code with the crate. Every value is computed with mpmath at 40 digits from the
definition of the curve: derivatives by mpmath numerical differentiation, the inverse and the
half response by root finding on the curve itself, the fits by a damped Gauss-Newton solve in
high precision, and the covariance as s^2 (J^T W J)^-1.

Columns: kind, curve, p, xs, ys, weights, cov, extra, expected. Lists are comma separated.
"""

from __future__ import annotations

import argparse
import csv
import importlib
import pathlib
import sys
from typing import Any

mp = importlib.import_module("mpmath")
DIGITS = 40
MPF = Any
PARAMS = {
    "logistic4": [[0.05, 1.3, mp.log(2.5), 3.2], [10.0, 0.8, mp.log(0.7), 0.4]],
    "logistic5": [[0.1, 1.1, mp.log(3), 5.0, 0.6], [8.0, 1.7, mp.log(0.2), 0.3, 2.5]],
    "michaelis_menten": [[12.0, mp.log(4)], [0.7, mp.log(0.05)]],
}
XS = [0.02, 0.05, 0.1, 0.2, 0.4, 0.8, 1.5, 3.0, 6.0, 12.0, 25.0, 60.0]


def curve(kind: str, p: list, x: MPF) -> MPF:
    """Return the curve from its definition."""
    if kind == "michaelis_menten":
        return p[0] * x / (mp.exp(p[1]) + x)
    u = p[1] * (mp.log(x) - p[2])
    g = p[4] if kind == "logistic5" else 1
    return p[3] + (p[0] - p[3]) / (1 + mp.exp(u)) ** g


def replaced(p: list, k: int, v: MPF) -> list:
    """Return a copy of p with entry k set to v."""
    q = p.copy()
    q[k] = v
    return q


def grad(kind: str, p: list, x: MPF) -> list:
    """Return the derivatives with respect to each parameter, by numerical differentiation."""
    return [
        mp.diff(lambda v, k=k: curve(kind, replaced(p, k, v), x), p[k])
        for k in range(len(p))
    ]


def inverse(kind: str, p: list, y: MPF, x0: float) -> MPF:
    """Return the log concentration of a response, by root finding on the curve."""
    return mp.findroot(
        lambda lx: curve(kind, p, mp.exp(lx)) - y,
        (mp.log(x0) - 40, mp.log(x0) + 40),
        solver="illinois",
        tol=mp.mpf(10) ** (2 - DIGITS),
        maxsteps=500,
    )


def half(kind: str, p: list) -> MPF:
    """Return the concentration at half response, by root finding."""
    target = p[0] / 2 if kind == "michaelis_menten" else (p[0] + p[3]) / 2
    return mp.exp(inverse(kind, p, target, 1.0))


def fmt(values: list) -> str:
    """Comma separated list."""
    return ",".join(
        mp.nstr(mp.mpf(v), DIGITS, min_fixed=-6, max_fixed=6) for v in values
    )


def cov_of(p: list) -> list:
    """Return a deterministic positive definite matrix, row-major."""
    s = [mp.mpf("0.02") * (abs(v) + 1) for v in p]
    return [
        mp.mpf("0.4") ** abs(i - j) * s[i] * s[j]
        for i in range(len(p))
        for j in range(len(p))
    ]


def quad(cov: list, v: list) -> MPF:
    """v^T cov v."""
    n = len(v)
    return sum(v[i] * cov[i * n + j] * v[j] for i in range(n) for j in range(n))


def least_squares(kind: str, start: list, xs: list, ys: list, ws: list) -> tuple:
    """Weighted least squares by Gauss-Newton with step halving; (p, cost, cov)."""
    n, m = len(start), len(xs)
    p = [mp.mpf(v) for v in start]

    def cost(q: list) -> MPF:
        return (
            sum(
                w * (curve(kind, q, x) - y) ** 2
                for x, y, w in zip(xs, ys, ws, strict=True)
            )
            / 2
        )

    def system(q: list) -> tuple:
        jac = mp.matrix(m, n)
        for i, x in enumerate(xs):
            for k, v in enumerate(grad(kind, q, x)):
                jac[i, k] = v
        res = mp.matrix([curve(kind, q, x) - y for x, y in zip(xs, ys, strict=True)])
        wmat = mp.diag([mp.mpf(w) for w in ws])
        return jac.T * wmat * jac, jac.T * wmat * res

    for _ in range(60):
        a, g = system(p)
        step = mp.lu_solve(a, -g)
        t = mp.mpf(1)
        base = cost(p)
        while (
            t > mp.mpf(2) ** -20 and cost([p[k] + t * step[k] for k in range(n)]) > base
        ):
            t /= 2
        p = [p[k] + t * step[k] for k in range(n)]
        if mp.norm(t * step) < mp.mpf(10) ** (8 - DIGITS):
            break
    a, _ = system(p)
    c = cost(p)
    inv = a**-1
    s2 = 2 * c / (m - n)
    return p, c, [s2 * inv[i, j] for i in range(n) for j in range(n)]


def point_rows(kind: str, p: list) -> list:
    """Value, inverse and half-response rows of one parameter set."""
    out = []
    n = len(p)
    cov = cov_of(p)
    for x in (0.05, 0.9, 7.0, 40.0):
        g = grad(kind, p, x)
        f = curve(kind, p, x)
        sd = mp.sqrt(quad(cov, g))
        out.extend(
            (
                ["value", kind, fmt(p), fmt([x]), "", "", "", "", fmt([f, *g])],
                ["value_u", kind, fmt(p), fmt([x]), "", "", fmt(cov), "", fmt([f, sd])],
            )
        )
    for x0 in (0.1, 1.0, 8.0):
        y = mp.mpf(float(curve(kind, p, x0)))
        xr = mp.exp(inverse(kind, p, y, x0))
        sig = mp.mpf("0.03") * (abs(p[0]) + 1)
        dfdx = mp.diff(lambda v: curve(kind, p, v), xr)
        dxdp = [-v / dfdx for v in grad(kind, p, xr)]
        sd = mp.sqrt(quad(cov, dxdp) + (sig / dfdx) ** 2)
        out.extend(
            (
                ["inverse", kind, fmt(p), "", fmt([y]), "", "", "", fmt([xr])],
                [
                    "inverse_u",
                    kind,
                    fmt(p),
                    "",
                    fmt([y]),
                    "",
                    fmt(cov),
                    fmt([sig]),
                    fmt([xr, sd]),
                ],
            )
        )
    hx = half(kind, p)
    dh = [mp.diff(lambda v, k=k: half(kind, replaced(p, k, v)), p[k]) for k in range(n)]
    out.extend(
        (
            ["half", kind, fmt(p), "", "", "", "", "", fmt([hx])],
            [
                "half_u",
                kind,
                fmt(p),
                "",
                "",
                "",
                fmt(cov),
                "",
                fmt([hx, mp.sqrt(quad(cov, dh))]),
            ],
        )
    )
    return out


def fit_rows(kind: str, p: list) -> list:
    """Exact-data and fixed-noise fit rows of one parameter set."""
    out = []
    xs = XS[1:] if kind == "michaelis_menten" else XS
    ws = [1.0 + (i % 3) * 0.5 for i in range(len(xs))]
    for noise in (0, 1):
        amp = mp.mpf("0.02") * abs(curve(kind, p, xs[-1]) - curve(kind, p, xs[0]))
        ys = [
            float(curve(kind, p, x) + noise * amp * (((i * 5) % 7) - 3) / 3)
            for i, x in enumerate(xs)
        ]
        expected, c, cv = least_squares(kind, p, xs, ys, ws)
        name = "fit_noise" if noise else "fit_exact"
        out.append(
            [
                name,
                kind,
                fmt(p),
                fmt(xs),
                fmt(ys),
                fmt(ws),
                "",
                "",
                fmt([*expected, c, *cv]),
            ]
        )
    return out


def rows() -> list:
    """All rows."""
    out = []
    for kind, sets in PARAMS.items():
        for raw in sets:
            p = [mp.mpf(v) for v in raw]
            out += point_rows(kind, p)
            out += fit_rows(kind, p)
        xs = XS[1:]
        out.append(
            [
                "no_curve",
                kind,
                "",
                fmt(xs),
                fmt([0.0 if kind == "michaelis_menten" else 2.5] * len(xs)),
                "",
                "",
                "",
                "",
            ]
        )
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    path = (
        pathlib.Path(__file__).resolve().parents[2]
        / "tests"
        / "data"
        / "calibration_curves.tsv"
    )
    with mp.workdps(DIGITS), path.open("w", encoding="utf-8", newline="") as stream:
        stream.write(
            "# generator: tools/oracle/gen_calibration_curves.py 1.0; "
            f"python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; date {date}; precision {DIGITS} digits\n"
        )
        stream.write(
            "# value: expected = f, then df/dp. inverse: ys = signal, expected = x.\n"
            "# *_u: cov row-major; expected = value, sd. inverse_u: extra = sigma_y.\n"
            "# fit_*: expected = p, cost = sum w r^2 / 2, then cov = s^2 (J^T W J)^-1,\n"
            "# s^2 = 2 cost/(m-n).\n"
        )
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(
            ["kind", "curve", "p", "xs", "ys", "weights", "cov", "extra", "expected"]
        )
        writer.writerows(rows())
