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
