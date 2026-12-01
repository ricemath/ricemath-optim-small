Review the existing weighted least-squares row and its source rules.
Reduce the reported 477 added lines to at most 400 while retaining behavior and coverage.
Use existing oracle helpers where appropriate, then run focused tests and the project gate.
Shared Rust solver setup now covers unit-weight equality inside both precision replays; focused tests pass. Next reduce remaining generator duplication and verify the total budget.
