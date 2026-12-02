"""Generate unscaled covariance, standard error and correlation reference data."""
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
curve_fit = importlib.import_module("scipy.optimize").curve_fit


def jacobians() -> list[tuple[str, list[list[float]]]]:
    """Return the named float64 Jacobians of the test cases."""
    out = []
    ts = [0.5 * i for i in range(8)]
    out.append(("exponential", [[math.exp(-0.5 * t), -2.0 * t * math.exp(-0.5 * t)] for t in ts]))
    out.append(("quadratic", [[1.0, t, t * t] for t in ts[:6]]))
    circle = []
    for i in range(7):
        a = 0.9 * i
        circle.append([-math.cos(a), -math.sin(a), -1.0])
    out.append(("circle", circle))
    rng = np.random.default_rng(7)
    for idx in range(6):
        n = 1 + idx % 4
        m = n + 1 + (idx * 3) % (8 - n)
        out.append((f"random{idx}", [[float(v) for v in rng.uniform(-2, 2, n)] for _ in range(m)]))
    out.append(("collinear", [[t, t + 0.05 * (-1) ** i] for i, t in enumerate(ts[1:])]))
    return out


def exact_inverse(jac: list[list[float]]) -> object:
    """Route O: mpmath inverse of J^T J at 70 digits."""
    j = mp.matrix(jac)
    return (j.T * j) ** -1


def row_text(vals: list) -> str:
    """Return a comma list of float64 texts."""
    return gen.ltext(vals)


def bound_k(
    a: np.ndarray, dtype: type, exact: np.ndarray, mirror: np.ndarray
) -> tuple[float, float]:
    """Return k and scale: k is a power of two above 16 n cond(J^T J) and 4x the mirror error."""
    scale = float(np.max(np.abs(exact)))
    cond = float(np.linalg.cond(a.astype(np.float64)))
    eps = float(np.finfo(dtype).eps)
    ratio = float(np.max(np.abs(mirror.astype(np.float64) - exact))) / (eps * scale)
    if 16 * a.shape[0] * cond * eps > 0.5:
        msg = f"ill-conditioned for {dtype}: cond {cond}"
        raise ValueError(msg)
    return gen.pow2ceil(max(16.0, 16.0 * a.shape[0] * cond, 4.0 * ratio)), scale


def covariance_rows(name: str, jac: list[list[float]], dtype: type) -> tuple[list[str], list]:
    """Return the covariance_unscaled row and the exact covariance rounded to dtype."""
    jr = np.array(jac, dtype=dtype)
    m, n = jr.shape
    exact_mp = exact_inverse(jr.astype(np.float64).tolist())
    exact = np.array([[float(exact_mp[i, j]) for j in range(n)] for i in range(n)])
    a = jr.T @ jr
    mirror = np.linalg.inv(a)
    k, scale = bound_k(a, dtype, exact, mirror)
    if dtype == np.float64:
        x = jr.astype(np.float64)
        mat = np.linalg.inv(x.T @ x)
        if not np.allclose(mat, exact, rtol=1e-6 * float(np.linalg.cond(x.T @ x)), atol=0):
            msg = f"numpy inverse disagrees: {name}"
            raise ValueError(msg)
        xs = np.arange(m, dtype=np.float64)
        _, pcov = curve_fit(
            lambda t, *q: x[t.astype(int)] @ np.array(q), xs, np.zeros(m), p0=np.ones(n),
            sigma=np.ones(m), absolute_sigma=True, jac=lambda t, *_q: x[t.astype(int)],
        )
        if not np.allclose(pcov, exact, rtol=1e-6 * float(np.linalg.cond(x.T @ x)), atol=0):
            msg = f"curve_fit pcov disagrees: {name}"
            raise ValueError(msg)
    flat = [v for r in jr.astype(np.float64).tolist() for v in r]
    entries = [str(i) for i in range(n * n)]
    row = "\t".join([
        "covariance_unscaled", name, f"{m};{n};{row_text(flat)}", ",".join(entries),
        row_text(exact.flatten().tolist()), str(int(k)), repr(scale),
    ])
    rounded = exact.astype(dtype)
    sym = (rounded + rounded.T) / dtype(2)
    return [row], [sym.astype(dtype)]


def derived_rows(name: str, cov: np.ndarray) -> list[str]:
    """Return standard_errors and correlation rows for a covariance matrix rounded to dtype."""
    n = cov.shape[0]
    cm = mp.matrix([[mp.mpf(float(v)) for v in r] for r in cov])
    text = f"{n};{row_text(cov.flatten().tolist())}"
    se = [mp.sqrt(cm[i, i]) for i in range(n)]
    corr = [cm[i, j] / mp.sqrt(cm[i, i] * cm[j, j]) for i in range(n) for j in range(n)]
    c64 = cov.astype(np.float64)
    cross = c64 / np.sqrt(np.outer(np.diag(c64), np.diag(c64)))
    if not np.allclose(cross.flatten(), [float(v) for v in corr], rtol=1e-12, atol=1e-14):
        msg = f"numpy correlation disagrees: {name}"
        raise ValueError(msg)
    se_o = [float(v) for v in se]
    return [
        "\t".join(["standard_errors", name, text, ",".join(str(i) for i in range(n)),
                   row_text(se_o), "4", row_text([abs(v) for v in se_o])]),
        "\t".join(["correlation", name, text, ",".join(str(i) for i in range(n * n)),
                   row_text([float(v) for v in corr]), "8", "1.0"]),
    ]


def generate(dtype: type, date: str) -> None:
    """Write one generated file with provenance, value and error rows."""
    rows = [
        (f"# gen_covariance_extras.py 1.0; date {date}; Python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         "# precision 70 digits; |got-o| <= k eps scale; covariance_unscaled: scale=max|o|, "
         "k: power of two >= 16 n cond(J^T J) and 4x numpy mirror error, at least 16; "
         "standard_errors: k=4, scale=o_i; correlation: k=8, scale=1; "
         "curve_fit absolute_sigma pcov checked in float64"),
        "function\tcase\tinput\tindex\to\tk\tscale",
    ]
    for name, jac in jacobians():
        try:
            cov_rows, covs = covariance_rows(name, jac, dtype)
        except ValueError as err:
            if "ill-conditioned" in str(err):
                continue
            raise
        rows.extend(cov_rows)
        rows.extend(derived_rows(name, covs[0]))
    errors = ("unscaled_n0", "unscaled_m_lt_n", "unscaled_short_jac", "unscaled_short_cov",
              "unscaled_short_work", "unscaled_singular", "se_negative", "se_nan", "se_short_cov",
              "se_short_se", "corr_zero_diag", "corr_short_corr")
    rows.extend(f"error\t{name}\t0\t-1\t0\t0\t0" for name in errors)
    suffix = "_f32" if dtype == np.float32 else ""
    dest = (pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            / f"covariance_extras{suffix}.tsv")
    dest.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(fo.DPS):
        for dt in (np.float64, np.float32):
            generate(dt, args.date)
