"""Generate Cholesky extras using 60-digit methods and independent S/X checks."""
import argparse
import importlib
import math
import pathlib
import sys
from collections.abc import Callable, Iterable
from typing import Protocol, Self, TypeVar

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")


class Matrix(Protocol):
    """Mutable matrix operations shared by mpmath and numpy arrays."""

    def copy(self) -> Self:
        """Return an independent matrix with the same scalar arithmetic."""
        ...

    def __len__(self) -> int:
        """Return the number of rows."""
        ...

    def __getitem__(self, key: int | tuple[int, int], /) -> float:
        """Read a real scalar by vector or matrix index."""
        ...

    def __setitem__(self, key: int | tuple[int, int], value: float, /) -> None:
        """Write a real scalar by vector or matrix index."""
        ...


M = TypeVar("M", bound=Matrix)


def text(values: Iterable) -> str:
    """Serialize real values without losing binary precision."""
    return ",".join(repr(float(v)) for v in values)


def update(factor: M, v: Matrix, cast: Callable, hypot: Callable) -> M:
    """Mirror the stated recurrence in the selected arithmetic."""
    factor, v = factor.copy(), v.copy()
    for k in range(len(v)):
        r = hypot(factor[k, k], v[k])
        c, s = cast(r / factor[k, k]), cast(v[k] / factor[k, k])
        factor[k, k] = r
        for i in range(k + 1, len(v)):
            factor[i, k] = cast(cast(factor[i, k] + cast(s * v[i])) / c)
            v[i] = cast(cast(c * v[i]) - cast(s * factor[i, k]))
    return factor


def generate(dtype: type, date: str) -> None:
    """Write seven SPD cases, three operations each, and invalid-input cases."""
    eps, rng = float(np.finfo(dtype).eps), np.random.default_rng(317)
    rows = [(f"# gen_cholesky_extras.py 1.0; {date}; Python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            "60 digits; |got-o| <= k eps scale; scale=max(1,max|o|); "
            "k=power-of-two >= max(16 n,4 mirror-error/(eps scale)); X bound=1e-8 cond(A)."),
            "function\tcase\tinput\to\tx\tk\tscale"]
    for case, n in enumerate((1, 3, 5, 2, 4, 2, 5)):
        b = rng.normal(size=(n, n))
        a = (np.array([[1 / (i + j + 1) for j in range(n)] for i in range(n)])
             if case < 3 else b @ b.T + np.eye(n))
        if case > 4:
            a = np.diag(np.geomspace(1e-4, 1, n))
        factor = np.linalg.cholesky(a.astype(dtype).astype(float)).astype(dtype)
        v = rng.uniform(-1, 1, n).astype(dtype)
        lm, vm = mp.matrix(factor.astype(float).tolist()), mp.matrix(v.astype(float).tolist())
        am = lm * lm.T
        inv = mp.matrix([list(mp.lu_solve(lm.T, mp.lu_solve(lm, mp.eye(n)[:, j])))
                         for j in range(n)]).T
        upd = update(lm, vm, mp.mpf, mp.hypot)
        logdet = 2 * sum(mp.log(lm[i, i]) for i in range(n))
        assert max(mp.norm(inv * am - mp.eye(n)), mp.norm(upd * upd.T - am - vm * vm.T),
                   abs(logdet - mp.log(mp.det(am)))) < mp.mpf("1e-50")
        af, vf = np.array(am.tolist(), float), v.astype(float)
        cross = ([np.linalg.slogdet(af)[1]], np.linalg.inv(af).flatten(),
                 np.linalg.cholesky(af + np.outer(vf, vf)).flatten())
        mirror = ([dtype(2) * sum(map(dtype, map(math.log, factor.diagonal())), dtype(0))],
                  np.linalg.inv(factor.astype(float) @ factor.astype(float).T).flatten(),
                  update(factor, v, dtype,
                         lambda x, y: dtype(math.hypot(float(x), float(y)))).flatten())
        for op, oracle, x, m in zip(("logdet", "inverse", "rank1_update"),
                                   ([logdet], list(inv), list(upd)), cross, mirror, strict=True):
            o = np.array([float(q) for q in oracle])
            scale = max(1.0, float(np.max(np.abs(o))))
            assert np.max(np.abs(x - o)) <= 1e-8 * np.linalg.cond(af) * scale
            ratio = float(np.max(np.abs(np.array(m) - o))) / (eps * scale)
            k = 2 ** math.ceil(math.log2(max(16 * n, 4 * ratio)))
            rows.append(f"cholesky_{op}\t{case}\t{n};{text(factor.flatten())};{text(v)}\t"
                        f"{text(o)}\t{text(x)}\t{k}\t{scale!r}")
    cases = [("n", 0, [1], "n"), ("overflow", sys.maxsize * 2 + 1, [1], "l"),
             ("l", 2, [1], "l"), ("pivot_zero", 1, [0], "l"),
             ("pivot_negative", 1, [-1], "l"), ("pivot_nan", 1, [math.nan], "l")]
    rows.extend(f"error\t{case}\t{n};{text(values)};1.0;1\t{want}\tall\t0\t0"
                for case, n, values, want in cases)
    for case, values, vector, length, want, ops in (
        ("out", [1, 0, 0, 1], [1, 1], 1, "out", "inverse"),
        ("v", [1, 0, 0, 1], [1], 4, "v", "update"),
        ("v_nan", [1], [math.nan], 1, "v", "update"),
        ("v_inf", [1], [math.inf], 1, "v", "update"),
    ):
        n = math.isqrt(len(values))
        rows.append(f"error\t{case}\t{n};{text(values)};{text(vector)};{length}"
                    f"\t{want}\t{ops}\t0\t0")
    dest = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
    dest = dest / f"cholesky_extras{'_f32' if dtype == np.float32 else ''}.tsv"
    dest.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for dt in (np.float64, np.float32):
            generate(dt, parser.parse_args().date)
