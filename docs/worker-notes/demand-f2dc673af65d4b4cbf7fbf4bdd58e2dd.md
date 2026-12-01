Will inspect retained Cholesky implementation and tests against the module contract.
Will repair product code within the assigned linalg files and preserve fixture provenance.
Will run focused Rust tests, no-default-features checks, and the declared project gate.
Confirmed the retained source is only a stub; focused tests fail on missing Cholesky imports.
Implementing the documented column order and forward/back substitution without indexing or allocation.
Implemented both public functions; all eight focused tests pass, including 19 success and 4 error rows per float type.
Added size-overflow and unchanged-memory checks for invalid dimensions; starting the complete project gate.
Complete: the full gate exited zero and ended GATE GREEN; default/no-default-feature tests, docs, lint, fixture integrity, and microcontroller build passed.
Final review confirms product changes in src/linalg.rs, only the status change in its spec, retained tests with added input edge cases, and the required worker notes; protected files are unchanged.
