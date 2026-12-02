Add C replay coverage for the four slice solvers using the existing fixture and detail rules.
Add concurrent calls with per-call callback counters and compare against sequential results.
Verify the Powell mutation is detected, restore the implementation, and run the project gate.
Only the two test files and this required worker record are intended changes.
Read repository rules and C detail helpers; fixture slice counts match the packet. Added both precision replay paths with fresh buffers for null-detail retries and iteration-limit output checks; thread test next.
Both slice replay precisions pass with the required counts; the first replay run finished in 0.05 s. Added per-call thread contexts and bitwise snapshots; checking focused tests and strict lints before the Powell mutation.
