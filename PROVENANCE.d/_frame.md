# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors, evaluation counts); route X values of `cholesky_solve` |
| scipy (`scipy.optimize`) | 1.18.1 | BSD-3-Clause | documentation | route X values (`minimize_scalar` bounded, `minimize` Nelder-Mead and Powell, `least_squares` lm, `approx_fprime`); called only, source not read |
| scipy.optimize reference page (https://docs.scipy.org/doc/scipy-1.18.0/reference/optimize.html, fetched 2026-12-15, sha256 7d60e82eb4a25a289e33dd36c53e873a692bb04694161209f43c702d55832bc0, copy `docs/sources/scipy-1.18.0-optimize.html`) | 1.18.0 | BSD-3-Clause | documentation | public-name crosswalk in `docs/sverif/report.md` (D1.12); documentation only, no code |
| Kiefer (1953); Brent (1973, book); Nelder and Mead (1965); Lagarias, Reeds, Wright and Wright (1998); Powell (1964); Levenberg (1944); Marquardt (1963); Madsen, Nielsen and Tingleff (2004, lecture notes); Golub and Van Loan, Matrix Computations | as published | papers and books (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |
| Wikipedia, article "Limited-memory BFGS" | read 2026-12-24 | CC BY-SA 4.0 (text only; no code taken) | the BFGS and L-BFGS equations stated in the task text | `src/bfgs.rs`: equations only |
<!-- parts -->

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

## Method citations

The specs in `spec/` record each method citation with `read: none` and `locator: missing`. No paper or book text was read to write these methods. The module docs state the mathematics used.

| Citation | Method | Read | Locator |
|---|---|---|---|
| Kiefer, J. (1953), *Sequential minimax search for a maximum*, Proceedings of the American Mathematical Society 4 | golden-section search | none | missing |
| Brent, R. P. (1973), *Algorithms for Minimization without Derivatives*, Prentice-Hall | scalar minimization | none | missing |
| Nelder, J. A. and Mead, R. (1965), *A simplex method for function minimization*, The Computer Journal 7 | Nelder-Mead simplex | none | missing |
| Lagarias, J. C., Reeds, J. A., Wright, M. H. and Wright, P. E. (1998), *Convergence properties of the Nelder-Mead simplex method in low dimensions*, SIAM Journal on Optimization 9 | Nelder-Mead simplex | none | missing |
| Powell, M. J. D. (1964), *An efficient method for finding the minimum of a function of several variables without calculating derivatives*, The Computer Journal 7 | Powell direction sets | none | missing |
| Levenberg, K. (1944), *A method for the solution of certain non-linear problems in least squares*, Quarterly of Applied Mathematics 2 | least-squares damping | none | missing |
| Marquardt, D. W. (1963), *An algorithm for least-squares estimation of nonlinear parameters*, Journal of the Society for Industrial and Applied Mathematics 11 | least-squares damping | none | missing |
| Madsen, K., Nielsen, H. B. and Tingleff, O. (2004), *Methods for Non-Linear Least Squares Problems*, Technical University of Denmark | gain-ratio damping | none | missing |
| Golub, G. H. and Van Loan, C. F., *Matrix Computations* | Cholesky factorization | none | missing |

Bracketing, finite-difference step rules and linearized covariance cite textbook mathematics without an identified source text (`read: none`, `locator: missing`).
Oracle software: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause). It was called for reference values only; its source was not read. The specs record the numpy and scipy entries as `read: none`, with route-use notes as locators.
See `NOTICE` for the complete record.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

## Platform workflow template

The owner supplied these workflow sources and authorized their use for this task.
The saved copies preserve the pinned source files.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| ricemath/ricemath-roots `.github/workflows/release-ci.yml` | `15fc77b485c44db343662499f8178473234f911f` | Owner-authorized template copy (OPTIM-PLATFORM-TEMPLATE) | workflow | saved in `docs/sources/ci-template/release-ci.yml`; adapted for this library |
| ricemath/ricemath-roots `.github/workflows/wheels.yml` | `15fc77b485c44db343662499f8178473234f911f` | Owner-authorized template copy (OPTIM-PLATFORM-TEMPLATE) | workflow | saved in `docs/sources/ci-template/wheels.yml`; adapted for this library |
| ricemath/ricemath-roots `.github/workflows/c-release.yml` | `15fc77b485c44db343662499f8178473234f911f` | Owner-authorized template copy (OPTIM-PLATFORM-TEMPLATE) | workflow | saved in `docs/sources/ci-template/c-release.yml`; adapted for this library |

Lawson and Hanson (1974) and Stark and Parker (1995) were named by task OPTIM-NNLS-AND-BOUNDED-LEAST-SQUARES-RS and were not read; the code follows the steps written in that task text.

W. E. Deming (Statistical Adjustment of Data, 1943) and D. York and others (Am. J. Phys. 72, 367, 2004) were named by task OPTIM-FIT-WITH-ERRORS-IN-BOTH-AXES-RS and were not read; the code follows the equations written in that task text, which it calls derived. The code of ODRPACK was not read, copied or named.
| https://www.itl.nist.gov/div898/strd/nls/data/LINKS/DATA/Misra1a.dat | 2026-12-25 | 9d3194d537d9a6bbf92eb819504070923a1885d0191f40b6b3aaeedd130b98e2 | docs/sources/nist-strd/Misra1a.dat |
| https://www.itl.nist.gov/div898/strd/nls/data/LINKS/DATA/Hahn1.dat | 2026-12-25 | 7e885af48e18a222033a66cb22b491f0f5bc761b652142c0d9b28132daf63956 | docs/sources/nist-strd/Hahn1.dat |
| https://www.itl.nist.gov/div898/strd/nls/data/LINKS/DATA/MGH09.dat | 2026-12-25 | 6419da83fd9ab34615769413dc2a6d35b11372f512a9401628a1565067c51d10 | docs/sources/nist-strd/MGH09.dat |
| https://www.itl.nist.gov/div898/strd/nls/data/LINKS/DATA/Thurber.dat | 2026-12-25 | 806b8d00a5365eff907561db796fec3af8a26a5f353297d4311fd46ed5b0146f | docs/sources/nist-strd/Thurber.dat |
| https://www.itl.nist.gov/div898/strd/nls/data/LINKS/DATA/Eckerle4.dat | 2026-12-25 | 8ec2133b29a0a7cecbfccd51f7c61ee432f73c460bf5ce7106d672642e57a61e | docs/sources/nist-strd/Eckerle4.dat |
