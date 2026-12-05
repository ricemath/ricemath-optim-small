I will reproduce the reported XLL include-check failures and make the smallest source correction.
I will read the repository plan and provenance rules before inspecting implementation files.
I will run the focused XLL checks and the declared project gate, preserving the assigned branch.
Reproducing the exact clang-tidy command; both files already include stddef.h after Windows headers, so I will test putting the standard header first.
Moved stddef.h before all Windows headers in both XLL translation units. Focused clang-tidy passes; the full gate has passed initial regression, fixture, spec, Rust lint and C lint checks.
Focused clang-tidy completed successfully with LLVM 21.1.8. Workspace tests and doctests passed; the gate is now running no_std and cross-language checks.
Full gate stopped at Go staticcheck because its default cache is read-only. Rerunning with writable process-local XDG and golangci cache paths under target/; source checks remain unchanged.
The rerun reached Go static analysis with writable caches after repeating the earlier checks successfully. No additional source changes were needed.
Go static analysis reported zero issues and Go race tests passed. The full gate is progressing through cross builds; waiting for binding and XLL checks.
C smoke (265 checks), Python (198 tests), Perl (509 tests), Octave, and all 10 Excel Node tests passed. The gate reached the XLL Windows cross-build; remaining checks are XLL analysis and Wine harness.
XLL cross-build, clang-tidy and cppcheck passed. Wine failed before loading the harness because /run/user/1000 is read-only; rerunning with a writable XDG_RUNTIME_DIR under target/.
Final full gate rerun uses writable cache and runtime directories only as environment variables; repository configuration is unchanged.
Final result: moved stddef.h first in both XLL files; cross-build with warnings as errors, clang-tidy, cppcheck and all preceding gate checks pass. The gate cannot reach GATE GREEN here: Wine attempts to create its server directory under read-only /run/user/1000 even with writable XDG_RUNTIME_DIR and TMPDIR. The Wine UDF harness remains for the factory environment; no source work remains.
