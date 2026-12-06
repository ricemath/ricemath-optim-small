Previously not caught: 22; killed by this row: 14; equivalent: 8.

The counts cover the 22 mutations in the work packet. Locations refer to the
production lines, which this row does not change. The Brent denominator boundary is also equivalent: its zero denominator
prevents acceptance of the parabolic step.

| Equivalent location | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `src/brent.rs:81:18`, `Search<T>::trial` | `>` to `>=` | At a zero interpolation denominator `q`, the strict parabolic-size test fails for either sign of zero (or is unordered for infinite `e`), so the golden fallback overwrites the intermediate values. |
| `src/brent.rs:195:25`, `brent_min` | `<` to `<=` | Finite equal endpoints return `InvalidInput` before the endpoint ordering comparison. |
| `src/golden.rs:86:33`, `golden` | `<` to `<=` | Finite equal endpoints return `InvalidInput` before the endpoint ordering comparison. |
| `src/diff.rs:379:51`, `hessian_fd` | `+` to `*` | Both sample indices are `i`, so the second `set` in `hessian_sample` overwrites the changed first coordinate before the callback. |
| `src/diff.rs:379:51`, `hessian_fd` | `+` to `-` | Both sample indices are `i`, so the second `set` in `hessian_sample` overwrites the changed first coordinate before the callback. |
| `src/diff.rs:380:51`, `hessian_fd` | `-` to `+` | Both sample indices are `i`, so the second `set` in `hessian_sample` overwrites the changed first coordinate before the callback. |
| `src/diff.rs:380:51`, `hessian_fd` | `-` to `/` | Both sample indices are `i`, so the second `set` in `hessian_sample` overwrites the changed first coordinate before the callback, even if division yields infinity or NaN. |
| `src/lm.rs:447:26`, `loss_terms` | `>` to `>=` | At `z = 1` both Huber branches return exactly `(1, 1)` in both float types. |

The remaining fourteen mutations are checked by these regressions (Given / When / Then):

| Location and mutation | Test | Observable criterion |
| --- | --- | --- |
| `covariance.rs:171:32`, `<` to `<=` | `zero_variance_has_zero_standard_error_with_its_sign` | Given signed zero variances, when standard errors are computed, then both zeros and the output tail retain their bits. |
| `diff.rs:110:32`, `||` to `&&`; `diff.rs:172:28`, `||` to `&&` | `richardson_rejects_each_single_nonfinite_sample_and_restores_bits` | Given exactly one nonfinite sample at any of the four calls, when either Richardson API runs, then it returns the error count for the first pair containing a bad sample and restores input bits. |
| `diff.rs:159:20`, `*` to `+` or `/`; `diff.rs:160:10`, `==` to `!=` | `scalar_richardson_samples_scale_with_coordinate_units`; `scalar_richardson_quintic_at_zero_and_nonunit_scale` | Given a fourfold coordinate scaling or a zero coordinate, when a derivative is sampled, then sample coordinates scale fourfold and the exact polynomial derivative meets its bound. |
| `golden.rs:91:24`, `&&` to `||` | `golden_accepts_one_finite_initial_value_on_either_side` | Given exactly one finite initial value, when the initial bracket meets tolerance, then the finite candidate is returned after two calls. |
| `linalg.rs:95:32`, `-` to `+`; `linalg.rs:95:36`, `-` to `+` or `/` | `cholesky_preserves_complete_surplus_rows` | Given complete surplus rows after an exact diagonal matrix, when Cholesky factors it, then every surplus entry remains unchanged. |
| `lm.rs:337:21`, `*` to `/`; `lm.rs:338:25`, `*` to `+` or `/` | `failed_lm_factorization_updates_damping_before_retry` | Given a nonfinite first Jacobian column and a finite second column, when four factorization attempts fail, then the limit counts and caller scratch show the prescribed damping growth. |
| `lm.rs:520:26`, `<` to `<=` | `robust_pass_limit_is_checked_at_equality` | Given a one-pass robust limit and a successful inner fit requiring another outer pass, when the pass limit is reached, then the error reports one pass and four residual evaluations. |

Integration tests above are in `tests/mutants_3_diff_lm.rs`. Their numbers are
exact mathematical cases, not fixture additions. The same file also replays the
existing Cholesky fixtures and checks acceptance of an exact robust workspace.

Validation: cargo-mutants 27.1.0 tested the listed locations using only
`tests/mutants_3_diff_lm.rs` for both compilation and execution
(`-C=--test=mutants_3_diff_lm`, two workers and two jobserver tasks).
All fourteen non-equivalent packet mutations were caught. The location filter
also selected `linalg.rs:95:32`, `-` to `/`, and `lm.rs:337:21`, `*` to `+`;
both were caught, giving 24 tested, 16 caught, eight equivalent survivors,
zero unviable builds and zero timeouts. Each survivor is in the table above.
The unrestricted 762-mutation command was attempted before and after the tests;
its baselines passed, but the sweeps were stopped to fit the session time limit.

The gate passed all stages preceding its final XLL Wine harness, where Wine
failed to create its server directory under read-only `/run/user/1000`.
Consequently this session did not obtain `GATE GREEN`; the final Wine harness
and a complete unrestricted mutation sweep remain unverified.
