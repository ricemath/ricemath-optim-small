Mutants not caught before this row: 25; killed by this row (by hand analysis, cargo-mutants not re-run): 21; listed as equivalent: 1; not killed: 3.

Equivalent mutants of `src/lm.rs`:

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `loss_terms`, line 447, col 26 | `z > T::ONE` to `z >= T::ONE` | At `z == 1` the Huber branch gives `2 * sqrt(1) - 1 = 1` and weight `1 / sqrt(1) = 1`, the same bits as the `Linear | Huber` branch `(z, 1)`. |

Not killed (reported, not equivalent in general):

| Location | Mutation | Reason |
|---|---|---|
| `run`, line 337, col 21 | `mu * nu` to `mu / nu` | Seen only when `step` returns false, i.e. Cholesky fails with `mu > 0`. `mu` starts at `1e-3` times the largest diagonal of `J^T J`, so no input tried (rank-deficient and slowly converging problems) made `a + mu I` fail. With `mu == 0` the result is the same bits. |
| `run`, line 338, col 25 | `TWO * nu` to `TWO + nu` | Same path: `nu` changes only `mu` after a failed Cholesky. |
| `run`, line 338, col 25 | `TWO * nu` to `TWO / nu` | Same path. |

The mutant `mu * nu` to `mu + nu` at line 337 is killed by the test with `mu == 0` (`failed_factorization_with_zero_damping_stays_failed`).
