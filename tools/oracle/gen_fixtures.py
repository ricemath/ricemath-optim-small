"""Write tests/fixtures/cases.tsv, cases_f32.tsv and MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):
    nice -n 10 python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import sys
import warnings

import mpmath as mp
import numpy as np
import scipy
from scipy import optimize

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
Num, Opts, OptError = fo.Num, mi.Opts, mi.OptError

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "problem", "variant", "a", "b", "x0", "xtol", "ftol", "max_evals", "extra",
           "index", "error", "o", "o_dec", "unit", "scale", "k", "x", "evals"]
OS_REL = mp.mpf(10) ** -40


def pow2ceil(v: float) -> float:
    """Return the smallest power of two at least v (v > 0)."""
    return 2.0 ** math.ceil(math.log2(v))


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def ltext(vals: list) -> str:
    """Return a comma list of float64 texts."""
    return ",".join(text(float(v)) for v in vals)


class Writer:
    """Collects the rows of one file and the measurements of its header."""

    def __init__(self, dtype: type) -> None:
        """Start an empty file for the type."""
        self.dtype = dtype
        self.m = Num(dtype)
        self.o = Num(None, dtype)
        self.eps = float(np.finfo(dtype).eps)
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.ks: dict[str, float] = {}
        self.os_diff = mp.mpf(0)
        self.os_rows = 0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Round an input to the type (exact as float64)."""
        return float(self.dtype(v))

    def t(self, v: float) -> object:
        """Return v rounded to the type, as a numpy scalar of the type."""
        return self.dtype(v)

    def note_s(self, o: object, s: object) -> None:
        """Record the agreement of routes O and S; stop when they differ."""
        d = abs(o - s) / max(abs(o), mp.mpf(1))
        if d > OS_REL:
            msg = f"routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.os_diff = max(self.os_diff, d)
        self.os_rows += 1

    def add(self, key: dict, o: object, unit: str, scale: float, mirror: float,
            **point: float | None) -> None:
        """Add a value row; k from the mirror error. `point` may hold `x` and `evals`."""
        x = point.get("x")
        evals = point.get("evals")
        of = float(o)
        err = abs(float(mirror) - of)
        if not math.isfinite(err) or scale <= 0:
            msg = f"mirror or scale not finite: {key} {mirror} {scale}"
            raise SystemExit(msg)
        floor = 16.0 if unit == "eps" else 2.0
        u = self.eps if unit == "eps" else 1.0
        ratio = err / (u * scale)
        k = max(floor, pow2ceil(4.0 * ratio)) if ratio > 0 else floor
        name = key["function"]
        self.worst[name] = max(self.worst.get(name, 0.0), ratio)
        self.ks[name] = max(self.ks.get(name, 0.0), k)
        xs = "-"
        if x is not None:
            if math.isfinite(x):
                xs = text(x)
            else:
                self.x_dropped += 1
        self.row(key, {"o": text(of),
                       "o_dec": mp.nstr(o, 30, min_fixed=-mp.inf, max_fixed=mp.inf),
                       "unit": unit, "scale": text(scale), "k": text(k), "x": xs,
                       "evals": "-" if evals is None else str(int(evals))})

    def error_row(self, key: dict, error: str) -> None:
        """Add a row that must give an error."""
        k = dict(key)
        k["error"] = error
        self.row(k, {"o": "nan", "o_dec": "-", "unit": "-", "scale": "-", "k": "nan",
                     "x": "-", "evals": "-"})

    def row(self, key: dict, vals: dict[str, object]) -> None:
        """Append one row in the column order; `vals` holds the non-key columns."""
        out = []
        for c in COLUMNS:
            v = vals.get(c, key.get(c, "-"))
            out.append(str(v))
        self.rows.append(out)


def key(function: str, problem: str, variant: str = "-", **kw: object) -> dict:
    """Return the key columns of a row."""
    d = {"function": function, "problem": problem, "variant": variant}
    d.update({k: str(v) for k, v in kw.items()})
    d.setdefault("error", "-")
    d.setdefault("index", "0")
    return d


