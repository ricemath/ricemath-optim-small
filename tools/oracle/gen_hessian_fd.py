"""Generate Hessian reference data using independent mpmath and scipy routes."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy
from scipy.differentiate import hessian

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
ROOT = pathlib.Path(__file__).resolve().parents[2]
VERSION = "1.0"


def points(name: str) -> list[list[float]]:
    """Return four points, including a zero component, for each problem."""
    n = {"sphere3": 3, "ellipse4": 4}.get(name, 2)
    return [[0.0] * n, [1.0] * n, [-1.25, 0.75, 2.0, -0.5][:n], [2.5, -0.5, 1.5, 3.0][:n]]


def mirror(name: str, x: list, dtype: type) -> np.ndarray:
    """Evaluate the specified stencil with numpy arithmetic in the target type."""
    m = fo.Num(dtype)
    h0 = np.sqrt(np.sqrt(m.eps))
    hs = [(v + (h0 * abs(v) if v != 0 else h0)) - v for v in x]
    f0 = fo.fn(name, x, m)
    out = np.zeros((len(x), len(x)), dtype=dtype)

    def sample(i: int, j: int, si: int, sj: int) -> object:
        y = x.copy()
        y[i] = x[i] + dtype(si) * hs[i]
        y[j] = x[j] + dtype(sj) * hs[j]
        return fo.fn(name, y, m)

    for i, hi in enumerate(hs):
        out[i, i] = (sample(i, i, 1, 1) - dtype(2) * f0 + sample(i, i, -1, -1)) / (hi * hi)
        for j in range(i + 1, len(x)):
            out[i, j] = (
                sample(i, j, 1, 1)
                - sample(i, j, 1, -1)
                - sample(i, j, -1, 1)
                + sample(i, j, -1, -1)
            ) / (dtype(4) * hi * hs[j])
            out[j, i] = out[i, j]
    return out


def case_rows(name: str, point: list, dtype: type) -> list[str]:
    """Generate entry bounds from the mirror, checking the independent scipy Hessian."""
    x = [dtype(v) for v in point]
    xm = [mp.mpf(float(v)) for v in x]
    text = ",".join(repr(float(v)) for v in x)
    m = fo.Num(None, dtype)
    approx = mirror(name, x, dtype)
    cross = hessian(
        lambda v: fo.fn(name, list(v), fo.Num(np.float64)), np.asarray(x, dtype=np.float64)
    ).ddf
    rows = []
    for i in range(len(x)):
        for j in range(len(x)):
            orders = [int(k == i) + int(k == j) for k in range(len(x))]
            exact = float(mp.diff(lambda *v: fo.fn(name, list(v), m), xm, orders))
            scale = max(1.0, abs(float(fo.fn(name, xm, m)))) / max(1.0, abs(float(x[i] * x[j])))
            ratio = abs(float(approx[i, j]) - exact) / (
                math.sqrt(float(np.finfo(dtype).eps)) * scale
            )
            k = 2 ** math.ceil(math.log2(max(16.0, 4.0 * ratio)))
            if not math.isfinite(float(cross[i, j])) or abs(cross[i, j] - exact) > 1e-6 * max(
                1.0, abs(exact)
            ):
                msg = f"scipy Hessian disagrees: {name} {text} {i} {j}"
                raise ValueError(msg)
            rows.append(
                f"hessian_fd\t{name}\t{text}\t{i}\t{j}\t{exact!r}\t{k}\t{scale!r}\t{cross[i, j]!s}"
            )
    n = len(x)
    rows.append(f"evaluations\t{name}\t{text}\t-1\t-1\t{1 + 2 * n + 2 * n * (n - 1)}\t0\t0\t0")
    return rows


def generate(dtype: type, date: str) -> None:
    """Write one generated file with provenance, value, count and error rows."""
    rows = [
        f"# gen_hessian_fd.py {VERSION}; date {date}; Python {sys.version.split()[0]}",
        f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
        "# precision 70 digits",
        "# |h-o| <= k sqrt(eps) scale; scale=max(1,|f(x)|)/max(1,|x_i*x_j|)",
        "# k: power of two >= 4x mirror error in bound units, at least 16; cross: scipy Hessian",
        "function\tproblem\tx\ti\tj\to\tk\tscale\tcross",
    ]
    for name in ("sphere3", "rosenbrock", "beale", "booth", "ellipse4"):
        for point in points(name):
            rows.extend(case_rows(name, point, dtype))
    errors = ("empty_x", "nan_x", "inf_x", "short_hess", "nan_f", "inf_f", "trial_nan")
    rows.extend(f"error\t{name}\t0\t-1\t-1\t0\t0\t0\t0" for name in errors)
    suffix = "_f32" if dtype == np.float32 else ""
    dest = ROOT / "tests" / "data" / f"hessian_fd{suffix}.tsv"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text("\n".join(rows) + "\n", encoding="utf-8")


def main() -> None:
    """Read the required generation date and generate both float types."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 70
    for dtype in (np.float64, np.float32):
        generate(dtype, args.date)


if __name__ == "__main__":
    main()
