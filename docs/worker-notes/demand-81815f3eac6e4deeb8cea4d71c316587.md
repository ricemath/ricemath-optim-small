I will add regression tests for the 22 listed mutations, keeping production code unchanged.
I will use repository fixtures and exact mathematical cases, and document equivalent mutations.
I will check the available mutation runner, run focused tests, and finish with tools/gate.sh.
The mutation runner is installed and found 762 mutations; I started it with two workers to obey the repository CPU limit.
Boundary cases include signed zero, one nonfinite Richardson sample, surplus matrix rows, and damping after rejected LM steps.
Added the integration regressions and started focused tests; existing Brent tests already exercise the equal-step boundary.
The Hessian diagonal mutations change a value overwritten before the callback, while endpoint-order ties are rejected before sorting.
The first focused build rejected a non-exhaustive Options initializer; I changed it to update Options::default() and reran.
The gate prerequisite tests passed; the full gate is running. The baseline mutation sweep currently confirms the endpoint-sort tie is missed.
Added tests for the robust outer-pass limit and repeated failed LM factorization, using caller-owned scratch to observe damping retries.
All initial integration tests passed; production source remains untouched.
Nine tests passed, including damping growth and the robust pass-limit equality. Added a coordinate-unit scaling check to distinguish otherwise accurate Richardson step mutations.
The unrestricted sweep is expensive (762 mutations rebuilding all integration tests); I am verifying the listed mutations with the new integration suite and existing private unit tests first.
Recorded seven code-equivalent mutations and mapped the other fifteen to observable regressions in the report.
Added a private Brent test for both signs of a previous step exactly at tolerance; no production line changed.
The focused mutation run and gate are still building; direct regression tests had passed before the final scaling and Brent additions.
Waiting for mutation and gate builds; the report and all tests are now written, with 264 lines in the new test/report files.
The focused mutation baseline passed. Started the requested final unrestricted sweep on the completed tests, using two workers under the repository CPU rule.
- 2026-12-06T15:36:55Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, src/brent.rs, tests/mutants_3_diff_lm.rs.
Both mutation sweeps and the gate remain active; no new failures have been reported, but rebuilds are slow.
The gate completed its Rust test build in five minutes; the final unrestricted mutation baseline passed.
Stopped the 762-mutation final sweep because its observed rebuild rate exceeds the session limit; prioritizing all listed mutation verdicts and a completed gate.
All 10 integration tests, 24 private unit tests, and current clippy passed. The gate's workspace tests passed, but wasm rustdoc failed to locate the C API crate artifact.
Investigating a validation-only toolchain environment workaround; protected production and build files remain unchanged.
Testing the wasm doctest with Cargo compiler-wrapper settings cleared through environment variables; this changes no repository configuration.
Structured mutation outcomes show several infrastructure-unviable builds, three caught Richardson mutations, and one expected equivalent Hessian survivor so far.
Checking compiler invocation details to separate toolchain artifact failures from mutation test results.
The wasm doctest passes with compiler-wrapper settings cleared. Restarted the full gate with that environment-only workaround.
The gate is rerunning after successful isolated wasm doctest validation; the focused mutation run continues through the expected Hessian equivalents.
- 2026-12-06T15:42:24Z launcher: no commit for 60 s; 811 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, src/brent.rs, tests/mutants_3_diff_lm.rs.
Started an exact 22-mutation rerun with one worker and cleared wrapper settings to avoid infrastructure-unviable parallel builds.
- 2026-12-06T15:43:56Z launcher: no commit for 60 s; 904 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, src/brent.rs, tests/mutants_3_diff_lm.rs.
The restarted gate passed lint checks again and is rebuilding workspace tests with the validation workaround; exact mutation rerun is active.
The first focused sweep ended with 7 caught, 3 equivalent survivors, and 14 infrastructure-unviable builds; the serial rerun confirmed the golden endpoint-order equivalent.
The serial rerun exposed a locator mistake: Brent line 81 is the interpolation-denominator sign, not the previous-step test. At q=0 the strict acceptance test fails either way, so it is equivalent.
Corrected the report to 14 killable and 8 equivalent mutations, and removed the unrelated Brent test; src is unchanged.
No further source changes are needed. The retry covers infrastructure-unviable cases and the gate is still running workspace checks.
Direct mutation output showed cargo-mutants narrows only the test phase with trailing arguments, while its build phase still compiles every test. Restarted with --cargo-arg=--test=mutants_3_diff_lm so both phases compile only the targeted integration suite.
The gate's workspace tests passed again. Waiting for the remaining gate stages and the mutation run that now narrows both build and execution.
- 2026-12-06T15:49:41Z launcher: no commit for 60 s; 1248 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
The narrowed run now catches golden's one-finite-value mutation, zero-variance rejection, and Richardson's one-nonfinite-sample mutation; both endpoint sorting and Brent denominator survivors match the report.
- 2026-12-06T15:51:17Z launcher: no commit for 63 s; 1344 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
Focused mutation verification completed: 24 tested, 16 caught (14 packet mutations plus two adjacent variants), exactly 8 documented equivalent survivors, no unviable builds or timeouts.
The full unrestricted sweeps were attempted and their baselines passed, but were stopped for the session limit; that limitation is recorded in the report.
- 2026-12-06T15:52:51Z launcher: no commit for 60 s; 1438 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
The gate passed no_std host tests, documentation, and the microcontroller build; it has reached Go and the binding checks. New tests also passed in no_std mode.
- 2026-12-06T15:54:28Z launcher: no commit for 63 s; 1535 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
The gate reached Go linting and failed because Staticcheck tried to write a read-only external cache. Restarted with XDG_CACHE_HOME under target/gate-cache so cache writes stay in the checkout.
All packet mutation outcomes are already verified; eight survivors are documented equivalents.
Checked the structured final mutation outcomes against the report: every survivor's exact location is documented; totals are 24 tested, 16 caught, 8 equivalent, no unviable or timeout results.
- 2026-12-06T15:56:33Z launcher: no commit for 60 s; 1660 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
The final gate rerun passed linting and is compiling workspace tests after restoring the original Brent source; caches now write under target/.
The final gate rerun passed both Rust test modes, doctests, documentation, and the microcontroller build and is now retrying Go linting with writable caches.
- 2026-12-06T15:59:07Z launcher: no commit for 60 s; 1815 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
Go linting now passes with zero issues using the writable cache; the gate has reached race tests, benchmarks, cross-builds, and binding validation.
Go race tests and benchmarks passed. The gate is running the six cross-build targets before continuing with C, WebAssembly, and language bindings.
Cross-build validation is still active with no new errors; all new tests and focused mutation checks are complete.
- 2026-12-06T16:02:46Z launcher: no commit for 60 s; 2033 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
About five minutes remain. The gate stopped in Go cross-compilation because the filesystem ran out of space; I will remove disposable build artifacts inside target/ and retry using warmed caches.
Removed only disposable target/ incremental and abandoned mutation artifacts, preserving the completed structured mutation results. The checkout has ample disk space, so the gate retry redirects temporary compilation directories into target/gate-tmp as well.
- 2026-12-06T16:04:49Z launcher: no commit for 60 s; 2156 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
Confirmed /tmp is a nearly full tmpfs while the checkout has ample space; temporary compilation is now explicitly redirected into target/ for the final gate retry.
Redirecting temporary compilation fixed the space failure: Go cross-builds, C smoke tests, and static/shared C examples passed. The gate has reached WebAssembly and remaining language bindings.
- 2026-12-06T16:06:54Z launcher: no commit for 62 s; 2281 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
WebAssembly checks, all 198 Python tests, all 509 Perl tests, and MATLAB linting passed; the gate is in its final native/add-in checks.
MATLAB/Octave tests and all 19 Excel Node tests passed. The gate is completing add-in/native packaging checks; source remains unchanged and the row totals 339 lines including notes.
- 2026-12-06T16:07:56Z launcher: about 60 s to the time limit of 40 minutes; 2343 s elapsed. Files changed so far: docs/mutants/3-diff-lm.md, docs/worker-notes/demand-81815f3eac6e4deeb8cea4d71c316587.md, tests/mutants_3_diff_lm.rs.
Final: all tests and the report are written; focused verification caught all 14 killable packet mutants and documented all eight equivalents. The gate passed every preceding stage but its final Wine harness failed because /run/user/1000 is read-only; no GATE GREEN was obtained. The unrestricted 762-mutation sweeps remain incomplete.
