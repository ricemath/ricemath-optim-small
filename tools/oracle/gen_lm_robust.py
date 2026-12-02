"""Generate robust LM roots, scipy cross-checks and independently mirrored bounds."""
from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from functools import partial

import numpy as np

mp, scipy = importlib.import_module("mpmath"), importlib.import_module("scipy")
least_squares = importlib.import_module("scipy.optimize").least_squares
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
gen, Num = importlib.import_module("gen_fixtures"), fo.Num
Scalar = np.float32 | np.float64 | mp.mpf
Precision = type[np.float32] | type[np.float64]
def terms(loss: str, z: Scalar, m: Num) -> tuple:
    """Return rho and its derivative without using the library under test."""
    one, two = m.c(1.), m.c(2.)
    if loss == "linear" or (loss == "huber" and z <= one):
        return z, one
    if loss == "soft_l1":
        s = m.sqrt(one + z)
        return two * (z / (s + one)), one / s
    if loss == "huber":
        return two * m.sqrt(z) - one, one / m.sqrt(z)
    if loss == "cauchy":
        return (mp.log1p(z) if m.mp else m.c(np.log1p(float(z)))), one / (one + z)
    return (mp.atan(z) if m.mp else m.c(np.arctan(float(z)))), one / (one + z * z)
def callbacks(name: str, outliers: int, m: Num) -> tuple:
    """Use existing problem definitions, subtracting two fixed contaminations."""
    def residual(x: list) -> list:
        r = fo.residual(name, x, m)
        if outliers:
            r[1], r[-2] = r[1] - m.c(2.), r[-2] + m.c(2.)
        return r
    return residual, partial(fo.jacobian, name, m=m)
def mirror(name: str, outliers: int, loss: str, scale: float, dtype: Precision) -> tuple:
    """IRLS over the existing numpy LM mirror, with a fresh weighted solve each pass."""
    m = Num(dtype)
    c, s = m.c, m.c(scale)
    tol = 1e-9 if dtype is np.float64 else 1e-4
    o = mi.Opts(tol, tol, tol, tol, 0., 10000, 100000)
    res, jac = callbacks(name, outliers, m)
    x = [c(v) for v in ([1., .5, .25] if name == "quad_fit" else fo.PLS[name][1])]
    value = sum((c(.5) * s * s * terms(loss, (r / s) * (r / s), m)[0]
                 for r in res(x)), c(0.))
    ev = 1
    for _ in range(o.max_iter):
        w = [m.sqrt(terms(loss, (r / s) * (r / s), m)[1]) for r in res(x)]
        fit = mi.levenberg_marquardt(
            lambda x, w=w: [r * v for r, v in zip(res(x), w, strict=True)],
            lambda x, w=w: [v * w[i // len(x)] for i, v in enumerate(jac(x))], x, o, m)
        next_cost = sum((c(.5) * s * s * terms(loss, (r / s) * (r / s), m)[0]
                         for r in res(fit.x)), c(0.))
        ev += fit.evaluations + 1
        change = max(abs(a - b) for a, b in zip(x, fit.x, strict=True))
        done = (loss == "linear" or (change <= c(tol) * (c(1.) + max(map(abs, fit.x)))
                and abs(next_cost - value) <= c(tol) * (c(1.) + abs(next_cost))))
        x, value = fit.x, next_cost
        if done:
            return x, value, ev
    msg = "IRLS mirror did not converge"
    raise ValueError(msg)
def rows(dtype: Precision) -> list:
    """Find 70-digit gradient roots near each mirror solution and bound every component."""
    result = []
    for name, outliers in (("exp_fit", 0), ("exp_fit", 2), ("quad_fit", 0),
                           ("quad_fit", 2), ("circle", 0)):
        for loss in ("linear", "soft_l1", "huber", "cauchy", "arctan"):
            for scale in (.1, 1.):
                x, value, ev = mirror(name, outliers, loss, scale, dtype)
                m = Num(None, dtype)
                res, jac = callbacks(name, outliers, m)
                s, n = m.c(scale), len(x)
                def gradient(*x: tuple, context: tuple = (res, jac, n, loss, s, m)) -> tuple:
                    res, jac, n, loss, s, m = context
                    r, j = res(list(x)), jac(list(x))
                    return tuple(sum(j[k*n+i] * v * terms(loss, (v/s)**2, m)[1]
                                     for k, v in enumerate(r)) for i in range(n))
                root = mp.findroot(gradient, [float(v) for v in x], tol=mp.mpf("1e-65"))
                optimum = sum(s*s*terms(loss, (r/s)**2, m)[0]/2 for r in res(list(root)))
                xr, _ = callbacks(name, outliers, Num(np.float64, dtype))
                cross = least_squares(xr, [float(v) for v in x], loss=loss, f_scale=float(s),
                                      xtol=1e-13, ftol=1e-13, gtol=1e-13)
                for i, (oracle, actual, check) in enumerate(zip(
                        [*root, optimum], [*x, value], [*cross.x, cross.cost], strict=True)):
                    bound = (1e-8 if dtype is np.float64 else 1e-3) * (1 + abs(float(oracle)))
                    ratio = 4 * abs(float(actual) - float(oracle)) / bound
                    k = max(2., gen.pow2ceil(max(1., ratio)))
                    result.append(["levenberg_marquardt_robust", loss, name, outliers, scale,
                                   i, float(oracle), k, bound, check, ev, "-"])
    result.extend(["levenberg_marquardt_robust", "huber", "exp_fit", 0, scale,
                   0, "nan", "nan", "nan", "nan", 0, "f_scale"]
                  for scale in (0., -1., float("nan"), float("inf")))
    return result
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        for dtype in (np.float64, np.float32):
            suffix = "_f32" if dtype is np.float32 else ""
            path = (pathlib.Path(__file__).resolve().parents[2]
                    / "tests/data" / f"lm_robust{suffix}.tsv")
            with path.open("w", encoding="utf-8", newline="") as stream:
                stream.write(f"# generator: gen_lm_robust.py 1.0; date {args.date}; precision 70\n"
                             f"# python {sys.version.split()[0]}; mpmath {mp.__version__}; "
                             f"numpy {np.__version__}; scipy {scipy.__version__}\n"
                             "# abs(actual-o) <= k*scale; "
                             "k=max(2,pow2ceil(4*mirror_error/scale)).\n")
                stream.write("function\tloss\tproblem\toutliers\tf_scale\ti\to\tk\tscale\tx\tevals\terror\n")
                stream.writelines("\t".join(map(str, row)) + "\n" for row in rows(dtype))
