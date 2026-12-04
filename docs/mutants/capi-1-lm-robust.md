Mutants not caught before this row: 2; killed by this row: 2; listed as equivalent: 0.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:665`, `rm_optimsmall_lm_robust_work_len` | Replace return value with `0` | `robust_work_len_matches_core_for_many_sizes` compares the exported result with the core result for nonzero dimensions, which require more than zero elements. |
| `capi/src/lib.rs:665`, `rm_optimsmall_lm_robust_work_len` | Replace return value with `1` | `robust_work_len_matches_core_for_many_sizes` compares the exported result with the core result at `(0, 0)`, whose length is zero. |

The tests in `capi/tests/mutants_1_lm_robust.rs` also check varying dimensions and saturation when either dimension is `usize::MAX`, without allocating workspace. The helper returns a length directly: it has no status, error detail, output pointer, or precision variant.

Given zero coordinates and residual counts immediately below and above the saturation
boundary, when the exported helper is called, then its result equals the core result
and changes from an exact length to `usize::MAX`; this is proved by
`capi/tests/mutants_1_lm_robust.rs::robust_work_len_matches_core_at_saturation_boundary`.

## Timeout analysis

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:123`, `copy_text` | Change `end -= 1` to `end /= 1` | The original loop decreases `end` to a UTF-8 boundary, at latest zero, but the mutant never changes `end` and has no iteration limit when truncation splits a multi-byte character. |

The existing `tests::double::utf8_text_boundaries` and `tests::single::utf8_text_boundaries` tests exercise that truncation. A timeout is evidence of nontermination, not an equivalent mutant. The production code is unchanged.

## Verification

Each of two cargo-mutants 27.1.0 scans tested 66 mutants: 42 caught, 23 unviable, one timeout, and zero missed. The timeout is the `copy_text` mutation above; cargo-mutants returns status 3 when a timeout occurs. Both scans use `nice -n 10` and `-j 2` to respect the repository CPU limit.

The second scan explicitly reported both constant-return mutations of `rm_optimsmall_lm_robust_work_len` as caught. No missed mutants require an equivalence entry.

All four focused tests pass in 0.00 seconds, and the workspace tests pass.
`XDG_CACHE_HOME="$PWD/target/tool-cache" nice -n 10 tools/gate.sh` exits zero
with final line `GATE GREEN`; the cache override keeps staticcheck writes inside
the writable checkout after its default cache path was rejected as read-only.
