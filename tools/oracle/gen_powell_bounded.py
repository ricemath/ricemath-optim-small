"""Generate bounded Powell data; run with oracle Python and --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from typing import TYPE_CHECKING, cast

import numpy as np

if TYPE_CHECKING:
    from gen_fixtures import Writer
    from mirror import Minimum, Opts

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
gen = importlib.import_module("gen_fixtures")
mp, scipy = gen.mp, gen.scipy
PROBLEMS = [
    ("sphere3", [0, 0, 0], [-4, -1, -4], [0.8, 4, 4], [0.8, -1, 0.5]),
    ("rosenbrock", [0.5, 0.2], [-2]*2, [0.5]*2, [0.5, 0.25]),
    ("beale", [3.5, 0.25], [0, 0.25], [3.5, 1], [3, 0.5]),
    ("booth", [0, 0], [-8]*2, [8]*2, [1, 3]),
    ("sphere3", [0, 0, 0], [0, -4, -4], [0, 4, 4], [0, -2, 0.5]),
]


def bounded_line(x: list, fx: object, u: list, bounds: tuple,
                 w: Writer, *, opts: Opts, evaluate: object) -> tuple:
    """Search the feasible line with numpy arithmetic and Brent's method."""
    lower, upper = bounds
    c, m = w.dtype, w.m
    def clip(v: list) -> list:
        return [min(max(a, lo), h) for a, lo, h in zip(v, lower, upper, strict=True)]
    amin, amax = c(-np.finfo(c).max), c(np.finfo(c).max)
    for a, d, lo, h in zip(x, u, lower, upper, strict=True):
        if d != 0:
            p, q = (lo - a) / d, (h - a) / d
            amin, amax = max(amin, min(p, q)), min(amax, max(p, q))
    if amin >= amax or not any(u):
        return x, fx, 0
    def g(alpha: object) -> object:
        return evaluate(clip([a + alpha*d for a, d in zip(x, u, strict=True)]))
    result = mi.brent_min(g, amin, amax, mi.Opts(
        opts.xtol_abs, opts.xtol_rel, opts.ftol_abs, opts.ftol_rel,
        max_iter=100, max_evals=200), m)
    if result.value < fx:
        x, fx = clip([a + result.x*d for a, d in zip(x, u, strict=True)]), result.value

    return x, fx, result.evaluations


def bounded_mirror(problem: tuple, w: Writer, opts: Opts) -> Minimum:
    """Independent numpy direction-set loop and feasible Brent line searches."""
    name, start, lower, upper, _ = problem
    c, m = w.dtype, w.m
    x, lower, upper = ([c(v) for v in seq] for seq in (start, lower, upper))
    dirs = [[c(i == j) for j in range(len(x))] for i in range(len(x))]
    ev, it = 1, 0

    def clip(v: list) -> list:
        return [min(max(a, lo), h) for a, lo, h in zip(v, lower, upper, strict=True)]

    def evaluate(v: list) -> object:
        return fo.fn(name, v, m)


    fx = evaluate(x)
    while it < opts.max_iter and ev < opts.max_evals:
        it += 1
        xs, fs, big, ib = list(x), fx, c(0), 0
        for i, u in enumerate(dirs):
            fp = fx
            x, fx, used = bounded_line(x, fx, u, (lower, upper), w, opts=opts, evaluate=evaluate)
            ev += used
            if fp - fx > big:
                big, ib = fp - fx, i
        if c(2)*(fs - fx) <= c(opts.ftol_rel)*(abs(fs) + abs(fx)) + c(opts.ftol_abs):
            return mi.Minimum(x, fx, it, ev, 0, "Tolerance")
        d = [a - b for a, b in zip(x, xs, strict=True)]
        ft = evaluate(clip([a + b for a, b in zip(x, d, strict=True)]))
        ev += 1
        a, b = fs - fx - big, fs - ft
        if ft < fs and c(2)*(fs - c(2)*fx + ft)*(a*a) - big*(b*b) < c(0):
            x, fx, used = bounded_line(x, fx, d, (lower, upper), w, opts=opts, evaluate=evaluate)
            ev += used
            dirs[ib], dirs[-1] = dirs[-1], d
    message = "bounded mirror limit"
    raise RuntimeError(message)


