Add C replay coverage for the four slice solvers using the existing fixture and detail rules.
Add concurrent calls with per-call callback counters and compare against sequential results.
Verify the Powell mutation is detected, restore the implementation, and run the project gate.
Only the two test files and this required worker record are intended changes.
Read repository rules and C detail helpers; fixture slice counts match the packet. Added both precision replay paths with fresh buffers for null-detail retries and iteration-limit output checks; thread test next.
Both slice replay precisions pass with the required counts; the first replay run finished in 0.05 s. Added per-call thread contexts and bitwise snapshots; checking focused tests and strict lints before the Powell mutation.
Powell-to-Nelder-Mead mutation was detected: replay failed with 17 f64 and 10 f32 differences naming powell; original C implementation restored. Strict lint found the thread runner too long and required separate unsafe call blocks and explicit raw pointers; refactored into scalar/vector helpers.
Strict workspace clippy now passes without lint exceptions. The Powell mutation failed as required and was restored; rerunning focused tests and the complete declared gate next.
Restored focused tests pass: replay 0.04 s and threads 0.08 s, with all original and new counts intact. Gate passed fixture/spec/doc, formatting and strict lint checks and is exercising the workspace; split replay match-arm unsafe blocks for one operation per block.
Verified counts: new f64 148 rows/60 cases/24 error rows, f32 100/46/24; existing replay f64 295/112/36, f32 267/98/36. Workspace tests passed, including replay 0.05 s and threads 0.08 s; gate is building no_std tests.
Gate reached Go staticcheck after all Rust/no_std/docs checks passed, then its default cache was read-only. Final-code clippy and diff checks pass; rerun the unchanged gate with XDG_CACHE_HOME under ignored target/ to permit tool caching.
- 2026-12-02T20:59:33Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-aa0473fca88b4e6aad4fdfcaeded4e60.md.
Cache redirection fixed the environment failure: Go lint reports zero issues, race tests and benchmarks pass, and gate is checking cross builds before final C checks. Implementation remains test-only, 388 added test lines, with no C source or fixture changes.
Complete: unchanged project gate exited 0 with GATE GREEN using XDG_CACHE_HOME under target/; all C smoke (204 checks), embedded, Go and Rust checks passed. Final changes are the two requested test files and this required record; mutation restored, fixture counts and focused timings recorded above.
