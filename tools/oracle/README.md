# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the owner-approved oracle
environment `ricemath-oracles`; no other virtual environment). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The test problems (1-D, n-D, least squares), written once for mpmath and for numpy with the constants rounded to the type; route O (closed-form minimizers, `mpmath.findroot` of `J^T r`) and route S (`mpmath.findroot` of the derivative or gradient, Gauss-Newton in mpmath). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the seed method and of the method text of each stub module doc. It sets the tolerance factor `k` and the evaluation counts of each fixture row, and runs `bracket_min` in exact arithmetic (mpmath) for route O. It is not code under test. |
| `gen_fixtures.py` | The cases, the input error rows, the scales and the tolerance factors; route X (scipy, numpy). Writes `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the exact and float bracket runs differ in length, or when the mirror gives no finite value. |

Run from the repository root (about 5 seconds):

```
nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
