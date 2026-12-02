Implement the shared caller-owned C error detail ABI in capi/src/lib.rs.
Read the plan and boundary helpers, then add failing coverage before implementation.
Preserve status codes, move iteration-limit results to output structs, and keep errors local to each call.
Validate with the focused C API tests and tools/gate.sh; document the C rules in AGENTS.md.
Added layout, numeric-presence, UTF-8, panic and concurrent-call tests first; focused compilation fails because the new shared detail type and helpers do not exist yet. Next replace the boundary error path and update precision tests.
Implemented the fixed-layout detail, Fault conversion, UTF-8 copying, limit outputs, and final write helper. Updated both precision test suites for details and null-detail calls; running the focused tests now.
Focused compilation rejected trivial function-pointer casts in tests; replaced them with a typed array. Added the required C error-detail rules to AGENTS.md, and started focused tests plus workspace clippy.
All 21 C API tests pass and workspace clippy is clean. Started the full gate; reviewing the 400-line bound and consolidating shared test coverage before final validation.
Moved fault, panic and concurrency checks into the existing precision macro so both f32 and f64 run them, reducing added lines. Added reason-buffer UTF-8 boundary tests at 127 bytes; the first gate is still running and final focused validation waits for its build lock.
Both precisions now pass 25 focused tests, including panic and four-thread isolation. Kept the diff below 400 added lines using the repository's existing macro layout; awaiting the gate and final lint result.
The gate has passed workspace tests and root no_std tests so far. Final source formatting is unchanged by rustfmt; final gate rerun is queued behind the current cargo lock, with no source changes planned.
Final gate passes Rust tests, lint and documentation so far. Extra capi no-default test command hit the existing host staticlib panic-handler constraint; retrying --lib to test the no_std unit harness without standalone C artifacts.
C API no_std unit harness passes all 21 tests. Both gate runs reached Go staticcheck but could not write its cache outside the sandbox; rerunning the unchanged gate with cache directories under /tmp.
Writable-cache gate rerun again passes fixture integrity, lint, workspace tests and root no_std tests. No implementation issues remain; waiting for the Go checks to complete.
Go staticcheck/golangci-lint report zero issues, and race tests and benchmarks pass. Only the gate's cross-platform Go builds remain; no source edits since the final validation began.
Completed: final tools/gate.sh exited 0 with last line GATE GREEN using writable /tmp caches. Focused C API tests pass 25 with std and 21 in the no_std unit harness; only the two authorized source/doc files and this required note changed.
