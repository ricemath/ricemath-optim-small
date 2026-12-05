I will inspect the existing XLL work and repository requirements, then complete only the authorized XLL and gate changes.
I will verify the harness and lint checks, run the project gate, and record missing platform prerequisites and timings.
The task plan stays fixed; no Git writes, publication, service access, or SDK files will be used.
Reproduced prerequisite test 43 failure (13 skip lines counted as eight Excel lines); separated XLL checks while preserving all existing assertions.
All 57 prerequisite regression tests now pass; the focused XLL build/lint/Wine stages are running with installed platform tools.
Focused XLL static library/build/lint stages passed (4 s, 4 s, 6 s); Wine failed before startup because /run/user/1000 is read-only. Retrying with a checkout-local XDG_RUNTIME_DIR.
A checkout-local XDG_RUNTIME_DIR did not redirect Wine: startup remains blocked by the sandbox read-only runtime path. Full project gate is running; no platform checks were weakened.
Full gate has passed prerequisite regressions, workflow/release/fixture/spec checks, formatting, Rust/C/JavaScript/Python/shell lint, Rust tests/docs, and the no_std build; Go checks are next.
Full gate stopped in Go staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME inside target/task-cache, with no repository gate change.
The local cache override resolved Go linting (zero issues); the rerun is now executing Go race tests and will continue through bindings and XLL stages.
Gate rerun passed Go race tests/cross builds, C smoke (265 checks), WebAssembly build/example, and Python bindings (198 tests); proceeding through Perl, MATLAB, Excel and XLL.
MATLAB tests (7 scenarios) and all four Excel Node tests passed; XLL windows-gnu build passed again and the final cross-build/lint/harness stages are running.
Finished: authorized prerequisite test 43 fix is complete; all 57 regression tests pass and every full-gate stage before Wine passes, including XLL -Werror, clang-tidy and cppcheck.
Full gate exits 1 at Wine startup: wineserver cannot create /run/user/1000/wine/server-2d-688a5fe on the read-only filesystem; GATE GREEN and fresh/kept-prefix harness timings require a Wine-capable host. No checks were bypassed and no Git writes were performed.
