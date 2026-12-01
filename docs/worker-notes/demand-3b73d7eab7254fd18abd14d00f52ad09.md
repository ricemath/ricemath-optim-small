# OPTIM-CHOLESKY-SOLVE

Implement `cholesky_factor` and `cholesky_solve` in `src/linalg.rs` as the module doc states: lower triangle only, that operation order, no slice indexing, no allocation. Prove them in `tests/linalg.rs` (replay counts 19 and 4 for f64 and f32, plus the route P cases) and set `spec/linalg.yaml` to `implemented`.

The fixture bound comes from a float mirror of those same steps, including rising `k` on the back substitution, so a fused multiply or a different pivot test would miss the Hilbert and condition-1e12 rows.

Next: write `tests/linalg.rs` so it fails while the items are missing, then write the two functions.