# ---------------------------------------------------------------------------------------------


def gen_problems(w: Writer) -> None:
    """Rows `problem`: the test problems at points (the Rust mirror of formulas.py)."""
    pts1 = {"parabola": [0.5, 3.7], "cosine": [2.5], "exp_lin": [0.25, -0.75], "recip": [0.4, 7.0],
            "offset": [0.9], "far": [1003.5], "edge": [2.5]}
    for name, ps in pts1.items():
        for p in ps:
            xr = w.r(p)
            o = fo.f1(name, mp.mpf(xr), w.o)
            mir = fo.f1(name, w.t(xr), w.m)
            scale = float(abs(o) + abs(mp.diff(lambda u, nm=name: fo.f1(nm, u, w.o), xr)) * abs(xr))
            w.add(key("problem", name, "f", x0=text(xr), index=0), o, "eps", scale, mir)
    for name, (x0, _) in fo.PN.items():
        for pt in (x0, [v + 0.3 for v in x0]):
            xr = [w.r(v) for v in pt]
            o = fo.fn(name, [mp.mpf(v) for v in xr], w.o)
            mir = fo.fn(name, [w.t(v) for v in xr], w.m)
            g = fo.grad_mp(name, [mp.mpf(v) for v in xr], w.o)
            scale = float(abs(o) + sum(abs(gi * v) for gi, v in zip(g, xr, strict=True)) + 1)
            w.add(key("problem", name, "f", x0=ltext(xr), index=0), o, "eps", scale, mir)
    for name, (_, x0, _) in fo.PLS.items():
        xr = [w.r(v + 0.2) for v in x0]
        xo = [mp.mpf(v) for v in xr]
        rr, jj = fo.residual(name, xo, w.o), fo.jacobian(name, xo, w.o)
        rm = fo.residual(name, [w.t(v) for v in xr], w.m)
        jm = fo.jacobian(name, [w.t(v) for v in xr], w.m)
        for k, (o, mv) in enumerate(zip(rr, rm, strict=True)):
            w.add(key("problem", name, "r", x0=ltext(xr), index=k), o, "eps",
                  float(abs(o) + 10 * (1 + abs(o))), mv)
        for k, (o, mv) in enumerate(zip(jj, jm, strict=True)):
            w.add(key("problem", name, "j", x0=ltext(xr), index=k), o, "eps",
                  float(abs(o) + 10 * (1 + abs(o))), mv)


# ---------------------------------------------------------------------------------------------


def scales(w: Writer, xs: list, ref: tuple, tols: tuple[float, float],
           slope: object = None) -> tuple:
    """Return the x scales and the f scale of a minimizer row (rules in the file header).

    `ref` is (fstar, lam) and `tols` is (xtol, ftol).
    """
    fstar, lam = ref
    xtol, ftol = tols
    eps = w.eps
    lmin, lmax = (float(lam[0]), float(lam[1])) if lam else (0.0, 0.0)
    fa = float(abs(fstar))
    out = []
    for v in xs:
        s = xtol * (1 + abs(float(v))) + 4 * eps * abs(float(v))
        if slope is None:
            s += math.sqrt(2 * ftol * (1 + fa) / lmin) + math.sqrt(8 * eps * fa / lmin)
        out.append(s)
    smax = max(out)
    sf = (float(abs(slope)) * smax if slope is not None else lmax * smax * smax) + 4 * eps * fa
    return out, max(sf, 1e-300)


def opts(xtol: float, ftol: float, max_evals: int | None) -> Opts:
    """Return the options of a row (abs = rel for each tolerance)."""
    return Opts(xtol, xtol, ftol, ftol, 0.0, 10_000, max_evals or 100_000)


