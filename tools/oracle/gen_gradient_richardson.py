"""Calculate Richardson references without calling the Rust implementation.

Run with the pinned mpmath version; no scipy or numpy is used. Inputs are rounded
through IEEE binary32/binary64 before 70-digit differentiation. The independent
cross check uses complex-step differentiation of the polynomial objectives.
"""
from __future__ import annotations

import argparse
import hashlib
import platform
import struct
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from mpmath.ctx_mp_python import _mpc as mpc
    from mpmath.ctx_mp_python import _mpf as mpf

ORACLE_VERSION = "1.3.0"
DPS = 70
HEADER = "function\tproblem\tx\tindex\to\tk\tscale\tcross"
POINTS = (
    ("sphere3", ("0", "0", "0")),
    ("rosenbrock", ("0.5", "0.5")),
    ("beale", ("1", "1")),
    ("sphere3", ("0.1", "-2.3", "4.7")),
    ("rosenbrock", ("-1.2", "1")),
    ("beale", ("2.1", "0.3")),
)
ERROR_NAMES = ("empty_x", "nan_x", "inf_x", "short_g", "nan_f", "inf_f")


def objective(name: str, x: list) -> mpf | mpc | int:
    """Define polynomial objectives independently of the numerical method."""
    if name == "sphere3":
        return mp.fsum(v * v for v in x)
    a, b = x
    if name == "rosenbrock":
        return 100 * (b - a * a) ** 2 + (1 - a) ** 2
    if name == "beale":
        return mp.fsum((c - a + a * b ** i) ** 2 for i, c in enumerate(
            (mp.mpf("1.5"), mp.mpf("2.25"), mp.mpf("2.625")), 1))
    raise ValueError(name)


def number(value: mpf) -> str:
    """Serialize 60 significant decimal digits, rather than claiming float precision."""
    return str(mp.nstr(value, 60))


def table(precision: str) -> str:
    """Calculate derivatives and cross checks for inputs rounded to the caller type."""
    rows = []
    eps = mp.mpf(2) ** (-23 if precision == "f32" else -52)
    for name, coordinates in POINTS:
        code = "f" if precision == "f32" else "d"
        rounded = [struct.unpack(code, struct.pack(code, float(v)))[0] for v in coordinates]
        point = [mp.mpf(v) for v in rounded]
        oracle, cross, scales = [], [], []
        for j, coordinate in enumerate(point):
            def component(value: mpf | mpc, index: int = j,
                          base: list = point, problem: str = name) -> mpf | mpc | int:
                sample = base.copy()
                sample[index] = value
                return objective(problem, sample)

            derivative = mp.diff(component, coordinate)
            step = mp.mpf("1e-30")
            check = mp.im(component(coordinate + mp.j * step)) / step
            if abs(derivative - check) > mp.mpf("1e-55") * (1 + abs(derivative)):
                msg = f"independent derivative checks disagree: {name}, {j}"
                raise ValueError(msg)
            oracle.append(number(derivative))
            cross.append(number(check))
            # Richardson h ~ eps^(1/6): fourth-order truncation ~ eps^(2/3).
            # k=64 is a fixed safety factor, independent of implementation output.
            scales.append(number(eps ** (-mp.mpf(1) / 3) * (
                1 + abs(derivative) + abs(objective(name, point))
                + abs(coordinate * derivative))))
        n = len(point)
        rows.append("\t".join(("gradient_richardson", name,
                               ",".join(repr(v) for v in rounded),
                               ",".join(str(i) for i in range(n)), ",".join(oracle),
                               ",".join(["64"] * n), ",".join(scales), ",".join(cross))))
    n = len(POINTS[0][1])
    rows.append(f"evaluations\tsphere3\t0,0,0\t-1\t{4 * n}\t0\t0\t0")
    rows.extend(f"error\t{name}\t0\t-1\t0\t0\t0\t0" for name in ERROR_NAMES)
    return HEADER + "\n" + "\n".join(rows) + "\n"


def update_manifest(root: Path, paths: list[Path]) -> None:
    """Register generator and generated data hashes without altering other entries."""
    manifest = root / "tests/fixtures/MANIFEST"
    entries = manifest.read_text(encoding="utf-8").splitlines()
    names = {str(path.relative_to(root)) for path in paths}
    entries = [line for line in entries if not line.split() or line.startswith("#")
               or line.split(maxsplit=2)[-1] not in names]
    for path in paths:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        count = 0 if path.suffix == ".py" else len([
            line for line in path.read_text(encoding="utf-8").splitlines()
            if not line.startswith("#")]) - 1
        entries.append(f"{digest}  {count}  {path.relative_to(root)}")
    manifest.write_text("\n".join(entries) + "\n", encoding="utf-8")


def main() -> None:
    """Write calculated tables and their provenance hashes with an explicit date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    if mp.__version__ != ORACLE_VERSION:
        msg = f"requires mpmath {ORACLE_VERSION}; found {mp.__version__}"
        raise RuntimeError(msg)
    root = Path(__file__).resolve().parents[2]
    paths = [Path(__file__).resolve()]
    with mp.workdps(DPS):
        for precision, suffix in (("f64", ""), ("f32", "_f32")):
            header = (
                f"# gen_gradient_richardson.py 2.0; date {date}; "
                f"Python {platform.python_version()}; "
                f"mpmath {mp.__version__}; calculation {DPS} digits; output 60 significant digits; "
                f"inputs {precision}; numpy/scipy unused\n"
                "# oracle: mp.diff; cross: complex-step at 1e-30; "
                "|g-o| <= k eps scale; scale = eps^(-1/3) (1+|o|+|f|+|x_j o|); k=64\n"
            )
            path = root / f"tests/data/gradient_richardson{suffix}.tsv"
            path.write_text(header + table(precision), encoding="utf-8")
            paths.append(path)
    update_manifest(root, paths)


if __name__ == "__main__":
    main()
