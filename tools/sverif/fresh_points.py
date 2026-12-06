"""Generate supplemental independent SVERIF values; never imports the Rust crate."""

from __future__ import annotations

import argparse
import csv
import importlib
import re
import sys
from datetime import UTC, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def reference(fn: str, p: float, q: float, dtype: type, fo: object) -> tuple:
    """Evaluate scalar-family definitions and independent derivative/root routes."""
    mp, np = fo.mp, fo.np
    scipy = importlib.import_module("scipy")
    a, b = mp.mpf(p), mp.mpf(q)
    o, cross = a, "-"
    eps = float(np.finfo(dtype).eps)
    tol = 1e-7 if dtype is np.float64 else 1e-4
    bound = 2 * tol * (1 + p) + 8 * eps * p
    if fn in ("gradient_fd", "jacobian_fd", "gradient_richardson", "derivative_richardson"):
        o = mp.diff(lambda z: z * z, a)
        bound = 16 * (eps ** (2 / 3) if fn == "gradient_fd" else eps**0.5) * max(1, p)
        cross = str(2 * p)
    elif fn == "hessian_fd":
        o, bound, cross = mp.diff(lambda z: z * z, a, 2), 16 * eps**0.5, "2"
    elif fn.startswith("cholesky_") or fn in (
        "covariance", "covariance_unscaled", "standard_errors", "correlation",
    ):
        o = {
            "cholesky_factor": mp.sqrt(a),
            "cholesky_solve": b / a**2,
            "cholesky_logdet": 2 * mp.log(a),
            "cholesky_inverse": a**-2,
            "cholesky_rank1_update": mp.sqrt(a * a + b * b),
            "covariance": b / (3 * a**2),
            "covariance_unscaled": 1 / (3 * a * a),
            "standard_errors": mp.sqrt(a),
            "correlation": mp.mpf(1),
        }[fn]
        bound = (
            (4 if fn == "standard_errors" else 8 if fn == "correlation" else 16)
            * eps
            * max(1, abs(float(o)))
        )
        cross = "-"
    elif fn == "bracket_min":
        o, bound = mp.mpf(0), 0.0
    elif fn.endswith("work_len"):
        n = int(p * 4) + 1
        o = {
            "nelder_mead_work_len": (n + 1) * n + n + 1 + 3 * n,
            "powell_work_len": n * n + 3 * n,
            "lm_work_len": 3 * n + 6 + 2 * n * n + 3 * n,
            "lm_robust_work_len": 3 * n + 6 + 2 * n * n + 3 * n + 6 + n,
        }[fn]
        bound = 0.0
    else:
        cross = format(
            float(
                scipy.optimize.minimize_scalar(
                    lambda z, p=p: (z - p) ** 2, bounds=(p - 2, p + 2), method="bounded"
                ).x
            ),
            ".17g",
        )
    return float(o), cross, bound


def main() -> None:
    """Round inputs before high precision O/S evaluation and check fixture exclusion."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        sys.path.insert(0, str(args.upstream_src))
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    modules = [
        importlib.import_module(p.stem) for p in sorted((ROOT / "tools/oracle").glob("*.py"))
    ]
    fo = next(m for m in modules if m.__name__ == "formulas")
    mp, np = fo.mp, fo.np
    scipy = importlib.import_module("scipy")
    functions = re.findall(
        r"^pub (?:const )?fn (\w+)",
        "\n".join(p.read_text() for p in (ROOT / "src").glob("*.rs")),
        re.MULTILINE,
    )
    rows = []
    for dtype in (np.float64, np.float32):
        used = set()
        for fixture in (ROOT / "tests/fixtures").glob("cases*.tsv"):
            lines = (s for s in fixture.read_text().splitlines() if not s.startswith("#"))
            for row in csv.DictReader(lines, delimiter="\t"):
                for key in ("a", "b", "x0"):
                    for value in row[key].split(","):
                        if value != "-":
                            used.add(float(dtype(float(value))))
        for raw in (0.37109375, 0.81640625, 1.12890625):
            p, q = float(dtype(raw)), float(dtype(raw + 0.21875))
            assert p not in used, "input collides after rounding"
            assert q not in used, "input collides after rounding"
            with mp.workdps(70):
                a = mp.mpf(p)
                stationary = mp.findroot(lambda z, a=a: 2 * (z - a), (a - 1, a + 1))
                assert abs(stationary - a) < mp.mpf("1e-60")
                for fn in functions:
                    o, cross, bound = reference(fn, p, q, dtype, fo)
                    rows.append([fn, "f64" if dtype is np.float64 else "f32",
                                 *[format(v, ".17g") for v in (p, q, o)],
                                 cross, format(bound, ".17g")])
        for raw in (1e-30, 1e30) if dtype is np.float32 else (1e-200, 1e200):
            p, q = float(dtype(raw)), float(dtype(raw / 2))
            with mp.workdps(70):
                o = mp.mpf(q) / mp.sqrt(mp.mpf(p) ** 2)
            rows.append(["correlation_extreme", "f64" if dtype is np.float64 else "f32",
                         *[format(v, ".17g") for v in (p, q, float(o))], "-",
                         format(8 * float(np.finfo(dtype).eps), ".17g")])
    dest = ROOT / "tests/sverif/generated/fresh_points.tsv"
    with dest.open("w", encoding="utf-8", newline="") as stream:
        stream.write(
            f"# generator: tools/sverif/fresh_points.py {datetime.now(UTC).date()} "
            f"mpmath {mp.__version__} upstream scipy {scipy.__version__} numpy {np.__version__}\n"
        )
        stream.write(
            "# Supplemental scalar families; boundaries/regimes SKIPPED. O/S: 70 digits; "
            "X optimizer values or analytic derivative; matrix X unavailable.\n"
        )
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(["function", "precision", "p", "q", "oracle", "upstream", "bound"])
        writer.writerows(rows)


if __name__ == "__main__":
    main()
