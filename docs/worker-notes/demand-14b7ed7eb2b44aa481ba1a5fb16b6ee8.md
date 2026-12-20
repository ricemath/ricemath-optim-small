Read the repository rules before inspecting the requested workflow pins.
Update the eleven action references to the exact owner-supplied SHAs and version comments.
Preserve action inputs and prerequisite test fixtures.
Run the prerequisite Node tests and the declared project gate; report the observed results.
The eleven requested action pins are updated; the prerequisite suite passed all 98 tests. The full gate is running. The launcher snapshot advanced HEAD before the diff check, so validation will compare against the original parent.
Validated all eleven SHA/comment replacements against the original base, with every other line in the three workflows preserved. Git confirms the prerequisite test file is unchanged; direct blob comparison was unsuitable for the checkout representation. Gate checks and Rust tests are passing so far.
The gate is still running its no_std Rust checks; no failure has been reported. Waiting for the complete gate result before finishing.
The first gate run passed Rust std/no_std tests and reached Go linting, then staticcheck failed because its default cache is read-only. Retrying the unchanged gate with XDG_CACHE_HOME under /tmp.
The writable-cache retry passed Go staticcheck, golangci-lint and race tests; the gate is continuing through cross builds and language bindings.
Go cross builds and standalone-module tests passed. Ada build and formatting checks passed; the gate is checking Ada lint and proofs next.
