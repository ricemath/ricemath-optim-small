# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors, evaluation counts); route X values of `cholesky_solve` |
| scipy (`scipy.optimize`) | 1.18.1 | BSD-3-Clause | documentation | route X values (`minimize_scalar` bounded, `minimize` Nelder-Mead and Powell, `least_squares` lm, `approx_fprime`); called only, source not read |
| scipy.optimize reference page (`https://docs.scipy.org/doc/scipy-1.18.1/reference/optimize.html`) | 1.18.1 | BSD-3-Clause | documentation | the list of public names for the D1.12 crosswalk in `docs/sverif/report.md`; owner decision 2026-12-10; documentation only, no code; saved as `docs/sources/scipy-1.18.1-optimize.html` |
| Kiefer (1953); Brent (1973, book); Nelder and Mead (1965); Lagarias, Reeds, Wright and Wright (1998); Powell (1964); Levenberg (1944); Marquardt (1963); Madsen, Nielsen and Tingleff (2004, lecture notes); Golub and Van Loan, Matrix Computations | as published | papers and books (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |

The Rust code is written new from the mathematics: golden-section search, Brent's golden and parabolic
steps, the downhill bracket search, the Nelder-Mead simplex operations, Powell's direction-set method, the
Cholesky factorization, finite differences, the Levenberg-Marquardt step with the gain-ratio damping rule
and the linearized covariance of least-squares estimates. Each stub doc states its method step by step.

The oracle Python environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) is the owner-approved oracle
environment of 2026-11-30. Its packages were called for values only; their source was not read to write
the Rust code.

The plan row names the Rust crate `argmin` for an overlap check. No code of `argmin`, of `scipy.optimize`,
of MINPACK or of netlib `fmin`/`praxis` was read or copied for this repository.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of `argmin` or of MINPACK while writing this repository. Nothing was downloaded.

The Richardson tables (`tests/data/gradient_richardson*.tsv`) use a separate pinned
mpmath 1.3.0 oracle (BSD-3-Clause, the same approved mpmath licence). The generator
calculates derivatives at 70 decimal digits with `mp.diff` and checks them with an
independent complex-step calculation; it serializes 60 significant decimal digits.
Inputs are rounded to the target IEEE type first. Python and mpmath versions are
recorded at generation time; numpy and scipy are not used for these tables.
No external source text was read for this change; method citations remain
`read: none`, with locator `missing`. The table and generator hashes are recorded
in `tests/fixtures/MANIFEST` by `tools/oracle/gen_gradient_richardson.py`.
