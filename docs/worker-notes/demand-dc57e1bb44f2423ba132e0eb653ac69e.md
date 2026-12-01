Review the existing weighted least-squares row and its source rules.
Reduce the reported 477 added lines to at most 400 while retaining behavior and coverage.
Use existing oracle helpers where appropriate, then run focused tests and the project gate.
Shared Rust solver setup now covers unit-weight equality inside both precision replays; focused tests pass. Next reduce remaining generator duplication and verify the total budget.
Oracle writer reuse and shared test setup bring the row below 400 lines, including generated data; references regenerated successfully. Checking missing-implementation failure, both feature modes, and the full gate next.
Confirmed the tests fail without the weighted function and pass with it in both feature modes. Restored expanded YAML required by the spec checker; Ruff passes and the full gate is running.
Finished: focused tests pass in both modes; missing-function failure confirmed; oracle tables regenerate byte for byte; full gate ends GATE GREEN; total additions are 399 lines including data and these notes.
