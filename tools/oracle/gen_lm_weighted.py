"""Generate independent weighted LM references; call packages for values only."""
from __future__ import annotations

import argparse
import csv
import importlib
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
least_squares = importlib.import_module("scipy.optimize").least_squares

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
gen = importlib.import_module("gen_fixtures")
Num, Opts, levenberg_marquardt = fo.Num, mi.Opts, mi.levenberg_marquardt

# Num exposes object-valued operations for both numeric backends.
Scalar = np.float32 | np.float64 | mp.mpf
Precision = type[np.float32] | type[np.float64]

COLUMNS = ["function", "problem", "variant", "a", "b", "x0", "xtol", "ftol", "max_evals",
           "extra", "index", "error", "o", "o_dec", "unit", "scale", "k", "x", "evals", "weights"]
STARTS = {"line": [0., 0.], "decay": [1., -.25], "gaussian": [1., .75]}
WEIGHTS = ([1., 2., 1., 4., 2., 1.], [0., 1., 4., 1., 2., 3.])


def model(name: str, x: list[Scalar], t: Scalar, num: object) -> Scalar:
    """Evaluate the line, decay, or fixed-width Gaussian model."""
    arithmetic = cast("Any", num)
    if name == "line":
        return x[0] + x[1] * t
    if name == "decay":
        return x[0] * arithmetic.exp(x[1] * t)
    d = t - x[1]
    return x[0] * arithmetic.exp(-d * d)


def callbacks(name: str, num: object, weights: list[float]) -> tuple:
    """Return scaled residual and analytic Jacobian callbacks."""
    arithmetic = cast("Any", num)
    truth = ([arithmetic.c(1.), arithmetic.c(2.)] if name == "line"
             else [arithmetic.c(2.), arithmetic.c(-.5)])
    if name == "gaussian":
        truth = [arithmetic.c(2.), arithmetic.c(1.)]
    times = [arithmetic.c(i / 2) for i in range(6)]
    obs = [model(name, truth, t, num) + arithmetic.c((i % 3 - 1) / 16)
           for i, t in enumerate(times)]
    scales = [arithmetic.sqrt(arithmetic.c(w)) for w in weights]

    def residual(x: list) -> list:
        return [s * (model(name, x, t, num) - y)
                for t, y, s in zip(times, obs, scales, strict=True)]

    def jacobian(x: list) -> list:
        rows = []
        for t, s in zip(times, scales, strict=True):
            if name == "line":
                row = [arithmetic.c(1.), t]
            elif name == "decay":
                e = arithmetic.exp(x[1] * t)
                row = [e, x[0] * t * e]
            else:
                d = t - x[1]
                e = arithmetic.exp(-d * d)
                row = [e, arithmetic.c(2.) * x[0] * d * e]
            rows.extend(v * s for v in row)
        return rows
    return residual, jacobian


def rows(name: str, dtype: Precision, weights: list[float]) -> list[dict]:
    """Solve the normal equations and produce mirror-bounded reference rows."""
    res, jac = callbacks(name, Num(None, dtype), weights)

    def cost(a: Scalar, b: Scalar) -> Scalar:
        return sum(v * v for v in res([a, b])) / 2

    def normal(a: Scalar, b: Scalar) -> tuple:
        r, j = res([a, b]), jac([a, b])
        return tuple(sum(j[2 * k + i] * r[k] for k in range(6)) for i in range(2))

    root = mp.findroot(normal, STARTS[name], tol=mp.mpf("1e-65"))
    hess = mp.matrix([[mp.diff(cost, tuple(root), (2 - i - j, i + j))
                       for j in range(2)] for i in range(2)])
    lo, hi = fo.eig_range(hess)
    optimum = cost(*root)
    tol = 1e-10 if dtype is np.float64 else 1e-4
    eps = float(np.finfo(dtype).eps)
    res, jac = callbacks(name, Num(dtype), weights)
    fit = levenberg_marquardt(res, jac, [dtype(v) for v in STARTS[name]],
                             Opts(tol, tol, 0., 0., 0., 10000, 100000), Num(dtype))
    xr, _ = callbacks(name, Num(np.float64, dtype), weights)
    # All input constants are binary fractions shared by both precisions.
    sp = least_squares(xr, STARTS[name], method="lm", xtol=1e-13, ftol=1e-13, gtol=1e-13)
    scales = [tol * (1 + abs(float(v))) + 4 * eps * abs(float(v))
              + math.sqrt(8 * eps * abs(float(optimum)) / lo) for v in root]
    scales.append(hi * max(scales) ** 2 + 4 * eps * abs(float(optimum)))
    out = []
    values = zip([*root, optimum], [*fit.x, fit.value], scales, strict=True)
    for i, (oracle, actual, scale) in enumerate(values):
        error = abs(float(actual) - float(oracle)) / scale
        k = max(2., gen.pow2ceil(max(1., 4 * error)))
        row: dict[str, str | float | int] = dict.fromkeys(COLUMNS, "-")
        row.update(function="levenberg_marquardt_weighted", problem=name,
                   variant="x" if i < 2 else "f", x0=",".join(map(str, STARTS[name])),
                   xtol=tol, ftol=0, extra=6, index=i, o=float(oracle), o_dec=mp.nstr(oracle, 30),
                   unit="abs", scale=scale, k=k, x=sp.x[i] if i < 2 else sp.cost,
                   evals=fit.evaluations, weights=",".join(map(str, weights)))
        out.append(row)
    out.append(out[0] | {"variant": "evaluations", "o": fit.evaluations,
                         "o_dec": fit.evaluations, "scale": 0, "k": 2, "x": "-"})
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(70):
        for dtype in (np.float64, np.float32):
            data = [r for name in STARTS for w in WEIGHTS for r in rows(name, dtype, w)]
            for weights in ("1", "1,1,1,1,1,-1", "1,1,1,1,1,nan", "1,1,1,1,1,inf"):
                data.append(data[0] | {"variant": "bad_weights", "weights": weights,
                                       "error": "InvalidInput:weights"})
            path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
            path.mkdir(exist_ok=True)
            suffix = "_f32" if dtype is np.float32 else ""
            output = path / f"lm_weighted{suffix}.tsv"
            with output.open("w", encoding="utf-8", newline="") as stream:
                stream.write("# generator: tools/oracle/gen_lm_weighted.py 1.0; "
                             f"python {platform.python_version()}; "
                             f"mpmath {mp.__version__}; numpy {np.__version__}; "
                             f"scipy {scipy.__version__}; date {date}\n")
                stream.write("# O: weighted normal equations, mpmath 70 digits; "
                             "X: scipy least_squares lm.\n"
                             "# Bound: |y-o| <= k*scale, unit abs; x scale = xtol*(1+|o|)+4*eps*|o|"
                             "+sqrt(8*eps*|F*|/lmin); f scale = lmax*max(x scale)^2+4*eps*|F*|.\n"
                             "# k: power of two >= 4*mirror error/scale, at least 2; "
                             "mirror uses numpy.\n"
                             "# X check: |y-x| <= k*scale+|x-o|; "
                             "evaluation count <= max(2*evals,evals+30).\n")
                writer = csv.DictWriter(stream, COLUMNS, delimiter="\t")
                writer.writeheader()
                writer.writerows(data)
