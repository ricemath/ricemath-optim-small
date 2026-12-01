Repair the weighted LM oracle generator post-check findings within the assigned file set.
Read the project plan and provenance before editing; preserve the weighted LM API and generated data semantics.
Reduce helper count by reusing existing oracle utilities, correct typing, then run focused tests and the project gate.
Reproduced all 17 pyright errors; consolidated reference helpers and reused eig_range and pow2ceil. Checking the repaired generator and regenerated oracle rows next.
Regenerated both precision tables; all three focused weighted LM tests pass with and without default features. Pyright and Refurb pass; resolving a typing-only import warning before the full gate.
All reported lint tools pass: Pyright, Ruff, Vulture, and Refurb. Generator now has seven functions and no lambdas; it reuses existing oracle helpers.
Full tools/gate.sh completed with GATE GREEN, including both Rust feature modes and the microcontroller build. Final generator rerun reproduced both data tables byte for byte; repair complete.
