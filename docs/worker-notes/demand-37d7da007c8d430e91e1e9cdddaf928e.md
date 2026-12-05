Implement the remaining MATLAB slice, buffer and callback bindings within the named paths.
Write shape and callback tests before implementation; preserve C ABI validation and error details.
Regenerate wrappers from the header and run focused checks followed by the project gate.
Keep all work local; the launcher handles commits and publication remains forbidden.
Tests written first; current wrappers are absent. Next generate slice thunks and guarded callbacks.
Generated all wrappers and callback adapters; implementing input validation before compiling.
Focused tests exposed covariance rounding; C lints exposed redundant generated casts. Correcting both, then running the full gate.
All 25 Rust-bit checks and callback propagation now pass; full gate running, checking empty and single vectors.
Gate stopped at generator complexity lint; refactoring generated-code setup without changing behavior.
Generator complexity refactored into bounded helpers; checking configured Ruff and nested-function naming.
Configured MATLAB and Python lints pass; added row-vector single-precision and invalid-callback edge checks.
Rust tests, docs and configured lints passed; full gate continues through cross-target and language bindings.
Full gate hit read-only staticcheck cache; rerunning with XDG and Go lint caches under target/.
- 2026-12-05T00:42:28Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-37d7da007c8d430e91e1e9cdddaf928e.md, matlab/generated/+ricemath/+optimsmall/bracket_min.m, matlab/generated/+ricemath/+optimsmall/brent_min.m, matlab/generated/+ricemath/+optimsmall/cholesky_factor.m, matlab/generated/+ricemath/+optimsmall/cholesky_inverse.m, matlab/generated/+ricemath/+optimsmall/cholesky_logdet.m, matlab/generated/+ricemath/+optimsmall/cholesky_rank1_update.m, matlab/generated/+ricemath/+optimsmall/cholesky_solve.m, matlab/generated/+ricemath/+optimsmall/correlation.m, matlab/generated/+ricemath/+optimsmall/covariance.m, matlab/generated/+ricemath/+optimsmall/covariance_unscaled.m, matlab/generated/+ricemath/+optimsmall/derivative_richardson.m.
Writable caches resolved the Go check; race tests pass and cross builds are running.
Full gate reached MATLAB; restoring the required blank after the test function, then rerunning.
Final: all wrappers, edge tests and generator checks pass; full gate exits zero with GATE GREEN.
