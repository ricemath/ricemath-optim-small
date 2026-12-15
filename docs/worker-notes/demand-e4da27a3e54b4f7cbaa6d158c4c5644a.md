Port the golden-section module to the existing generic Ada library.
Read the plan and shared Ada support, then write failing tests before the implementation.
Replay fixture rows in both precisions and port relevant Rust behavior tests.
Run focused Ada tests and the declared repository gate; keep changes within the row limits.
Read the existing Ada replay and Rust/Go golden tests; added both-precision fixture and behavior tests before the port.
The first test build fails because Generic_Golden is absent, after correcting Ada test syntax; implementing the package next.
Implemented the generic golden package and ordered option checks. The focused build exposed style issues; corrected them and ran the AUnit suite.
