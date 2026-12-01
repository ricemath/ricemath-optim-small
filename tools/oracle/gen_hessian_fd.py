"""Generate Hessian reference data using independent mpmath and scipy routes."""

import argparse
import importlib
import math
import pathlib
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
gen = importlib.import_module("gen_fixtures")
mp, scipy = fo.mp, gen.scipy
hessian = importlib.import_module("scipy.differentiate").hessian
ROOT = pathlib.Path(__file__).resolve().parents[2]
VERSION = "1.0"


def mirror(name: str, x: list, dtype: type) -> np.ndarray:
    """Evaluate the specified stencil with numpy arithmetic in the target type."""
    m = fo.Num(dtype)
    h0 = np.sqrt(np.sqrt(m.eps))
    hs = [(v + (h0 * abs(v) if v != 0 else h0)) - v for v in x]
    f0 = fo.fn(name, x, m)
    out = np.zeros((len(x), len(x)), dtype=dtype)

    def sample(i: int, j: int, si: int, sj: int) -> np.float32 | np.float64:
        y = x.copy()
        y[i] = x[i] + dtype(si) * hs[i]
        y[j] = x[j] + dtype(sj) * hs[j]
        return fo.fn(name, y, m)

    for i, hi in enumerate(hs):
        out[i, i] = (sample(i, i, 1, 1) - dtype(2) * f0 + sample(i, i, -1, -1)) / (hi * hi)
        for j in range(i + 1, len(x)):
            out[i, j] = ((sample(i, j, 1, 1) - sample(i, j, 1, -1)
                          - sample(i, j, -1, 1) + sample(i, j, -1, -1))
                         / (dtype(4) * hi * hs[j]))
            out[j, i] = out[i, j]
    return out


def case_rows(name: str, point: list, dtype: type) -> list[str]:
    """Generate entry bounds from the mirror, checking the independent scipy Hessian."""
    x = [dtype(v) for v in point]
    xm = [mp.mpf(float(v)) for v in x]
    text = gen.ltext(x)
    m = fo.Num(None, dtype)
    approx = mirror(name, x, dtype)
    cross = hessian(
        lambda v: fo.fn(name, list(v), fo.Num(np.float64)), np.asarray(x, dtype=np.float64)
    ).ddf
    exact_hessian = fo.hessian(lambda v: fo.fn(name, v, m), xm)
    columns = [[] for _ in range(6)]
    for i in range(len(x)):
        for j in range(len(x)):
            exact = float(exact_hessian[i, j])
            scale = max(1.0, abs(float(fo.fn(name, xm, m)))) / max(1.0, abs(float(x[i] * x[j])))
            unit = math.sqrt(float(np.finfo(dtype).eps)) * scale
            ratio = abs(float(approx[i, j]) - exact) / unit
            k = int(gen.pow2ceil(max(16.0, 4.0 * ratio)))
            cross_error = abs(float(cross[i, j]) - exact)
            if not math.isfinite(cross_error) or cross_error > 1e-6 * max(1.0, abs(exact)):
                msg = f"scipy Hessian disagrees: {name} {text} {i} {j}"
                raise ValueError(msg)
            for column, value in zip(columns, (i, j, exact, k, scale, cross[i, j]), strict=True):
                column.append(str(value))
    rows = ["\t".join(["hessian_fd", name, text, *(",".join(c) for c in columns)])]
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
        n = {"sphere3": 3, "ellipse4": 4}.get(name, 2)
        points = [[0.0]*n, [1.0]*n, [-1.25, 0.75, 2.0, -0.5][:n], [2.5, -0.5, 1.5, 3.0][:n]]
        for point in points:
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
    with mp.workdps(fo.DPS):
        for dtype in (np.float64, np.float32):
            generate(dtype, args.date)


if __name__ == "__main__":
    main()
