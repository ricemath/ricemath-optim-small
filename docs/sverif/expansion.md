# Expansion plan after release 0.1 (OPTIM-SVERIF-3-EXPAND)

Scope: convenience, sibling and adjacent functions for `ricemath-optim-small` (catalog shelf row NUM-8).
This document writes no code. Inputs: `PLAN.md` ("Later (not 0.1)"), `spec/`, `PROVENANCE.md`, the
`pub use` lines of `src/lib.rs`.

SKIPPED: no download was tried; the run used only what the repository holds. No paper text was read, so every
citation below is `read: none` with locator `missing`. No reference value is typed here: all values come from
`tools/oracle`.

## State of the "Later" list of PLAN.md

| PLAN.md item | State in `spec/` |
|---|---|
| Weighted least squares | implemented (`lm_weighted`) |
| Robust loss functions | implemented (`lm_robust`) |
| Bounds for the n-D methods | implemented for Nelder-Mead and Powell (`nm_bounded`, `powell_bounded`) |
| LP and QP (Clarabel), BOBYQA, BFGS and L-BFGS, scaled trust region, bounds for LM | not started: S1 to S5 below |
| Python package, calculator pages, other languages, platform matrix | other rows, not functions |

## Candidates

Size is in rows of size m. "+B" is the binding work: C, wasm, Go, ctypes and pyo3, about 1 row per two
bindings. Oracle routes are as in `spec/`: O (mpmath), X (scipy or numpy, called only), P (property check).
Licence of mpmath, numpy and scipy: BSD-3-Clause (PROVENANCE.md). No candidate needs data with its own terms.

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `brent_min_bounded(f, a, b, x_out, opts)`; Brent on `[a, b]` with no bracket step | Users have an interval, not a bracket (`scipy.optimize.minimize_scalar` method bounded) | scipy 1.18.1 BSD-3-Clause, value only; Brent (1973) | O, X, P | 1 + B | none |
| 2 | Convenience | `levenberg_marquardt_weighted_fd(residual, weights, x, m, opts, work)` | Weighted fits without a hand Jacobian; `lm_fd` exists, weighted needs a callback | frequent use; combines `lm_fd` and `lm_weighted` | O, X, P | 1 + B | none |
| 3 | Convenience | `levenberg_marquardt_robust_fd(...)` | Same, for robust loss | frequent use; `lm_robust` + `lm_fd` | O, X, P | 1 + B | `lm_robust_work_len` check |
| 4 | Convenience | `weights_from_sigma(sigma, w_out)`: `w = 1/sigma^2` | Data come with standard deviations, not weights (textbook weighted least squares) | textbook; Madsen, Nielsen, Tingleff (2004) | O, P | 1 (small) + B | none |
| 5 | Convenience | `covariance_weighted(jac, weights, m, n, cov_out, work)` | The `covariance` of a weighted fit needs the weights in the normal matrix | textbook linearized covariance | O, X (numpy), P | 1 + B | none |
| 6 | Convenience | `hessian_fd_from_gradient(grad, x, h, hess_out, work)` | Users who have a gradient get a Hessian by one-sided steps of it, cheaper and more exact than `hessian_fd` | textbook (Nocedal and Wright, book) | O, X (numpy), P | 1 + B | none |
| 7 | Convenience | `nelder_mead_restart(...)`: restart from the best point until the simplex size stops changing | Known fix for stalled simplex; users write this loop themselves | Lagarias, Reeds, Wright, Wright (1998) context | P, X | 1 | owner check: changes no existing result |
| 8 | Sibling | `bfgs(f, grad, x, opts, work)`; dense inverse-Hessian update | Smooth problems with a caller gradient; reason in PLAN.md was scope. Still holds as a plan item; now the line search (#12) is the blocker | Nocedal and Wright (book); scipy `minimize` BFGS, value only | O, X, P | 2 + B | #12; research of the update rule from the book |
| 9 | Sibling | `lbfgs(...)` limited memory, work slices of `m` pairs | Large n; PLAN.md names it with BFGS. Holds | Nocedal and Wright (book); scipy L-BFGS-B values only; Fortran code is not read | X, P | 2 + B | #8 first; owner decision on the box-bound variant |
| 10 | Sibling | `bobyqa(...)` quadratic-model trust region with bounds | Derivative-free with bounds; the catalog row NUM-8 names it "from paper" | Powell (2009 report); licence: paper, cite only | X (NLopt or scipy absent; use P) | 4 + B | research (paper read); no oracle library in the approved set: route P and O on quadratics only |
| 11 | Sibling | `levenberg_marquardt_scaled(...)` MINPACK-style scaled trust region | PLAN.md: "scaled trust region"; users with badly scaled parameters. Holds | More (1978) paper; MINPACK code is on the denylist | X (scipy `least_squares` lm), P | 3 + B | research; owner decision on scaling rule |
| 12 | Adjacent | `line_search_backtracking(f, grad, x, dir, opts, work)` Armijo and Wolfe | Needed by #8, #9 and by users' own descent loops | Nocedal and Wright (book) | O, P | 1 + B | none |
| 13 | Adjacent | `fit_statistics(res, m, n)`: chi-square, reduced chi-square, R-squared, AIC | Every fit user wants these after `covariance` (textbook) | textbook | O, X (numpy), P | 1 + B | owner: this crate or the statistics crate of the catalog (name to be checked in the plan repository) |
| 14 | Adjacent | LP and QP for small dense problems | PLAN.md "owner decision on Clarabel"; the catalog row names Clarabel | Clarabel (Apache-2.0, to be checked by the owner); own code would need a paper | X (scipy `linprog`), P | 6 + B | another crate: AGENTS.md allows `libm` only, so an owner decision is needed; probably a separate crate |
| 15 | Adjacent | Scalar root finding (`brentq`, bisection, secant) | The next 1-D topic after minimisation | Brent (1973); scipy value only | O, X, P | 2 + B | owner: belongs to a roots crate of the catalog, not this one |
| 16 | Adjacent | Global search (differential evolution, simulated annealing) | Multi-modal problems | Storn and Price (1997); scipy value only | P only (random) | 3 + B | needs a random source: another crate; owner decision |

## Ranked list (best use per size first)

Draft specs are in `docs/sverif/proposed/`. Each line says what must be decided before work starts.

1. #1 `brent_min_bounded` (`proposed/brent_min_bounded.yaml`): decide how it reports an interval that is not finite or has `a >= b` (reuse `InvalidInput`).
2. #2 `levenberg_marquardt_weighted_fd` (`proposed/lm_weighted_fd.yaml`): decide the FD step rule (same as `lm_fd`) and the work length (same as `lm_work_len`).
3. #5 `covariance_weighted` (`proposed/covariance_weighted.yaml`): decide whether the scale factor uses `sum w r^2 / (m - n)` and the error for a zero weight.
4. #6 `hessian_fd_from_gradient` (`proposed/hessian_gradient_fd.yaml`): decide whether the result is symmetrised by averaging.
5. #12 `line_search_backtracking` (`proposed/line_search_backtracking.yaml`): decide Armijo only or Armijo and Wolfe; decide the options field for `c1`.
6. #8 `bfgs` (`proposed/bfgs.yaml`): decide the work layout (n by n matrix) and the stop rule; needs #12 and a read of the book (owner adds the source row to `PROVENANCE.md` first).
7. #4 `weights_from_sigma`: decide the error for `sigma <= 0`.
8. #3 `levenberg_marquardt_robust_fd`: decide whether #2 and #3 share one row.
9. #13 `fit_statistics`: decide the owning crate.
10. #7 `nelder_mead_restart`: decide the restart count limit.
11. #9 `lbfgs`: decide after #8 is done.
12. #11 `levenberg_marquardt_scaled`: decide the scaling rule; research needed.
13. #10 `bobyqa`: research needed; no oracle library available.
14. #15 root finding: decide the owning crate.
15. #14 LP and QP: decide Clarabel and the dependency rule.
16. #16 global search: decide the random source.
