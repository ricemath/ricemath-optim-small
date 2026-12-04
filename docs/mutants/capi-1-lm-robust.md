Mutants not caught before this row: 2; killed by this row: 2; listed as equivalent: 0.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:665`, `rm_optimsmall_lm_robust_work_len` | Replace return value with `0` | `robust_work_len_matches_core_for_many_sizes` compares the exported result with the core result for nonzero dimensions, which require more than zero elements. |
| `capi/src/lib.rs:665`, `rm_optimsmall_lm_robust_work_len` | Replace return value with `1` | `robust_work_len_matches_core_for_many_sizes` compares the exported result with the core result at `(0, 0)`, whose length is zero. |

The tests in `capi/tests/mutants_1_lm_robust.rs` also check varying dimensions and saturation when either dimension is `usize::MAX`, without allocating workspace. The helper returns a length directly: it has no status, error detail, output pointer, or precision variant.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:123`, `copy_text` | Change `end -= 1` to `end /= 1` | The original loop decreases `end` to a UTF-8 boundary, at latest zero, but the mutant never changes `end` and has no iteration limit when truncation splits a multi-byte character. |

The existing `tests::f64::utf8_text_boundaries` and `tests::f32::utf8_text_boundaries` tests exercise that truncation. A timeout is evidence of nontermination, not an equivalent mutant. The production code is unchanged.