def gen_scalar(w: Writer, function: str) -> None:
    """Rows of golden and brent_min."""
    method = mi.golden if function == "golden" else mi.brent_min
    xtols = [1e-8, 1e-5, 1e-12] if w.dtype is np.float64 else [1e-3, 1e-5]
    for name, (a, b, _) in fo.P1.items():
        ar, br = w.r(a), w.r(b)
        xo = fo.min1_o(name, w.o)
        w.note_s(xo, fo.min1_s(name, w.o))
        fstar = fo.f1(name, xo, w.o)
        lam = None
        slope = None
        if name == "edge":
            slope = mp.diff(lambda u, nm=name: fo.f1(nm, u, w.o), xo)
        else:
            d2 = mp.diff(lambda u, nm=name: fo.f1(nm, u, w.o), xo, 2)
            lam = (d2, d2)
        for xtol in xtols:
            o = opts(xtol, 0.0, None)
            res = method(lambda v, nm=name: fo.f1(nm, v, w.m), w.t(ar), w.t(br), o, w.m)
            sx, sf = scales(w, [xo], (fstar, lam), (xtol, 0.0), slope)
            x = None
            if w.dtype is np.float64:
                with warnings.catch_warnings():
                    warnings.simplefilter("ignore")
                    sp = optimize.minimize_scalar(lambda v, nm=name: float(fo.f1(nm, v, Num(
                        np.float64))), bounds=(ar, br), method="bounded",
                        options={"xatol": xtol * (1 + abs(float(xo)))})
                x = float(sp.x) if sp.success else math.nan
            kw = {"a": text(ar), "b": text(br), "xtol": text(xtol)}
            w.add(key(function, name, **kw, index=0), xo, "abs", sx[0], res.x,
                  x=x, evals=res.evaluations)
            fx = None if x is None else (float(fo.f1(name, x, Num(np.float64))) if
                                        math.isfinite(x) else math.nan)
            w.add(key(function, name, **kw, index=1), fstar, "abs", sf, res.value,
                  x=fx, evals=res.evaluations)
    base = {"a": "0.0", "b": "5.0", "xtol": "1e-06"}
    for variant, kw, err in [
        ("nan_a", {"a": "nan"}, "InvalidInput:a"),
        ("inf_b", {"b": "inf"}, "InvalidInput:b"),
        ("equal_ends", {"b": "0.0"}, "InvalidInput:b"),
        ("bad_xtol", {"xtol": "-1.0"}, "InvalidInput:xtol_abs"),
        ("zero_evals", {"max_evals": "0"}, "InvalidInput:max_evals"),
        ("few_evals", {"max_evals": "5"}, "IterationLimit"),
    ]:
        w.error_row(key(function, "parabola", variant, **{**base, **kw}), err)
    w.error_row(key(function, "nan_fn", "-", **base), "NonFiniteValue")


def gen_bracket(w: Writer) -> None:
    """Rows of bracket_min: the method in exact arithmetic (route O), the mirror, route S."""
    for name, starts in fo.BRACKET_STARTS.items():
        for a, b in starts:
            ar, br = w.r(a), w.r(b)
            o_opts = opts(1e-8, 0.0, None)
            ores, oev = mi.bracket_min(lambda v, nm=name: fo.f1(nm, v, w.o), mp.mpf(ar),
                                       mp.mpf(br), o_opts, w.o)
            mres, mev = mi.bracket_min(lambda v, nm=name: fo.f1(nm, v, w.m), w.t(ar), w.t(br),
                                       o_opts, w.m)
            if oev != mev:
                msg = f"bracket {name}: exact and float runs differ in length"
                raise SystemExit(msg)
            # route S: the bracket property in mpmath (fb <= fa, fb <= fc, b between a and c)
            fa, fb, fc = (fo.f1(name, v, w.o) for v in ores[:3])
            if not (fb <= fa and fb <= fc and (ores[0] - ores[1]) * (ores[2] - ores[1]) < 0):
                msg = f"bracket {name}: not a bracket"
                raise SystemExit(msg)
            w.os_rows += 1
            mag = max(abs(v) for v in ores[:3])
            for i, (o, mv) in enumerate(zip(ores, mres, strict=True)):
                if i < 3:
                    scale = float(abs(o) + 4 * mag)
                else:
                    xv = ores[i - 3]
                    d = mp.diff(lambda u, nm=name: fo.f1(nm, u, w.o), xv)
                    scale = float(abs(o) + 4 * abs(d) * mag)
                w.add(key("bracket_min", name, a=text(ar), b=text(br), index=i), o, "eps",
                      scale, mv, evals=mev)
    w.error_row(key("bracket_min", "parabola", "nan_a", a="nan", b="1.0"), "InvalidInput:a")
    w.error_row(key("bracket_min", "parabola", "equal_ends", a="1.0", b="1.0"), "InvalidInput:b")
    w.error_row(key("bracket_min", "nan_fn", "-", a="0.0", b="1.0"), "NonFiniteValue")
    w.error_row(key("bracket_min", "edge", "few_evals", a="3.0", b="2.0", max_evals="10"),
                "IterationLimit")


