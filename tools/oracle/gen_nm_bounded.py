"""Generate bounded Nelder-Mead data; run with oracle Python and --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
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
ROOT = pathlib.Path(__file__).resolve().parents[2]
# name, start, lower, upper, closed-form box minimizer
PROBLEMS = [
    ("sphere3", [0, 0, 0], [-4]*3, [4]*3, [1, -2, 0.5]),
    ("ellipse4", [0, 0, 0, 0], [-2]*4, [0.8, 2, 3, 2], [0.8, -1, 2, 0.5]),
    ("booth", [0, 0], [-8]*2, [8]*2, [1, 3]),
    ("rosenbrock", [-1.2, 1], [-5]*2, [5]*2, [1, 1]),
    ("beale", [3.5, 0.25], [0, 0.25], [3.5, 1], [3, 0.5]),
]


def bounded_mirror(problem: tuple, w: Writer, opts: Opts) -> Minimum:
    """Adapt the independent mirror by clipping its mutable evaluation points."""
    name, start, lower, upper, _ = problem
    t = w.dtype
    x0 = [t(v) for v in start]
    calls = 0

    def evaluate(v: list) -> object:
        nonlocal calls
        # Initial calls follow vertex order; reverse an overflowing positive step.
        if 0 < calls <= len(x0):
            j = calls - 1
            if v[j] > t(upper[j]):
                v[j] = x0[j] - t(0.05) * max(abs(x0[j]), t(1))
        calls += 1
        for j, (lo, hi) in enumerate(zip(lower, upper, strict=True)):
            v[j] = min(max(v[j], t(lo)), t(hi))
        return fo.fn(name, v, w.m)

    return mi.nelder_mead(evaluate, x0, opts, w.m)


def rows(problem: tuple, w: Writer) -> list:
    """Generate x, f and exact evaluation-count rows from independent routes."""
    name, start, lower, upper, optimum = problem
    xtol, ftol = (1e-7, 1e-12) if w.dtype is np.float64 else (1e-4, 1e-6)
    opts = mi.Opts(xtol, xtol, ftol, ftol)
    result = bounded_mirror(problem, w, opts)
    xo = [w.o.c(v) for v in optimum]
    fs = fo.fn(name, xo, w.o)
    lam = fo.eig_range(fo.hessian(lambda v: fo.fn(name, v, w.o), xo))
    sx, sf = gen.scales(w, xo, fs, lam, xtol, ftol)
    cross = scipy.optimize.minimize(lambda v: float(fo.fn(name, v, fo.Num(np.float64))), start,
        method="Nelder-Mead", bounds=list(zip(lower, upper, strict=True)),
        options={"xatol": xtol, "fatol": ftol, "maxiter": 10000})
    out = []
    for index, (variant, oracle, actual, scale, xref) in enumerate(zip(
        ["x"]*len(xo) + ["f", "evaluations"], [*xo, fs, result.evaluations],
        [*result.x, result.value, result.evaluations], [*sx, sf, 1],
        [*cross.x, cross.fun, result.evaluations], strict=True
    )):
        key = gen.key("nelder_mead_bounded", name, variant, x0=gen.ltext(start),
                      xtol=xtol, ftol=ftol, index=index)
        w.add(key, oracle, "abs", scale, cast(float, actual), x=float(xref), evals=result.evaluations)
        row = w.rows.pop()
        out.append([*row, gen.ltext(lower), gen.ltext(upper)])
    return out


def write(dtype: type, date: str) -> None:
    """Write one typed file, including invalid-input cases."""
    w = gen.Writer(dtype)
    data = [row for problem in PROBLEMS for row in rows(problem, w)]
    for variant, error in (("empty", "x"), ("lower_length", "lower"),
        ("upper_length", "upper"), ("lower_nan", "lower"), ("upper_inf", "upper"),
        ("reversed", "lower"), ("outside", "x"), ("x_nan", "x"),
        ("short_work", "work"), ("options", "xtol_abs"),
        ("nonfinite", "NonFiniteValue"), ("limit", "IterationLimit")):
        lo, hi, start = [-4]*3, [4]*3, [0]*3
        if variant == "empty":
            lo, hi, start = [], [], []
        if variant == "lower_length":
            lo.pop()
        if variant == "upper_length":
            hi.append(4)
        for case, values, value in (("lower_nan", lo, np.nan), ("upper_inf", hi, np.inf),
            ("reversed", lo, 5), ("outside", start, 5), ("x_nan", start, np.nan)):
            if variant == case:
                values[0] = value
        key = gen.key("nelder_mead_bounded", "sphere3", variant, x0=gen.ltext(start),
            xtol=-1 if variant == "options" else "-", ftol=0)
        kind = error if error in {"NonFiniteValue", "IterationLimit"} else f"InvalidInput:{error}"
        w.error_row(key, kind)
        data.append([*w.rows.pop(), gen.ltext(lo), gen.ltext(hi)])
    suffix = "" if dtype is np.float64 else "_f32"
    path = ROOT / "tests" / "data" / f"nm_bounded{suffix}.tsv"
    path.parent.mkdir(exist_ok=True)
    header = [(f"# generator: tools/oracle/gen_nm_bounded.py 1.0; "
        f"python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
        "# precision: 70 digits; O: closed-form box minimizer; X: scipy bounded Nelder-Mead",
        "# bound: cases.tsv minimizer scale; k is power-of-two >= 4 mirror errors, at least 2",
        "# P: evaluations equal the numpy mirror exactly; all evaluated points clipped to box",
        "\t".join([*gen.COLUMNS, "lower", "upper"])]
    path.write_text("\n".join([*header, *("\t".join(r) for r in data)]) + "\n")


def main() -> None:
    """Generate both precisions with an explicit reproducibility date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        for dtype in (np.float64, np.float32):
            write(dtype, args.date)


if __name__ == "__main__":
    main()