def write(dtype: type, date: str) -> None:
    """Write independent oracle, cross-check, mirror and invalid-input rows."""
    w = gen.Writer(dtype)
    for problem in PROBLEMS:
        name, start, lower, upper, optimum = problem
        xtol, ftol = (1e-7, 1e-12) if w.dtype is np.float64 else (1e-4, 1e-6)
        result = bounded_mirror(problem, w, mi.Opts(xtol, xtol, ftol, ftol))
        xo = [w.o.c(v) for v in optimum]
        fs = fo.fn(name, xo, w.o)
        gradient = [mp.diff(
            lambda z, j=j, name=name, xo=xo: fo.fn(name, [*xo[:j], z, *xo[j+1:]], w.o), v)
            for j, v in enumerate(xo)]
        for v, lo, h, g in zip(xo, lower, upper, gradient, strict=True):
            assert (lo == h or (v == w.o.c(lo) and g >= -mp.mpf("1e-60")) or
                    (v == w.o.c(h) and g <= mp.mpf("1e-60")) or abs(g) < mp.mpf("1e-60"))
        lam = fo.eig_range(fo.hessian(lambda v, nm=name: fo.fn(nm, v, w.o), xo))
        sx, sf = gen.scales(w, xo, fs, lam, xtol, ftol, slope=max(1, *map(abs, gradient)))
        cross = scipy.optimize.minimize(
            lambda v, nm=name: float(fo.fn(nm, v, fo.Num(np.float64))), start,
            method="Powell", bounds=list(zip(lower, upper, strict=True)),
            options={"xtol": xtol, "ftol": ftol, "maxiter": 10000})
        for index, (variant, oracle, actual, scale, xref) in enumerate(zip(
            ["x"]*len(xo) + ["f", "evaluations"], [*xo, fs, result.evaluations],
            [*result.x, result.value, result.evaluations], [*sx, sf, 1],
            [*cross.x, cross.fun, result.evaluations], strict=True
        )):
            key = gen.key("powell_bounded", name, variant, x0=gen.ltext(start),
                          xtol=xtol, ftol=ftol, index=index)
            w.add(key, oracle, "abs", scale, cast("float", actual),
                  x=float(xref), evals=result.evaluations)
            w.rows[-1].extend((gen.ltext(lower), gen.ltext(upper)))
    for variant, error, start, lo, hi in (
        ("empty", "x", "", "", ""),
        ("lower_length", "lower", "0,0,0", "-4,-4", "4,4,4"),
        ("upper_length", "upper", "0,0,0", "-4,-4,-4", "4,4,4,4"),
        ("lower_nan", "lower", "0,0,0", "nan,-4,-4", "4,4,4"),
        ("upper_inf", "upper", "0,0,0", "-4,-4,-4", "inf,4,4"),
        ("reversed", "lower", "0,0,0", "5,-4,-4", "4,4,4"),
        ("outside", "x", "5,0,0", "-4,-4,-4", "4,4,4"),
        ("x_nan", "x", "nan,0,0", "-4,-4,-4", "4,4,4"),
    ):
        w.error_row(gen.key("powell_bounded", "sphere3", variant, x0=start),
                    f"InvalidInput:{error}")
        w.rows[-1].extend((lo, hi))
    suffix = "" if dtype is np.float64 else "_f32"
    folder = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
    path = folder / f"powell_bounded{suffix}.tsv"
    path.parent.mkdir(exist_ok=True)
    header = [(f"# generator: tools/oracle/gen_powell_bounded.py 1.0; "
        f"python {sys.version.split()[0]}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
        ("# 70 digits; O: closed-form box minimizer with KKT check; X: scipy bounded Powell; "
        "P: exact mirror evaluations; bound: cases.tsv scale, power-of-two k >= 4 errors, >= 2"),
        "\t".join([*gen.COLUMNS, "lower", "upper"])]
    path.write_text("\n".join([*header, *("\t".join(r) for r in w.rows)]) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        for dtype in (np.float64, np.float32):
            write(dtype, args.date)