def nd_tols(w: Writer) -> list:
    """Return the (xtol, ftol) pairs of the n-D minimizer rows of the type."""
    if w.dtype is np.float64:
        return [(1e-8, 1e-12), (1e-5, 1e-9)]
    return [(1e-3, 1e-6)]


def gen_nd(w: Writer, function: str) -> None:
    """Rows of nelder_mead and powell."""
    method = mi.nelder_mead if function == "nelder_mead" else mi.powell
    for name, (x0, xs) in fo.PN.items():
        xr = [w.r(v) for v in x0]
        xo = [w.o.c(float(v)) for v in xs]
        s = fo.minn_s(name, [v + mp.mpf("1e-3") for v in xo], w.o)
        for a, b in zip(xo, s, strict=True):
            w.note_s(a, b)
        fstar = fo.fn(name, xo, w.o)
        lam = fo.eig_range(fo.hessian(lambda v, nm=name: fo.fn(nm, v, w.o), xo))
        for xtol, ftol in nd_tols(w):
            o = opts(xtol, ftol, None)
            res = method(lambda v, nm=name: fo.fn(nm, v, w.m), [w.t(v) for v in xr], o, w.m)
            sx, sf = scales(w, xo, (fstar, lam), (xtol, ftol))
            xs_x = [None] * len(xr)
            fx = None
            if w.dtype is np.float64:
                sp = optimize.minimize(
                    lambda v, nm=name: float(fo.fn(nm, list(v), Num(np.float64))),
                    np.array(xr), method="Nelder-Mead" if function == "nelder_mead" else "Powell",
                    options={"xatol": xtol, "fatol": ftol, "maxfev": 100_000} if
                    function == "nelder_mead" else {"xtol": xtol, "ftol": ftol,
                                                    "maxfev": 100_000})
                ok = bool(sp.success)
                xs_x = [float(v) if ok else math.nan for v in sp.x]
                fx = float(sp.fun) if ok else math.nan
            kw = {"x0": ltext(xr), "xtol": text(xtol), "ftol": text(ftol)}
            for i, v in enumerate(xo):
                w.add(key(function, name, **kw, index=i), v, "abs", sx[i], res.x[i],
                      x=xs_x[i], evals=res.evaluations)
            w.add(key(function, name, **kw, index=len(xo)), fstar, "abs", sf, res.value,
                  x=fx, evals=res.evaluations)
    base = {"x0": "-1.2,1.0", "xtol": "1e-06", "ftol": "1e-09"}
    for variant, kw, err in [
        ("empty_x", {}, "InvalidInput:x"),
        ("nan_x", {"x0": "-1.2,nan"}, "InvalidInput:x"),
        ("bad_ftol", {"ftol": "-1.0"}, "InvalidInput:ftol_abs"),
        ("short_work", {}, "InvalidInput:work"),
        ("few_evals", {"max_evals": "12"}, "IterationLimit"),
    ]:
        w.error_row(key(function, "rosenbrock", variant, **{**base, **kw}), err)
    w.error_row(key(function, "nan_fn", "-", **base), "NonFiniteValue")


