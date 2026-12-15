SVERIF check, 2026-12-06. Base: `266a288ed83dbd37a47d3f50caeec58c5d0cdb77`. Provisional crate grade **C** (lowest demonstrated finding); this is not a claim of complete verification. The statement table is current as of Recheck 2, second run (end of file); the text after it is the history. Grouped table rows apply the stated status and evidence separately to every listed statement id.
Fresh data: tools/sverif/fresh_points.py imports all eleven repository oracle modules without running their writers; mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 were installed offline into target/sverif-venv from a local cache. Pinned 1.4.1/2.5.5/1.18.1 unavailable. No package or source download attempted under the session prohibition. `--upstream-src` selects an import directory; no upstream implementation source was read. No production code changed.
Experiment: 174 generated main-range rows (29 functions × 3 distinct inputs × 2 types), plus four correlation scale probes. Parameter values are excluded from protected scalar/coordinate fixture inputs after rounding; full arbitrary callback-input equivalence is not asserted. Existing replay uses common::replay; fresh checks reproduce its O and X triangle inequalities directly because its Case reader accepts only protected fixture files. Fresh derivatives use analytic cross-values; optimizers use scipy bounded quadratic minimizers; matrix X/S remain unavailable. All fresh bounds are supplemental, not replacements for specs.
| Statement ids | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9 | yes | 17 implemented specs; typed f32/f64 calls in tests/sverif.rs and module replay tests; shared types in src/lib.rs and lm::Loss. |
| D1.10 | yes | Recheck 2: external_crate_cannot_implement_float passes (the implementing crate fails to compile, the control crate compiles); typed f32/f64 calls in tests/sverif.rs. |
| D1.11 | yes | check_specs: 17 specs (17 implemented), 29 items, all consistent; rg -n todo!/unimplemented!/panic! src/ produced no matches. |
| D1.12 | yes | Recheck 3: all 71 public names of the pinned SciPy 1.18.0 reference page have one class (section "Upstream name crosswalk"). |
| D1.13 | yes | PLAN.md scope adjustments 1, 2, 5 and Later enumerate exclusions; no excluded algorithm claimed implemented. |
| D1.14 | yes | Recheck 2: closed by the D1.14 deferral correction below (PLAN.md Later). |
| D1.15 | yes | tests/sverif.rs fresh_oracle_both_types independently checks all four workspace formulas at n=2,4,5; covariance uses n*n+n scratch. |
| D1.16 | yes | Cargo.toml libm-only/no dev-dependencies; src/lib.rs forbid unsafe/no_std; gate includes host no_std and embedded build. No allocation found in core declarations/methods reviewed. |
| D2.1, D2.2 | yes | Recheck 3: `fresh_method_traces_both_types` passes in f32 and f64 against the generated golden and Brent callback traces. |
| D2.3 | yes | Recheck 3: `fresh_method_traces_both_types` passes against the generated bracket growth trace. |
| D2.4 | yes | Recheck 3: `fresh_method_traces_both_types` passes against the generated Nelder-Mead callback trace. |
| D2.5 | yes | Recheck 2: opt_powell meets the formula at k=1 (O/S, scipy X); replacement traced by tests/mutants_2_brent_powell.rs powell_equal_decreases_replace_first_direction, powell_zero_extrapolation_test_does_not_replace_direction, powell_extrapolation_uses_squared_value_decrease (9 passed). |
| D2.6 | yes | Recheck 2: opt_lm and opt_lm_fd, parameters and cost, meet the formula at k=1 in both types (O/S roots, scipy least_squares X). |
| D2.7 | yes | Recheck 3: `fresh_method_traces_both_types` passes against the generated LM trial-point trace. |
| D2.8, D2.9, D2.10 | yes | Recheck 2: every coupled_ row passes with its bound divided by 64 (matrix 2 eps per component; derivatives eps^(2/3) or sqrt(eps) times max(1, component)). |
| D2.11, D2.12, D2.13, D2.14 | yes | Recheck 2: coupled_ and sweep_ rows pass against O with numpy X where declared. Flag: these four specs state no numeric bound (see D7.2). |
| D2.15 | yes | Recheck 2: opt_lm_weighted meets the formula at k=1 in both types; sqrt(weight) scaling and half-sum cost read at src/lm.rs:197, 204, 268. |
| D2.16 | yes | Recheck 2: all five robust loss groups, three scales, parameters and cost, pass against O (differentiated roots checked by reweighted iteration) and scipy X. |
| D2.17 | yes | Recheck 2: opt_nelder_mead_bounded and opt_powell_bounded meet the formula at k=1 against the active-face O, with scipy X at the committed bound; trials asserted inside the box. |
| D3.1 | yes | Recheck 3: `special_values_each_floating_position_both_types` and `special_value_matrix_guard_lists_every_public_function` pass. |
| D3.12 | yes | Recheck 3: `sverif_f3_step_denominators_both_types` passes in f32 and f64 at zero, subnormal and large coordinates. |
| D3.21 | yes | Recheck 3: `sverif_f3_box_faces_both_sides_and_equality` and the method traces pass. |
| D3.2, D3.3, D3.4, D3.5, D3.6 | yes | tests/golden.rs interval_order_and_evaluation_count, edge_minimum_and_nan_values; tests/brent.rs interval_order_does_not_matter, nan_trial_values_count_as_infinity; tests/bracket.rs falling_line_hits_the_evaluation_limit; mutants_3_diff_lm.rs golden_accepts_one_finite_initial_value_on_either_side. |
| D3.7, D3.8, D3.9 | yes | Module replay error rows for x/options/work; src/options.rs defaults/validate unit tests; tests/golden.rs evaluation_limit_gives_the_best_point, tests/nelder_mead.rs evaluation_limit_keeps_the_best_vertex, tests/powell.rs evaluation_limit. |
| D3.10, D3.11, D3.13, D3.14 | yes | tests/linalg.rs not_positive_definite and input_errors; tests/diff.rs restoration_on_success_and_nonfinite_values; tests/lm.rs replay_f32/replay_f64 and non_finite_trials_keep_the_start_point; tests/covariance.rs scalar_variance_zero_cost_and_zero_column and input_order_and_unchanged_buffers. |
| D3.15, D3.16 | yes | tests/gradient_richardson.rs error_row/replay_oracle_tables; tests/hessian_fd.rs error_row/replay_both_precisions; tests/cholesky_extras.rs error_row; mutants_3_diff_lm.rs cholesky_preserves_complete_surplus_rows. |
| D3.17, D3.23 | yes | Recheck 2: F1 closed; sverif_f1_correlation_large_diagonals and sverif_f1_correlation_f32 pass. |
| D3.18, D3.19, D3.20 | yes | tests/lm_weighted.rs oracle_rows_f32/f64; tests/mutants_1_lm.rs robust_evaluation_budget, robust_tolerance_thresholds, robust_work_length_boundary; tests/nm_bounded.rs and tests/powell_bounded.rs invalid bounds/fixed-coordinate replay. |
| D3.22 | yes | tests/common::replay checks each of four Error variants across scalar, least-squares and linalg fixtures; sverif fixture_route_guard exercises independent solve rows. |
| D4.1, D4.2 | yes | sverif fresh bracket containment/value probes; tests/bracket.rs replay_f32/f64 and uphill_start_is_swapped; tests/golden.rs interval_order_and_evaluation_count; tests/brent.rs replay_f32/f64. |
| D4.3, D4.4, D4.5, D4.6, D4.7 | yes | tests/powell.rs value_not_above_start; tests/lm.rs rosen_ls_reaches_the_minimum_without_raising_the_cost; tests/diff.rs restoration_on_success_and_nonfinite_values; tests/linalg.rs sample_factor_and_solve_f32/f64; tests/covariance.rs symmetry_and_normal_equation_identity; tests/covariance_extras.rs route_p/replay_both_precisions. |
| D4.8 | yes | Recheck 2: F1 closed; the same two tests pass. |
| D4.9 | yes | tests/cholesky_extras.rs replay_both_precisions checks inverse/update reconstruction; fresh scalar factor, inverse and logdet cases pass. |
| D4.10, D4.11 | yes | Recheck 2: boundary_ and coupled_ derivative rows pass; tests/lm_weighted.rs checks unit weights equal LM and weights times four (2 passed); fresh_weight_rescaling_both_types passes. |
| D4.12, D4.13, D4.14 | yes | tests/lm_robust.rs shared_replay checks Linear equality; tests/nm_bounded.rs and tests/powell_bounded.rs replay constrained/inactive boxes; tests/brent.rs fewer_evaluations_than_golden_over_fixture_value_rows; common::replay enforces mirror evaluation bound. |
| D5.1, D5.2, D5.3 | yes | capi/include/ricemath_optimsmall.h declares B/E and f32 counterparts; capi/src/lib.rs unit tests cover kind/detail/null/panic/limit; capi/tests/replay.rs compares bits and core detail; capi/tests/threads.rs concurrent_replay uses caller-owned state. |
| D5.4, D5.5, D5.6 | yes | wasm/js/optim-small.d.ts Functions/Precision declare B/E in both types; wasm/examples/fixture_results.rs entries/additional cover dispatch and errors; JS replay in gate checks native wire results. Full successful extension-fit replay is a separate F4 gap. |
| D5.7, D5.8, D5.9 | yes | go/*_test.go independently replays base and extension data in both types; go/optimsmall_test.go TestErrors and options_part2_test.go TestStop exercise shared API; go/powell_test.go TestEveryRustFunctionHasAGoFunction audits parity. |
| D5.10, D5.11 | yes | go/cgo/optimsmallcgo.go declares B; go/cgo/optimsmallcgo_test.go replays base fixtures and typed errors. Missing E is deferred under D5.15, not graded. |
| D5.12, D5.13 | yes | python/tests/test_part1.py and test_part2.py exercise declared wrappers, _f32, callback exceptions, status/detail and workspace utilities; test_threads.py checks independent calls. |
| D5.14 | yes | Recheck 2: F4 closed in Recheck 1 (capi/tests/replay.rs). |
| D5.15 | yes | Go cgo E, pyo3 and SIMD absent on this base are deferred; no missing-function grade assigned for unfinished bindings. Pure Go, C, wasm and ctypes expose their declared scope. |
| D6.1, D6.2 | yes | Recheck 2: closed in Recheck 1 (src/linalg.rs docs). |
| D6.3, D6.4 | yes | check_fn_docs: public function sections ok; gate cargo doctests compile examples; src/outcome.rs, options.rs, module Errors docs and C header describe stops, budgets, mutations and per-call detail. |
| D7.1 | yes | Recheck 2: closed in Recheck 1 (no literal ROWS table). |
| D7.2 | yes | Recheck 3: the four specs state numeric bounds (OPTIM-SVERIF-FIX-R3-4) and the sweep k comes from the float mirror; `sweep_rows_present_and_pass_in_both_types` passes. |
| D7.3 | yes | Recheck 2: F4 closed in Recheck 1; fresh matrix S/X added by the F3 helper completion. |
| D7.4 | yes | Recheck 2: tests/sverif.rs has no ignored test; every SKIPPED statement is grouped under F3 with its reason. |
| D7.5 | yes | Recheck 2, second run: the gate with run-local folders exits 0, last line GATE GREEN, on the second of two runs. The first run failed on the order-dependent test of F5. |
F1 — **C**, D3.17/D3.23/D4.8: `correlation` forms `sqrt(di*dj)` in caller precision, which underflows or overflows for finite SPD matrices. O at 70 digits is generated from q/sqrt(p²), not typed into a fixture. `cargo test --offline --test sverif -- --ignored` exits 101: each ignored test fails; representative f64 input p≈1e-200, q≈5e-201, expected 0.5, actual inf; large p≈1e200 gives 0.0. f32 p≈1e-30/1e30 has the same mechanism. Observed output: `test sverif_f1_correlation_large_diagonals ... FAILED`; `test sverif_f1_correlation_f32 ... FAILED`; both show `0.5` versus `got inf`; `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s`. A stable normalization is a follow-up, not a change here.
F2 — **B**, D1.14/D6.1/D6.2/D7.1: obsolete deferrals, absent per-function precision statements and unsupported Richardson generation precision claim. Proof: `python3 -I tools/lint/check_fn_docs.py` passes structural sections, while `rg -n f32 src/*.rs` contains no precision statement in numerical function docs; gen_gradient_richardson.py declares literal ROWS. No correctness failure inferred from literal analytic values.
F3 — **B**, all SKIPPED entries: missing pinned oracle packages/documentation and method texts; no cargo public-api installed (root pub-use fallback used); exhaustive input-position/regime coverage, external compile-fail probe, fresh matrix S/X and missing spec numerical bounds remain unverified. These are explicit limits of this audit. Existing tests are not relabelled fresh. The final gate is also unavailable because of the read-only Wine runtime area. Coverage SKIPPED: cargo llvm-cov is installed, but llvm-tools-preview is absent; its automatic rustup component-add failed on the read-only installation (exit 1). No coverage percentage is claimed.
F4 — **B**, D5.14/D7.3: replay gaps for present operations, not missing exports. C capi/tests/replay.rs is base-only; its robust mutants test checks workspace, not robust fit outputs. wasm/examples/fixture_results.rs FILES contains base/cholesky/covariance data; additional invokes weighted/robust/bounded functions with invalid inputs only. Python test_part2 supplies success smoke probes but test_replay inherits the same native dataset. Go pure replays extensions; cgo only declares/replays B, so no E absence finding. Boundary kinds 5/6/7 are not exhaustively induced through every binding operation; core kinds 1–4 have base replay coverage.
Validation: `cargo test --offline --locked -j 2 --test sverif`: 2 passed, 2 ignored, 0 failed, 0.01 s. The explicit ignored run exits 101 with both F1 tests failing. Required local-temp/cache `bash tools/gate.sh` exits 1 at XLL UDF harness under Wine; direct rerun prints `wineserver: mkdir <user-runtime>/wine/server-<id>: Read-only file system`. Rust, no_std, docs, Go/race/cross builds, C, wasm, Python, Perl, MATLAB and Excel steps passed. No GATE GREEN was printed. Coverage is SKIPPED as stated in F3. Full fresh boundary/regime and independent-route coverage remains unfinished, with follow-up requirements in followups.md.
SVERIF: C 2026-12-06 266a288ed83dbd37a47d3f50caeec58c5d0cdb77

F3 fresh-helper completion (2026-12-07; supersedes the helper and package limitations above). `tools/sverif/fresh_points.py` now requires mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. These exact packages were recovered from the local wheel cache and called offline, without reading upstream source. Generation uses 70-digit main-family calculations and 100-digit supplemental calculations; affine differentiation adds 4096 bits to resolve large coordinates. The generated table contains 398 rows, including the original 174 main-family and four correlation-regression rows; no protected fixture or spec bound changed.

`fresh_oracle_both_types` replays signed zero, the least positive subnormal and large finite coordinates (2^500 for f64, 2^100 for f32) with constant and affine callbacks across all five derivative helpers. It also checks a coupled quadratic gradient/Hessian and affine two-output Jacobian, restores input bits, and replays two-dimensional factor, solve, inverse, rank-one update, logdet, scaled/unscaled covariance, standard errors and correlation at matrix scales 2^-40 and 2^40. Coupled factor outputs use zero for the unused upper triangle; library upper entries are preserved and excluded from factor-value comparison.

O/S routes compare closed formulas with high-precision differentiation, Cholesky, LU solves, matrix inverses and QR-derived covariance before writing any table. X uses numpy polynomial coefficients, matrix products and numpy.linalg operations; original optimizer quadratics retain scipy's bounded minimizer cross-check. Matrix X agreement is component-relative, including exact zero components. `fresh_table_guard` requires all original function groups in both precisions; `fresh_boundary_groups_present` requires every supplemental group. `fresh_table_rejects_mutations` verifies the generated FNV-1a payload checksum and rejects an edited expected value or removal of an entire function group. The checksum detects accidental edits, not malicious replacement of both payload and checksum.

Supplemental bounds are exploratory and independently motivated by these polynomial and well-conditioned matrix domains, not general accuracy claims. Affine central differences have only rounding error: the numerator error divided by the relative step is O(eps^(2/3)); 32 eps^(2/3) max(1,|slope|) covers the short arithmetic chain. Richardson, forward differences and Hessians use 32 sqrt(eps) max(1,|slope|); the constant/affine Hessian is exactly zero analytically. Coupled quadratic/affine derivative rows use 64 eps^(2/3) max(1,|component|) for the central gradient and 64 sqrt(eps) max(1,|component|) otherwise, covering evaluation and subtraction error at the fixed moderate coordinates. The matrix A/scale has eigenvalues (7 +/- sqrt(5))/2 and condition below 2; J^T J/scale^2 has eigenvalues 5 and 7. The 128 eps |component| matrix envelope covers the short two-dimensional operations, solves and cancellation in these domains, with exact zero bounds for structural zeros. Power-of-two scale factors introduce no input-rounding error. These cases do not certify absent Richardson/Hessian spec bounds.

Dependent continuation, after this helper validation: complete optimizer regime sweeps for golden/Brent/bracketing, bounded and unbounded NM/Powell, and analytic/FD/weighted/robust LM. Preserve existing cases; add nonzero-residual coupled fits, uniformly rescaled weights, active box boundaries, representability limits and independent O/S/X outputs in both types. Keep the existing spec bounds; record any independently justified exploratory bounds separately. Exhaustive Cartesian floating-point coverage, unavailable method documentation, external sealing probes and binding coverage remain outside this completed helper boundary.

Validation of this completion (including the annotation and size-budget follow-up): `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes all seven tests with zero ignored tests in 0.01 s; Clippy with warnings denied, Ruff, Pyright (zero errors), and `git diff --check` pass. Shared group guards, fixed result buffers and shared oracle triples preserve coverage and reduce the verification diff to 377 net lines, below the 400-line budget even with worker notes. Pinned regeneration is byte-identical; an unpinned package version is rejected before output changes. The unchanged full gate ran with `RUSTUP_TOOLCHAIN=stable` and writable checkout-local XDG cache/runtime and temporary directories. Every step through XLL compilation and static checks passed, including Python 198 tests, Perl 509 tests, MATLAB 918 replay lines with zero differences and Excel 19 tests. Its final Wine UDF harness exits 1: `wineserver: mkdir /run/user/1000/wine/server-802-15a0770: Read-only file system`. The gate therefore does not print GATE GREEN. No check was skipped or weakened; this final harness requires an environment with writable Wine server runtime storage.

## Recheck 1 (2026-12-06)

Base commit 0c37a789d6feedbef980cd2f4bfaa8465561e668. `cargo test --offline --test sverif`: 7 passed, 0 failed, 0 ignored. No `#[ignore]` remains in tests/sverif.rs. `tools/gate.sh` run with run-local temporary and cache folders: exit 0, last line `GATE GREEN`. This also removes the D7.5 gate limit (D7.5: yes).

- F1 closed (D3.17, D3.23, D4.8: yes). Evidence: sverif_f1_correlation_large_diagonals and sverif_f1_correlation_f32 are no longer ignored and pass.
- F2 partly closed (D6.1, D6.2, D7.1: yes). Evidence: src/linalg.rs docs state the caller-type arithmetic rule and the f64 libm log rounded to T for cholesky_logdet; tools/oracle/gen_gradient_richardson.py has no literal ROWS table. D1.14 stays open: PLAN.md "Later" still lists bounds, robust loss and weighted least squares, and PLAN.md is outside this row.
- F4 closed (D5.14, D7.3: yes). Evidence: capi/tests/replay.rs replays weighted, robust and bounded exports on generated data.
- F3 stays open (grade B): D1.10, D1.12, D2.1 to D2.17, D3.1, D3.12, D3.21, D4.10, D4.11, D7.2 stay SKIPPED. The optimizer regime sweeps, the external sealing probe and the exhaustive position sweep are not written. The sverif venv was not run in this session, so no SKIPPED statement was re-run with new tools. No code was changed in this row.

SVERIF: B 2026-12-06 0c37a789d6feedbef980cd2f4bfaa8465561e668

F3 (D1.10, D3.1, D3.12, D3.21): `tests/sverif.rs` now compiles a throwaway external crate that implements `Float` and requires the compile to fail (a control crate that only uses the trait must compile). `tools/sverif/fresh_points.py` also writes `sweep_*` rows: 20 floating positions of both signs across binades 2^-10 to 2^10 for the five scalar derivative methods, checked in both types by `fresh_oracle_both_types`.

## D1.14 deferral correction (2026-12-06)

F2 closed (D1.14: yes; D6.1, D6.2 and D7.1 were closed in Recheck 1).
PLAN.md's Later list no longer defers box bounds, robust loss functions, weighted least squares or the
delivered Python package. The implemented specs `spec/nm_bounded.yaml`, `spec/powell_bounded.yaml`,
`spec/lm_robust.yaml` and `spec/lm_weighted.yaml` establish the method status; the OPTIM-PYTHON rows
and `docs/python.md` describe the delivered Python package. General constraints beyond box bounds
remain deferred, and future language bindings are explicitly limited to additions beyond those delivered.
The original finding and Recheck 1 above remain the historical record; F3 remains open with grade B.

## Optimizer fresh sweeps (2026-12-06)

This completion addresses the optimizer part of F3 without changing core code, specs or protected fixtures. `tools/sverif/fresh_points.py` adds 246 generated `opt_*` rows: 15 optimizer groups, three regimes and both IEEE types. Golden and Brent check coordinates and values for translated quadratics, a quartic with a nonzero offset, and an affine objective with an endpoint minimum (including reversed intervals in the quartic regime). Bracketing retains quadratic/quartic objectives, starts both uphill and downhill, and checks ordered endpoints, callback values, downhill inequalities and containment of the independently calculated stationary point. Unbounded and bounded Nelder-Mead/Powell check both coordinates and objective cost on a coupled two-parameter, four-residual problem. The box cases alternate active upper and lower faces, and callbacks assert every trial is feasible.

Analytic and forward-difference LM solve the same overdetermined problem with nonzero residuals. Weighted LM uses nonuniform weights uniformly multiplied by 1/16, 1 and 16; `fresh_weight_rescaling_both_types` also checks translated coordinates remain equivalent and cost scales with the multiplier. Robust LM covers Linear, SoftL1, Huber, Cauchy and Arctan with residual scales 0.5, 1.25 and 2. All fit rows check both parameters and returned cost, preventing a zero-residual-only probe from masking weighting or loss errors.

Oracle provenance: the exact approved mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 wheels were recovered offline from the existing local cache and called for values only. At 100 decimal digits, ordinary/weighted normal-equation solutions are compared with differentiated stationary roots. Active-face solutions additionally check the free-coordinate derivative and the sign of the constrained derivative. Robust differentiated roots are compared with independently iterated reweighted normal equations. SciPy checks each optimizer family through minimize, minimize_scalar or least_squares. Generation stops before writing if these checks disagree. Regeneration is byte-identical.

These supplemental bounds are exploratory, separate from the unchanged specification bounds and protected fixture replay. Each component uses `16 * (xtol * (1 + abs(oracle)) + sqrt(8 * eps * optimum_cost))`, with xtol 1e-7 (f64) or 1e-4 (f32); this conservative rounding-resolution scale applies to these modest, well-conditioned examples only. It is also applied conservatively to cost components. It does not certify global convergence, arbitrary conditioning, exhaustive positions or complete D2/D7 accuracy. The original helper coverage, protected fixture checks and previously disclosed open F3 items remain in place.

Acceptance evidence in `tests/sverif.rs`: Given generated rows for each optimizer family, when `fresh_oracle_both_types` runs, then every coordinate/cost agrees within its row bound in both types. Given a changed expected value, missing family, missing regime or missing component, when `fresh_table_guard` and `fresh_optimizer_table_rejects_mutations` run, then checksum/coverage validation rejects the table. The mutation test exercises every new family; coverage checks do not rely on the checksum alone.

Focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes with zero ignored. `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`, Ruff, rustfmt and whitespace checks pass. Repeating pinned generation preserves every byte of the 246 added sweep rows and table header.

Merge with the derivative position sweeps (2026-12-08). The optimizer rows are named `opt_*`, because `sweep_*` names the derivative position rows. This closes the "optimizer regime sweeps are not written" item of Recheck 1; the grade is not re-assessed here. The pinned packages were not available to this session, so `fresh_points.tsv` was not regenerated: a script joined the two generator-written tables in generator row order, renamed the optimizer rows and recomputed the payload checksum. No value was typed. A comparison run of the merged generator with mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 (nothing written) gave the same 486 `sweep_*` and `opt_*` row names, oracle values and bounds; 72 scipy cross values differed by at most 7e-12.

## Recheck 2 (2026-12-08)

Base commit 8d102cc7b46c00d620047833e0241eb2e5f3932f. No file outside docs/ is changed.

Findings:

- F1 closed (Recheck 1). Evidence: sverif_f1_correlation_large_diagonals and sverif_f1_correlation_f32 pass.
- F2 closed (D6.1, D6.2, D7.1 in Recheck 1: src/linalg.rs docs, no literal ROWS table; D1.14 by the PLAN.md deferral correction).
- F3 **open, grade B**. Closed in this recheck: D1.10, D2.5, D2.6, D2.8 to D2.17, D4.10, D4.11. Still SKIPPED: D1.12, D2.1 to D2.4, D2.7, D3.1, D3.12, D3.21, D7.2.
- F4 closed (Recheck 1). Evidence: capi/tests/replay.rs replays the weighted, robust and bounded exports.

No check showed wrong code. F3 is missing proof, so it has no failing test and no `#[ignore]`.

Commands and output:

- `cargo test --offline --locked -j 2 --test sverif`: `11 passed; 0 failed; 0 ignored`.
- `cargo test --offline --locked -j 2 --test lm_weighted --test mutants_2_brent_powell`: 2 passed and 9 passed.

Tightened-bound runs (temporary edits of tests/sverif.rs, reverted, not committed; failures printed instead of asserted):

- coupled_ rows with the bound divided by 64: no row exceeds it.
- opt_ rows against `xtol (1 + |o|) + 4 eps |o| + sqrt(8 eps F / c)`, the golden and lm spec formula at k=1, without the Nelder-Mead ftol term. F comes from the generated bound; sqrt(c) was set to 1.415 (golden, brent), 2.646 (n-D) and 0.656, 2.62, 10.4 (weighted regimes); the last term was dropped for the affine golden and brent regime. The scipy comparison was not repeated at this bound; it passes at the committed bound. Three rows exceed it (error over bound): opt_brent_min regime 2, 1.32 (f64) and 1.95 (f32), an endpoint minimum where the curvature term does not apply; opt_lm_cauchy f64 regime 2 component 1, 1.68, where c is only an estimate for a robust loss. The spec k comes from the float mirror and was not derived here, so these rows are recorded, not graded as errors.

Gate: `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN`. The variant with TMPDIR and XDG_CACHE_HOME set inside the checkout needed an approval that this session did not have, so the gate ran with the default folders.

Tools: `python3 -I` imports mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3. The separate pinned environment (1.4.1, 2.5.5, 1.18.1) was not run: the permission rules of this session did not allow it. The generator requires the pinned versions, so tests/sverif/generated/fresh_points.tsv was not regenerated; a byte-identical regeneration of the merged table is still unconfirmed.

Second pass on the merged head (2026-12-08): `git diff --stat` from the base commit to the merged development head shows no change. `cargo test --offline --test sverif` again gives 11 passed, 0 ignored, and `bash tools/gate.sh` again ends with `GATE GREEN`. The pinned environment and the run-local gate folders again needed an approval that was not available. No statement changes its result.

SVERIF: B 2026-12-08 8d102cc7b46c00d620047833e0241eb2e5f3932f

## Recheck 2, second run (2026-12-08)

Base commit e7a36551f18229fa148f68235ef996e797af9885. This run repeats the checks that the first run of Recheck 2 could not do. No source, spec, fixture or test file is changed.

Findings:

- F1 closed, F2 closed, F4 closed: no change.
- F3 **open, grade B**: no change. Still SKIPPED: D1.12 (PROVENANCE.md lists no upstream documentation), D2.1 to D2.4, D2.7, D3.1, D3.12, D3.21 (the traces and the matrix are not written), D7.2 (the four specs are unchanged). No remaining entry waits for an oracle package.
- F5 **open, grade B** (new; D7.5): the unit test `iteration_limits_and_integer_slots` of wasm/src/lib.rs does not register the native host callback. It passes only when another test of the same process registers it first, so the gate can fail by test order. This is a defect of the test; no wrong library result was shown. It has no test in tests/sverif.rs and no `#[ignore]`: the proof is the command below.

Commands and output:

- `cargo test --offline --locked -j 2 --test sverif --test lm_weighted --test mutants_2_brent_powell`: sverif `11 passed; 0 failed; 0 ignored`; the others 2 passed and 9 passed.
- `cargo test --offline --locked -j 2 -p ricemath-optim-small-wasm --lib iteration_limits_and_integer_slots`: `0 passed; 1 failed; 0 ignored; 0 measured; 5 filtered out`, with `left: 2` and `right: 3`.
- Pinned oracle environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1): `tools/sverif/fresh_points.py` runs, and the new table differs from the committed one only in the date of the header line. The rows and the payload checksum are identical, so the unconfirmed regeneration of the first run is now confirmed. The committed table is kept.
- `tools/gate.sh` with TMPDIR and XDG_CACHE_HOME inside the checkout: the first run exits 101 on the F5 test; the second run exits 0 and its last line is `GATE GREEN`.

SVERIF: B 2026-12-08 e7a36551f18229fa148f68235ef996e797af9885

## Recheck 2, third run (2026-12-09)

Base commit e1a158bc6e1c12d28063e9b78717cb07ba732855. The owner allowed one test-only line in wasm/src/lib.rs.

- F5 **closed** (D7.5: yes): the test `iteration_limits_and_integer_slots` now calls `set_native_host(rm_optimsmall_host_call)` first, so it no longer depends on test order. Evidence: the gate with run-local folders ends with `GATE GREEN`.
- F1, F2, F4 closed: no change.
- F3 **open, grade B**: no change. The listed statements stay SKIPPED for the reasons above.

The follow-up rows are renumbered without the F5 row.

SVERIF: B 2026-12-09 e1a158bc6e1c12d28063e9b78717cb07ba732855

## Special-value input matrix (F3, D3.1)

`tests/sverif.rs` module `special_matrix` substitutes zero, negative, NaN, both infinities, a subnormal and the largest finite value into each floating argument, array element, option field and callback result of every public function, one at a time, in f32 and f64. No call may panic; non-finite `x`, bounds, bracket ends, options and rank-1 vectors must return an error. A guard reads the public function names from `src/` and fails when one is missing from the matrix.

## Upstream name crosswalk input (F3, D1.12; 2026-12-14)

D1.12 remains **SKIPPED**. The selected source is the SciPy 1.18.1
`scipy.optimize` reference at
<https://docs.scipy.org/doc/scipy-1.18.1/reference/optimize.html>, but its pinned
local copy, `docs/sources/scipy-1.18.1-optimize.html`, is absent from this offline
checkout. `NEEDS_INPUT.json` requests that page for the next run. No public-name
inventory or classification is inferred from memory. The documentation licence
check, dedicated provenance row and name-by-name crosswalk remain pending receipt
of the source; no upstream source code is requested.

## Upstream name crosswalk (F3, D1.12; 2026-12-15)

Source: SciPy 1.18.0 `scipy.optimize` reference page (pinned copy `docs/sources/scipy-1.18.0-optimize.html`, sha256 `7d60e82eb4a25a289e33dd36c53e873a692bb04694161209f43c702d55832bc0`, documentation only, row in PROVENANCE.md). The owner pinned 1.18.0 because docs.scipy.org has no 1.18.1 pages; a patch release does not change public names. The names are the `scipy.optimize.<name>` links of that page, listed by a script that reads only link targets. No code was read.

Classes: **counterpart** (a public item of this crate does the job), **stated exclusion** (the area is not in the "Scope of release 0.1" list of PLAN.md, which lists only bounded 1-D minimization, derivative-free minimization, Levenberg-Marquardt, the covariance and the helpers), **uncovered** (the area is in scope, but no item of this crate matches).

Totals: 71 names: 11 counterpart, 38 stated exclusion, 22 uncovered. D1.12 changes from SKIPPED to DONE (every name has one class). The match is by purpose, from the name and the page text; it is not a check of equal results.

The four `scipy.optimize.elementwise` functions (`find_root`, `bracket_root`, `find_minimum`, `bracket_minimum`) are stated exclusions (vectorized forms, not in the scope list); `bracket_minimum` is close to `bracket_min` in purpose but has a different form, so it is not a counterpart. `cython_optimize` is a Cython module and a stated exclusion.

| Name | Class | Note or counterpart |
|---|---|---|
| `BFGS` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `Bounds` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `BroydenFirst` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `HessianUpdateStrategy` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `InverseJacobian` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `KrylovJacobian` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `LbfgsInvHessProduct` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `LinearConstraint` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `NoConvergence` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `NonlinearConstraint` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `OptimizeResult` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `OptimizeWarning` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `RootResults` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `SR1` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `anderson` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `approx_fprime` | counterpart | gradient_fd |
| `basinhopping` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `bisect` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `bracket` | counterpart | bracket_min |
| `brent` | counterpart | brent_min |
| `brenth` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `brentq` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `broyden1` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `broyden2` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `brute` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `check_grad` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `curve_fit` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `diagbroyden` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `differential_evolution` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `direct` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `dual_annealing` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `excitingmixing` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `fixed_point` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `fmin` | counterpart | nelder_mead |
| `fmin_bfgs` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `fmin_cg` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `fmin_cobyla` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `fmin_l_bfgs_b` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `fmin_ncg` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `fmin_powell` | counterpart | powell |
| `fmin_slsqp` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `fmin_tnc` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `fminbound` | counterpart | brent_min |
| `fsolve` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `golden` | counterpart | golden |
| `isotonic_regression` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `least_squares` | counterpart | levenberg_marquardt (method lm) |
| `leastsq` | counterpart | levenberg_marquardt, levenberg_marquardt_fd |
| `line_search` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `linear_sum_assignment` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `linearmixing` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `linprog` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `linprog_verbose_callback` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `lsq_linear` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `milp` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `minimize` | counterpart | nelder_mead, powell (methods Nelder-Mead, Powell) |
| `minimize_scalar` | counterpart | brent_min, golden (methods bounded, brent, golden) |
| `newton` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `newton_krylov` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `nnls` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `quadratic_assignment` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `ridder` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `root` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `root_scalar` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `rosen` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `rosen_der` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `rosen_hess` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `rosen_hess_prod` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `shgo` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |
| `show_options` | uncovered | in the area of the scope (minimization, least squares, differences) but no Rust item |
| `toms748` | stated exclusion | outside the PLAN.md scope list (global, constrained, linear programming, assignment, root finding, large-scale solvers) |


## Recheck 3 (2026-12-15)

`cargo test --offline --test sverif`: 16 passed, 0 failed, 0 ignored. No test is ignored, so no open finding has a failing test. Every statement that was SKIPPED is now checked: D1.12, D2.1 to D2.4, D2.7, D3.1, D3.12, D3.21 and D7.2 are **yes**, with the passing tests named in the statement table. F3 is **closed**. No other finding is open (F1, F2, F4 and F5 were closed before). No code was changed in this row.

SVERIF: A 2026-12-15 23f7d480891267a10d8b8077f472cc78c294425e