"""Generate reference data for bfgs and lbfgs with mpmath (shares no code with the crate)."""
import argparse
import pathlib
import sys

import mpmath as mp

DPS = 70


def matrix(n: int) -> mp.matrix:
    """Return the symmetric positive definite matrix: A_ii = 10 + i, A_ij = 1 / (1 + |i - j|)."""
    a = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            a[i, j] = mp.mpf(10 + i) if i == j else mp.mpf(1) / (1 + abs(i - j))
    return a


def rhs(n: int) -> mp.matrix:
    """Return the right side: b_i = (-1)^i (i + 1) / 3."""
    return mp.matrix([(-1) ** i * mp.mpf(i + 1) / 3 for i in range(n)])


def rows() -> list[str]:
    """Quadratic minimizers (exact linear solve) and the Rosenbrock minimizer (all ones)."""
    out = []
    for n in range(1, 21):
        a, b = matrix(n), rhs(n)
        x = mp.lu_solve(a, b)
        value = (x.T * a * x)[0] / 2 - (b.T * x)[0]
        text = ",".join(str(mp.nstr(v, 25)) for v in x)
        out.append(f"bfgs\tquadratic\t{n}\t{text}\t{mp.nstr(value, 25)}")
    return [*out, *(f"bfgs\trosenbrock\t{n}\t{','.join(['1'] * n)}\t0" for n in (2, 100))]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.workdps(DPS).__enter__()
    head = (f"# gen_bfgs.py 1.0; date {args.date}; Python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; precision {DPS} digits; values printed with 25 digits")
    lines = [head, "function\tproblem\tn\tx\tvalue", *rows()]
    dest = pathlib.Path(__file__).resolve().parents[2] / "tests/data/bfgs.tsv"
    dest.write_text("\n".join(lines) + "\n", encoding="utf-8")