MATRICES = {
    "hilbert4": ([[1 / (i + j + 1) for j in range(4)] for i in range(4)], [1.0, 1.0, 1.0, 1.0]),
    "spd3": ([[4.0, 2.0, 0.4], [2.0, 5.0, 1.0], [0.4, 1.0, 3.0]], [1.0, 2.0, 3.0]),
    "kms5": ([[0.5 ** abs(i - j) for j in range(5)] for i in range(5)], [1.0, -1.0, 2.0, 0.5, 3.0]),
    "scalar1": ([[2.5]], [5.0]),
    "diag2": ([[1e-6, 0.0], [0.0, 1e6]], [1.0, 1.0]),
}


def gen_cholesky(w: Writer) -> None:
    """Rows of cholesky_solve (factor, then solve)."""
    for name, (a, b) in MATRICES.items():
        n = len(b)
        ar = [w.r(v) for row in a for v in row]
        br = [w.r(v) for v in b]
        am = mp.matrix([[mp.mpf(ar[i * n + j]) for j in range(n)] for i in range(n)])
        bm = mp.matrix([mp.mpf(v) for v in br])
        xo = mp.lu_solve(am, bm)
        xs = mp.inverse(am) * bm
        inv = mp.inverse(am)
        lw = mi.cholesky_factor([w.t(v) for v in ar], n, w.m)
        xm = mi.cholesky_solve(lw, n, [w.t(v) for v in br])
        xnp = np.linalg.solve(np.array(ar).reshape(n, n), np.array(br))
        extra = f"{n};{ltext(ar)};{ltext(br)}"
        for i in range(n):
            w.note_s(xo[i], xs[i])
            t = [mp.fsum(abs(am[r, c]) * abs(xo[c]) for c in range(n)) + abs(bm[r])
                 for r in range(n)]
            scale = float(mp.fsum(abs(inv[i, r]) * t[r] for r in range(n)))
            w.add(key("cholesky_solve", name, extra=extra, index=i), xo[i], "eps", scale, xm[i],
                  x=float(xnp[i]))
    w.error_row(key("cholesky_solve", "indefinite2", extra="2;1.0,2.0,2.0,1.0;1.0,1.0"),
                "NotPositiveDefinite")
    w.error_row(key("cholesky_solve", "spd3", "zero_n", extra="0;-;-"), "InvalidInput:n")
    w.error_row(key("cholesky_solve", "spd3", "short_a",
                    extra="3;4.0,2.0,0.4,2.0,5.0,1.0,0.4,1.0;1.0,2.0,3.0"), "InvalidInput:a")
    w.error_row(key("cholesky_solve", "spd3", "short_b",
                    extra="3;4.0,2.0,0.4,2.0,5.0,1.0,0.4,1.0,3.0;1.0,2.0"), "InvalidInput:b")


