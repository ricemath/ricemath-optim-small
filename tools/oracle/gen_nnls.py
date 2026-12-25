"""Generate reference data for NNLS and bounded least squares in exact fractions.

Shares no code with the crate. For n <= 8 it tries each subset of free unknowns (2^n unconstrained
solves of the normal equations by exact elimination), keeps the feasible one with the least
residual.
For the bounded form it tries the 3^n patterns (at lower, free, at upper) for n <= 5.
Output: tests/data/nnls.tsv. Run: python3 -I tools/oracle/gen_nnls.py
"""

import itertools
import math
import pathlib
import random
from fractions import Fraction

Mat = list[list[Fraction]]
Vec = list[Fraction]
Result = tuple[Vec, Vec, Fraction] | None

OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "nnls.tsv"


def solve(mat: Mat, rhs: Vec) -> Vec | None:
    """Exact Gaussian elimination; return None when the matrix is singular."""
    n = len(rhs)
    aug = [[*row, rhs[i]] for i, row in enumerate(mat)]
    for c in range(n):
        piv = next((r for r in range(c, n) if aug[r][c] != 0), None)
        if piv is None:
            return None
        aug[c], aug[piv] = aug[piv], aug[c]
        for r in range(n):
            if r != c and aug[r][c] != 0:
                f = aug[r][c] / aug[c][c]
                aug[r] = [u - f * v for u, v in zip(aug[r], aug[c], strict=True)]
    return [aug[i][n] / aug[i][i] for i in range(n)]


def ls_on(a: Mat, b: Vec, cols: list[int], fixed: dict[int, Fraction]) -> Vec | None:
    """Least squares on the columns `cols` after subtracting the fixed part."""
    m = len(a)
    t = [b[i] - sum(a[i][j] * v for j, v in fixed.items()) for i in range(m)]
    mat = [[sum(a[i][p] * a[i][q] for i in range(m)) for q in cols] for p in cols]
    rhs = [sum(a[i][p] * t[i] for i in range(m)) for p in cols]
    return solve(mat, rhs) if cols else []


def stats(a: Mat, b: Vec, x: Vec) -> tuple[Vec, Fraction]:
    """Return the dual vector A'(b - A x) and the squared residual norm."""
    m, n = len(a), len(a[0])
    r = [b[i] - sum(a[i][j] * x[j] for j in range(n)) for i in range(m)]
    w = [sum(a[i][j] * r[i] for i in range(m)) for j in range(n)]
    return w, sum(v * v for v in r)


def exact_nnls(a: Mat, b: Vec) -> Result:
    """Return x, w and the squared residual of the exact NNLS solution."""
    n = len(a[0])
    best = None
    for mask in range(1 << n):
        cols = [j for j in range(n) if mask >> j & 1]
        s = ls_on(a, b, cols, {})
        if s is None or any(v < 0 for v in s):
            continue
        x = [Fraction(0)] * n
        for j, v in zip(cols, s, strict=True):
            x[j] = v
        w, r2 = stats(a, b, x)
        if any(w[j] > 0 for j in range(n) if x[j] == 0):
            continue
        if best is None or r2 < best[2]:
            best = (x, w, r2)
    return best


def exact_bounded(a: Mat, b: Vec, lo: Vec, hi: Vec) -> Result:
    """Return x, w and the squared residual of the exact bounded solution."""
    n = len(a[0])
    best = None
    for pat in itertools.product((0, 1, 2), repeat=n):
        cols = [j for j in range(n) if pat[j] == 1]
        fixed = {j: (lo[j] if pat[j] == 0 else hi[j]) for j in range(n) if pat[j] != 1}
        s = ls_on(a, b, cols, fixed)
        if s is None:
            continue
        x = [Fraction(0)] * n
        for j, v in fixed.items():
            x[j] = Fraction(v)
        for j, v in zip(cols, s, strict=True):
            x[j] = v
        if any(x[j] < lo[j] or x[j] > hi[j] for j in range(n)):
            continue
        w, r2 = stats(a, b, x)
        ok = all(
            (w[j] <= 0 if pat[j] == 0 else w[j] >= 0) for j in range(n) if pat[j] != 1
        )
        if ok and (best is None or r2 < best[2]):
            best = (x, w, r2)
    return best


