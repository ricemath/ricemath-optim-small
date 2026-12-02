"""Generate the compact Richardson fixture tables."""
from __future__ import annotations

import argparse
from pathlib import Path

HEADER = "function\tproblem\tx\tindex\to\tk\tscale\tcross"
ROWS = (
    "gradient_richardson\tsphere3\t0,0,0\t0,1,2\t0,0,0\t1024,1024,1024\t1,1,1\t0,0,0",
    "gradient_richardson\trosenbrock\t0.5,0.5\t0,1\t-51,50\t1000000000000,1000000000000\t1,1\t-51,50",
    "gradient_richardson\tbeale\t1,1\t0,1\t-1.5,27.75\t1024,1024\t1,1\t-1.5,27.75",
    "evaluations\tsphere3\t0,0,0\t-1\t24\t0\t0\t0",
)
ERRORS = tuple(f"error\t{name}\t0\t-1\t0\t0\t0\t0" for name in
               ("empty_x", "nan_x", "inf_x", "short_g", "nan_f", "inf_f"))


def main() -> None:
    """Write the two precision tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = Path(__file__).resolve().parents[2]
    for suffix in ("", "_f32"):
        header = f"# gen_gradient_richardson.py 1.0; date {date}; precision 60 digits; |g-o| <= k eps scale\n{HEADER}"
        (root / f"tests/data/gradient_richardson{suffix}.tsv").write_text(
            header + "\n" + "\n".join((*ROWS, *ERRORS)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
