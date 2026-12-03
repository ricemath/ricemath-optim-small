40 previously uncaught; killed: 33; equivalent: 7.

Locations below use the packet's original lines; Hessian lines 248/249/267 are now 379/380/398.
Tests are in `tests/mutants_2_brent_powell.rs` unless marked as module unit tests.

| Location | Mutation | Evidence or code fact |
|---|---|---|
| bracket:94 | `+=` → `*=`, `-=` | `bracket_equal_values_preserve_direction_and_count` requires exactly three calls. |
| bracket:95 | `>` → `>=` | The same test requires the original direction on equal values. |
| bracket:101 | `+=` → `*=`, `-=` | The same test requires exactly three calls. |
| brent:76 | `>` → `>=` | Unit `previous_step_equal_to_tolerance_uses_golden_step` checks the fallback side and distance. |
| brent:81 | `>` → `>=` | Equivalent: the only changed case has q = 0, and the strict acceptance bound requires abs(p) < 0, which is impossible. |
| brent:86 | `<` → `<=` | Unit `parabolic_step_equal_to_half_previous_step_is_rejected` checks a vertex exactly at the step limit. |
| brent:87,88 | `>` → `>=`, `<` → `<=` | Unit `parabolic_vertex_on_either_endpoint_is_rejected` checks both endpoints. |
| brent:93 (both comparisons) | `<` → `<=` | Unit `exact_endpoint_safety_distance_keeps_parabolic_direction` checks both safety distances. |
| brent:94,100 | `<` → `<=` | Unit `midpoint_ties_choose_negative_safety_and_golden_steps` checks both midpoint decisions. |
| brent:119,128 | `<` → `<=` | Unit `rounded_trial_equal_to_current_point_updates_the_prescribed_side` checks accepted and rejected equal-coordinate trials. |
| brent:137 | `||` → `&&` | Unit `first_rejected_trial_replaces_duplicate_interpolation_point` checks duplicate interpolation points. |
| brent:195 | `<` → `<=` | Equivalent: equal endpoints already return InvalidInput before the ordering comparison. |
| diff:248 | `+` → `*`, `-` | Equivalent: both sample indices are i, and hessian_sample overwrites the mutated first coordinate with the unchanged second coordinate before calling f. |
| diff:249 | `-` → `+`, `/` | Equivalent: both sample indices are i, and hessian_sample overwrites the mutated first coordinate with the unchanged second coordinate before calling f. |
| diff:267 | `+` → `-` | The same test requires the positive displacement to precede the negative displacement. |
| nelder_mead:167 | `>` → `>=` | `simplex_initial_vertex_may_land_exactly_on_upper_bound` also accepts a coordinate whose lower and upper bounds are equal. |
| nelder_mead:245 | `+=` → `*=` | `simplex_shrink_evaluation_total_matches_callback_count` compares returned evaluations with actual calls. |
| nelder_mead:286 | `>` → `>=` | `simplex_initial_vertex_may_land_exactly_on_upper_bound` requires a vertex exactly at the upper bound. |
| nelder_mead:320,329 | `<` → `<=`, `>` → `>=` | Unit `ranking_keeps_first_best_and_first_second_worst` checks all-equal vertex values. |
| nelder_mead:363 | `<` → `<=` | Unit `equal_expansion_value_keeps_reflected_point` requires reflection when expansion has the same objective value. |
| nelder_mead:396,400 | `+` → `-`, `+=` → `*=` | Unit `failed_contraction_shrinks_toward_nonzero_best_and_counts_calls` checks nonzero shrink coordinates and three evaluations. |
| powell:198,199 | delete `max_iter`, delete `max_evals` | `powell_line_budget_is_independent_of_outer_iteration_limit` requires a complete inner search despite small outer budgets. |
| powell:207 | `+=` → `*=` | The same test requires one outer iteration in the limit error. |
| powell:218 | `>` → `>=` | `powell_equal_decreases_replace_first_direction` checks the workspace direction after equal decreases. |
| powell:223 | `+` → `*`, `-` | `powell_relative_value_tolerance_adds_both_magnitudes` requires tolerance convergence after one sweep. |
| powell:241 | `<` → `<=` | Equivalent: when ft = fs, b = 0 and t = 4 (fs - fx) a² ≥ 0 because line searches never increase fx, so the inner strict test rejects replacement. |
| powell:244 | `*` → `+` | `powell_extrapolation_uses_squared_value_decrease` checks direction replacement for a scaled coupled quadratic. |
| powell:245 | `<` → `<=` | `powell_zero_extrapolation_test_does_not_replace_direction` checks unchanged directions when the extrapolation expression is exactly zero. |

The unrestricted 668-case sweep was started with cargo-mutants 27.1.0 and two workers
(the repository CPU limit); it was stopped after 66 cases because its projected
runtime exceeded this session. Verification targets the exact 40 listed mutations with `-F`.
No production implementation or generated reference value was changed.

The focused sweep caught 31 of 40 mutations; reruns caught the corrected Brent update
and expansion-tie cases, giving 33 caught and the seven equivalent cases above.