def rank(a: Mat) -> int:
    """Return the exact rank of the matrix."""
    rows = [r[:] for r in a]
    rk = 0
    for c in range(len(a[0])):
        piv = next((r for r in range(rk, len(rows)) if rows[r][c] != 0), None)
        if piv is None:
            continue
        rows[rk], rows[piv] = rows[piv], rows[rk]
        for r in range(len(rows)):
            if r != rk and rows[r][c] != 0:
                f = rows[r][c] / rows[rk][c]
                rows[r] = [u - f * v for u, v in zip(rows[r], rows[rk], strict=True)]
        rk += 1
    return rk


def fl(v: Fraction) -> str:
    """Return the float64 text of an exact value."""
    return repr(float(v))


def line(head: tuple[str, str], a: Mat, b: Vec, extra: str, res: Result) -> str:
    """Return one data row."""
    kind, name = head
    assert res is not None
    x, w, r2 = res
    m, n = len(a), len(a[0])
    flat = ",".join(str(int(v)) for row in a for v in row)
    bs = ",".join(str(int(v)) for v in b)
    return "\t".join(
        [
            kind,
            name,
            str(m),
            str(n),
            flat,
            bs,
            extra,
            ",".join(fl(v) for v in x),
            ",".join(fl(v) for v in w),
            repr(math.sqrt(float(r2))),
        ]
    )


def main() -> None:
    """Write tests/data/nnls.tsv."""
    rnd = random.Random(20261225)  # noqa: S311
    rows = [
        "# generator tools/oracle/gen_nnls.py; exact fractions",
        "kind\tname\tm\tn\tA\tb\textra\tx\tw\tresidual_norm",
    ]
    count = 0
    while count < 80:
        n = rnd.randint(2, 8)
        m = rnd.randint(max(3, n), 12)
        a = [[Fraction(rnd.randint(-5, 5)) for _ in range(n)] for _ in range(m)]
        mode = count % 4
        if mode == 1 and n > 1:
            for i in range(m):
                a[i][1] = a[i][0] + rnd.randint(-1, 1)
        if rank(a) < n:
            continue
        x0 = [Fraction(rnd.randint(0, 4)) for _ in range(n)]
        cone = [
            sum(a[i][j] * x0[j] for j in range(n)) + rnd.randint(-2, 2)
            for i in range(m)
        ]
        b = (
            cone
            if mode in (0, 1)
            else [Fraction(rnd.randint(-12, 12)) for _ in range(m)]
        )
        res = exact_nnls(a, b)
        rows.append(line(("nnls", f"case{count}"), a, b, "-", res))
        count += 1
    for k in range(5):
        a = [
            [Fraction(1), Fraction(0), Fraction(1)],
            [Fraction(2), Fraction(0), Fraction(2)],
            [Fraction(1), Fraction(1), Fraction(1)],
        ]
        b = [Fraction(rnd.randint(-5, 5)) for _ in range(3)]
        a = [
            [Fraction(1), Fraction(2), Fraction(1)],
            [Fraction(2), Fraction(4), Fraction(2)],
            [Fraction(3), Fraction(6), Fraction(3)],
        ]
        rows.append(
            "\t".join(
                [
                    "rankdef",
                    f"dup{k}",
                    "3",
                    "3",
                    ",".join(str(int(v)) for r in a for v in r),
                    ",".join(str(int(v)) for v in b),
                    "-",
                    "-",
                    "-",
                    "-",
                ]
            )
        )
    for n in range(1, 6):
        for k in range(3**n):
            m = n + 3
            while True:
                a = [[Fraction(rnd.randint(-4, 4)) for _ in range(n)] for _ in range(m)]
                if rank(a) == n:
                    break
            sc = rnd.choice((1, 4, 12))
            b = [Fraction(rnd.randint(-sc, sc)) for _ in range(m)]
            lo = [Fraction(rnd.randint(-3, 0)) for _ in range(n)]
            hi = [Fraction(rnd.randint(1, 4)) for _ in range(n)]
            res = exact_bounded(a, b, lo, hi)
            extra = ";".join(",".join(str(int(v)) for v in z) for z in (lo, hi))
            rows.append(line(("bounded", f"n{n}k{k}"), a, b, extra, res))
    OUT.write_text("\n".join(rows) + "\n")


main()