def gen_diff(w: Writer) -> None:
    """Rows of gradient_fd and jacobian_fd."""
    cb = w.eps ** (2.0 / 3.0)
    for name, (x0, _) in fo.PN.items():
        for pt in (x0, [v + 0.3 for v in x0]):
            xr = [w.r(v) for v in pt]
            xo = [mp.mpf(v) for v in xr]
            g = fo.grad_mp(name, xo, w.o)
            fv = abs(fo.fn(name, xo, w.o))
            gm = mi.gradient_fd(lambda v, nm=name: fo.fn(nm, v, w.m), [w.t(v) for v in xr], w.m)
            gx = [math.nan] * len(xr)
            if w.dtype is np.float64:
                gx = list(optimize.approx_fprime(np.array(xr), lambda v, nm=name: float(
                    fo.fn(nm, list(v), Num(np.float64)))))
            for i, (o, mv) in enumerate(zip(g, gm, strict=True)):
                scale = cb * float(1 + abs(o) + fv + abs(xo[i]) * abs(o))
                w.add(key("gradient_fd", name, x0=ltext(xr), index=i), o, "abs", scale, mv,
                      x=float(gx[i]) if w.dtype is np.float64 else None, evals=2 * len(xr))
    sq = math.sqrt(w.eps)
    for name, (_, x0, _) in fo.PLS.items():
        xr = [w.r(v) for v in x0]
        xo = [mp.mpf(v) for v in xr]
        jj = fo.jacobian(name, xo, w.o)
        rr = fo.residual(name, xo, w.o)
        xt = [w.t(v) for v in xr]
        jm = mi.jacobian_fd(lambda v, nm=name: fo.residual(nm, v, w.m), xt,
                            fo.residual(name, xt, w.m), w.m)
        n = len(xr)
        for i, (o, mv) in enumerate(zip(jj, jm, strict=True)):
            scale = sq * float(1 + abs(o) + abs(rr[i // n]) + abs(xo[i % n]) * abs(o))
            w.add(key("jacobian_fd", name, x0=ltext(xr), index=i), o, "abs", scale, mv, evals=n)
    w.error_row(key("gradient_fd", "rosenbrock", "empty_x", x0="1.0,1.0"), "InvalidInput:x")
    w.error_row(key("gradient_fd", "rosenbrock", "nan_x", x0="nan,1.0"), "InvalidInput:x")
    w.error_row(key("gradient_fd", "rosenbrock", "short_g", x0="1.0,1.0"), "InvalidInput:g")
    w.error_row(key("gradient_fd", "nan_fn", "-", x0="1.0,1.0"), "NonFiniteValue")
    w.error_row(key("jacobian_fd", "exp_fit", "empty_r0", x0="1.0,-0.1"), "InvalidInput:r0")
    w.error_row(key("jacobian_fd", "exp_fit", "short_jac", x0="1.0,-0.1"), "InvalidInput:jac")
    w.error_row(key("jacobian_fd", "exp_fit", "short_work", x0="1.0,-0.1"), "InvalidInput:work")
    w.error_row(key("jacobian_fd", "exp_fit", "overflow", x0="1.0,1000.0"), "NonFiniteValue")


def ls_solution(w: Writer, name: str, x0: list) -> list:
    """Return the minimizer of a least-squares problem (route O, checked against route S)."""
    closed = fo.PLS[name][2]
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        sp = optimize.least_squares(lambda v: [float(r) for r in fo.residual(
            name, list(v), Num(np.float64))], np.array(x0), method="lm", xtol=1e-15,
            ftol=1e-15, gtol=1e-15)
    start = [mp.mpf(float(v)) for v in sp.x]
    xo = [w.o.c(float(v)) for v in closed] if closed else fo.ls_o(name, start, w.o)
    s = fo.ls_s(name, [v * (1 + mp.mpf("1e-4")) for v in start], w.o)
    for a, b in zip(xo, s, strict=True):
        w.note_s(a, b)
    return xo


def gen_lm(w: Writer) -> None:
    """Rows of levenberg_marquardt, levenberg_marquardt_fd and covariance."""
    xtol = 1e-10 if w.dtype is np.float64 else 1e-4
    for name, (mm, x0, _) in fo.PLS.items():
        xr = [w.r(v) for v in x0]
        xo = ls_solution(w, name, x0)
        fstar = fo.cost(name, xo, w.o)
        lam = fo.eig_range(fo.hessian(lambda v, nm=name: fo.cost(nm, v, w.o), xo))
        sx, sf = scales(w, xo, (fstar, lam), (xtol, 0.0))
        xs_x = [None] * len(xr)
        if w.dtype is np.float64:
            sp = optimize.least_squares(lambda v, nm=name: [float(r) for r in fo.residual(
                nm, list(v), Num(np.float64))], np.array(xr), method="lm", xtol=xtol)
            xs_x = [float(v) if sp.success else math.nan for v in sp.x]
        for function in ("levenberg_marquardt", "levenberg_marquardt_fd"):
            jacf = None if function.endswith("_fd") else (
                lambda v, nm=name: fo.jacobian(nm, v, w.m))
            res = mi.levenberg_marquardt(lambda v, nm=name: fo.residual(nm, v, w.m), jacf,
                                         [w.t(v) for v in xr], opts(xtol, 0.0, None), w.m)
            kw = {"x0": ltext(xr), "xtol": text(xtol), "extra": str(mm)}
            for i, v in enumerate(xo):
                w.add(key(function, name, **kw, index=i), v, "abs", sx[i], res.x[i],
                      x=xs_x[i], evals=res.evaluations)
            w.add(key(function, name, **kw, index=len(xo)), fstar, "abs", sf, res.value,
                  evals=res.evaluations)
        if mm > len(xo):
            gen_cov(w, name, mm, xo)
    for function in ("levenberg_marquardt", "levenberg_marquardt_fd"):
        base = {"x0": "1.0,-0.1", "xtol": "1e-06", "extra": "8"}
        for variant, kw, err in [
            ("empty_x", {}, "InvalidInput:x"),
            ("small_m", {"extra": "1"}, "InvalidInput:m"),
            ("short_work", {}, "InvalidInput:work"),
            ("bad_xtol", {"xtol": "nan"}, "InvalidInput:xtol_abs"),
            ("overflow", {"x0": "1.0,1000.0"}, "NonFiniteValue"),
            ("few_evals", {"max_evals": "3"}, "IterationLimit"),
        ]:
            w.error_row(key(function, "exp_fit", variant, **{**base, **kw}), err)


def gen_cov(w: Writer, name: str, mm: int, xo: list) -> None:
    """Rows of covariance at the minimizer of a least-squares problem."""
    n = len(xo)
    xr = [w.r(float(v)) for v in xo]
    jr = [w.r(float(v)) for v in fo.jacobian(name, [mp.mpf(v) for v in xr], w.o)]
    cr = w.r(float(fo.cost(name, [mp.mpf(v) for v in xr], w.o)))
    jm = mp.matrix([[mp.mpf(jr[k * n + i]) for i in range(n)] for k in range(mm)])
    a = jm.T * jm
    inv = mp.inverse(a)
    s2 = 2 * mp.mpf(cr) / (mm - n)
    q, r = mp.qr(jm)
    rinv = mp.inverse(r[:n, :n])
    via_qr = rinv * rinv.T
    cm = mi.covariance([w.t(v) for v in jr], mm, n, w.t(cr), w.m)
    absprod = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            absprod[i, j] = mp.fsum(abs(inv[i, p]) * abs(a[p, q2]) * abs(inv[q2, j])
                                    for p in range(n) for q2 in range(n))
    extra = f"{mm};{n};{ltext(jr)};{text(cr)}"
    for i in range(n):
        for j in range(n):
            o = s2 * inv[i, j]
            w.note_s(o, s2 * via_qr[i, j])
            w.add(key("covariance", name, extra=extra, index=i * n + j), o, "eps",
                  float(s2 * absprod[i, j]), cm[i * n + j])
    del q


def gen_cov_errors(w: Writer) -> None:
    """Input error rows of covariance."""
    j = "1.0,2.0,3.0,4.0,5.0,7.0"
    w.error_row(key("covariance", "matrix", "equal_mn", extra="2;2;1.0,2.0,3.0,4.0;1.0"),
                "InvalidInput:m")
    w.error_row(key("covariance", "matrix", "short_jac", extra="3;2;1.0,2.0,3.0;1.0"),
                "InvalidInput:jac")
    w.error_row(key("covariance", "matrix", "bad_cost", extra=f"3;2;{j};-1.0"),
                "InvalidInput:cost")
    w.error_row(key("covariance", "matrix", "short_cov", extra=f"3;2;{j};1.0"),
                "InvalidInput:cov")
    w.error_row(key("covariance", "matrix", "short_work", extra=f"3;2;{j};1.0"),
                "InvalidInput:work")
    w.error_row(key("covariance", "matrix", "zero_column", extra="3;2;1.0,0.0,2.0,0.0,3.0,0.0;1.0"),
                "NotPositiveDefinite")


# ---------------------------------------------------------------------------------------------


def write_file(w: Writer, path: pathlib.Path, date: str) -> None:
    """Write one fixture file with its header."""
    name = "f64" if w.dtype is np.float64 else "f32"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(w.worst.items()))
    ks = ", ".join(f"{k} {v:g}" for k, v in sorted(w.ks.items()))
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         f"date {date}"),
        (f"# file: {name} values of every function of the plan; {len(w.rows)} rows; inputs and "
         f"the constants of the test problems rounded to {name}"),
        ("# columns: function problem variant a b x0 xtol ftol max_evals extra index ('-': none "
         "or the default). problem: a test problem of tools/oracle/formulas.py and "
         "tests/common/problems.rs, or a matrix name. variant: f, r or j (rows of the function "
         "problem), the input error case, or '-'. a, b: the interval or the two start points. "
         "x0: the start point (comma list). xtol, ftol: the options (xtol_abs = xtol_rel = xtol, "
         "ftol_abs = ftol_rel = ftol). extra: 'n;a row by row;b' (cholesky_solve), m (the "
         "least-squares functions), 'm;n;jac row by row;cost' (covariance). index: the "
         "component of the result (x components, then the value; bracket_min: a b c fa fb fc)."),
        ("# error: '-' or the Error variant the function must return (InvalidInput:<name>, "
         "NonFiniteValue, IterationLimit, NotPositiveDefinite). o: the oracle value as the "
         f"nearest float64; o_dec: 30 digits; route O: mpmath {mp.__version__} at {fo.DPS} "
         "digits (the closed-form or root-found minimizer and its value; the exact gradient and "
         "Jacobian; the exact solve; bracket_min: the method in exact arithmetic)"),
        ("# check: |y - o| <= k * u * scale, u = eps of the type (unit eps) or 1 (unit abs). "
         "Minimizer x scale: xtol (1 + |o|) + 4 eps |o| + sqrt(2 ftol (1 + |f*|) / lmin) + "
         "sqrt(8 eps |f*| / lmin) (lmin, lmax: the extreme eigenvalues of the Hessian at the "
         "minimizer; edge: slope |f'| and no root terms); value scale: lmax s^2 + 4 eps |f*| "
         "(edge: |f'| s + 4 eps |f*|), s the largest x scale. gradient_fd: eps^(2/3) (1 + |o| + "
         "|f| + |x_i o|); jacobian_fd: sqrt(eps) (1 + |o| + |r_k| + |x_j o|); cholesky_solve: "
         "(|A^-1| (|A| |x| + |b|))_i; covariance: s^2 (|A^-1| |A| |A^-1|)_ij; problem and "
         "bracket_min rows: the rounding scale of the expression"),
        ("# k: the smallest power of two >= 4 * (error of the float mirror, "
         "tools/oracle/mirror.py, in units of u * scale), at least 16 (unit eps) or 2 (unit "
         "abs)"),
        ("# x (route X): scipy.optimize minimize_scalar bounded (golden, brent_min), minimize "
         "Nelder-Mead and Powell, least_squares lm, approx_fprime, numpy.linalg.solve, in "
         "float64; check |y - x| <= k * u * scale + |x - o|; '-': none or dropped"),
        ("# evals (route P): the function evaluations of the mirror run; a result may count at "
         "most max(2 evals, evals + 30)"),
        (f"# largest relative difference of routes O and S: {float(w.os_diff):.2e} over "
         f"{w.os_rows} values"),
        (f"# largest error of the float mirror per function (units of u * scale): {worst}"),
        f"# largest k per function: {ks}; x values dropped: {w.x_dropped}",
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in w.rows)]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Make both fixture files and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    args = p.parse_args()
    mp.mp.dps = fo.DPS
    np.seterr(all="ignore")
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    for dtype, fname in ((np.float64, "cases.tsv"), (np.float32, "cases_f32.tsv")):
        w = Writer(dtype)
        gen_problems(w)
        gen_scalar(w, "golden")
        gen_scalar(w, "brent_min")
        gen_bracket(w)
        gen_nd(w, "nelder_mead")
        gen_nd(w, "powell")
        gen_cholesky(w)
        gen_diff(w)
        gen_lm(w)
        gen_cov_errors(w)
        path = FIX / fname
        write_file(w, path, args.date)
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest}  {len(w.rows)}  tests/fixtures/{fname}")
        print(f"{fname}: {len(w.rows)} rows; worst {w.worst}; k {w.ks}")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest}  0  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
