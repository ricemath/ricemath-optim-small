"""Generate Cholesky extras using 60-digit methods and independent S/X checks."""
import argparse
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy


def text(values):
    """Serialize real values without losing binary precision."""
    return ",".join(repr(float(v)) for v in values)


def update(l, v, cast, hypot):
    """Mirror the stated recurrence in the selected arithmetic."""
    l, v = l.copy(), v.copy()
    for k in range(len(v)):
        r = hypot(l[k, k], v[k])
        c, s = cast(r / l[k, k]), cast(v[k] / l[k, k])
        l[k, k] = r
        for i in range(k + 1, len(v)):
            l[i, k] = cast(cast(l[i, k] + cast(s * v[i])) / c)
            v[i] = cast(cast(c * v[i]) - cast(s * l[i, k]))
    return l


def generate(dtype, date):
    """Write eight SPD cases, three operations each, and invalid-input cases."""
    eps, rng = float(np.finfo(dtype).eps), np.random.default_rng(317)
    rows = [f"# gen_cholesky_extras.py 1.0; {date}; Python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            "60 digits; |got-o| <= k eps scale; scale=max(1,max|o|); "
            "k=power-of-two >= max(16 n,4 mirror-error/(eps scale)); X bound=1e-8 cond(A).",
            "function\tcase\tinput\to\tx\tk\tscale"]
    for case, n in enumerate((1, 3, 5, 2, 4, 5, 2, 5)):
        b = rng.normal(size=(n, n))
        a = (np.array([[1 / (i + j + 1) for j in range(n)] for i in range(n)])
             if case < 3 else b @ b.T + np.eye(n))
        if case > 5:
            a = np.diag(np.geomspace(1e-4, 1, n))
        l = np.linalg.cholesky(a.astype(dtype).astype(float)).astype(dtype)
        v = rng.uniform(-1, 1, n).astype(dtype)
        lm, vm = mp.matrix(l.astype(float).tolist()), mp.matrix(v.astype(float).tolist())
        am = lm * lm.T
        inv = mp.matrix(n)
        for j in range(n):
            rhs = mp.eye(n)[:, j]
            inv[:, j] = mp.lu_solve(lm.T, mp.lu_solve(lm, rhs))
        upd = update(lm, vm, mp.mpf, mp.hypot)
        logdet = 2 * sum(mp.log(lm[i, i]) for i in range(n))
        assert mp.norm(inv * am - mp.eye(n)) < mp.mpf("1e-50")
        assert mp.norm(upd * upd.T - am - vm * vm.T) < mp.mpf("1e-50")
        assert abs(logdet - mp.log(mp.det(am))) < mp.mpf("1e-50")
        af, vf = np.array(am.tolist(), float), v.astype(float)
        cross = ([np.linalg.slogdet(af)[1]], np.linalg.inv(af).flatten(),
                 np.linalg.cholesky(af + np.outer(vf, vf)).flatten())
        mirror = ([dtype(2) * sum((dtype(math.log(float(l[i, i]))) for i in range(n)), dtype(0))],
                  np.linalg.inv((l.astype(float) @ l.astype(float).T)).flatten(),
                  update(l, v, dtype, lambda x, y: dtype(math.hypot(float(x), float(y)))).flatten())
        for op, oracle, x, m in zip(("logdet", "inverse", "rank1_update"),
                                   ([logdet], list(inv), list(upd)), cross, mirror, strict=True):
            o = np.array([float(q) for q in oracle])
            scale = max(1.0, float(np.max(np.abs(o))))
            assert np.max(np.abs(x - o)) <= 1e-8 * np.linalg.cond(af) * scale
            ratio = float(np.max(np.abs(np.array(m) - o))) / (eps * scale)
            k = 2 ** math.ceil(math.log2(max(16 * n, 4 * ratio)))
            rows.append(f"cholesky_{op}\t{case}\t{n};{text(l.flatten())};{text(v)}\t"
                        f"{text(o)}\t{text(x)}\t{k}\t{scale!r}")
    rows.extend(f"error\t{case}\t0\t0\t0\t0\t0" for case in
                ("n", "overflow", "l", "pivot_zero", "pivot_negative", "pivot_nan", "out", "v", "v_nan", "v_inf"))
    suffix = "_f32" if dtype == np.float32 else ""
    dest = pathlib.Path(__file__).resolve().parents[2] / "tests/data" / f"cholesky_extras{suffix}.tsv"
    dest.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for dt in (np.float64, np.float32):
            generate(dt, parser.parse_args().date)
