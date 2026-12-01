Review the existing Hessian row and the reported 748-line budget failure.
Reduce repetition within the authorized file set while preserving the finite-difference method and oracle coverage.
Run focused Rust tests in both feature modes and the repository gate; record results here.
The generated TSV files total 362 lines; their required per-entry rows leave only 38 of the 400 lines for implementation, tests, generator and spec. The generator already reuses formulas.Num, formulas.fn, formulas.hessian, gen_fixtures.ltext and pow2ceil. Verify current behavior, then request a format or budget decision.
Focused Hessian tests passed in both default and no-default-features modes; the full project gate ended GATE GREEN. Recorded the conflicting budget/schema choices in NEEDS_OWNER.json, recommending compact per-case TSV records; no implementation, test, spec or generated data changed in this attempt. Stopping pending owner decision.
