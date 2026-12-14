Mutants not caught before this row: 13; killed by this row: 0; listed as equivalent: 13.

Lines are those of the base commit. Each reason names a code fact that a reviewer can check.

| Location | Mutation | Reason |
|---|---|---|
| src/brent.rs:84 (`Search::trial`), col 18 | `q > ZERO` to `q >= ZERO` | At `q == 0` the test `p.abs() < (HALF * q * e).abs()` is `p.abs() < 0`, which is always false, so the sign flip of `p` or `q` is never used. |
| src/brent.rs:201 (`brent_min`), col 25 | `a < b` to `a <= b` | Equal `a` and `b` return the error "must differ from a" at the line before, so the two branches give the same `(lo, hi)` for every input that gets there. |
| src/golden.rs:92 (`golden`), col 33 | `a < b` to `a <= b` | The same check on equal `a` and `b` returns an error before this line. |
| src/diff.rs:400 (`hessian_fd`), col 51, `+` to `*` | `xi + hi` to `xi * hi` (first tuple item) | The call has `i == j`, and `hessian_sample` sets `x[i]` to `vi` and then `x[j]` to `vj`, so `vj` (the second `xi + hi`) overwrites `vi`. |
| src/diff.rs:400, col 51, `+` to `-` | `xi + hi` to `xi - hi` (first tuple item) | Same overwrite of `vi` by `vj` when `i == j`. |
| src/diff.rs:401, col 51, `-` to `+` | `xi - hi` to `xi + hi` (first tuple item) | Same overwrite of `vi` by `vj` when `i == j`. |
| src/diff.rs:401, col 51, `-` to `/` | `xi - hi` to `xi / hi` (first tuple item) | Same overwrite of `vi` by `vj` when `i == j`. |
| src/float.rs:94 (`f64_to_f32`), col 30 | `0x7f80_0000 \| (fraction >> 29)` with `^` | `fraction >> 29` has at most 23 bits, so it shares no bit with `0x7f80_0000` (bits 23 to 30); `\|` and `^` agree. |
| src/float.rs:98, col 45 | `(1 << 52) \| fraction` with `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it; `\|` and `^` agree. |
| src/float.rs:100, col 37 | `exponent < 897` to `<= 897` (shift) | At `exponent == 897` the subnormal shift `926 - 897` is 29, the same as the normal shift. |
| src/float.rs:102, col 25 | `exponent < 897` to `<= 897` (result) | At `exponent == 897` the normal result is `((897 - 897) << 23) + rounded`, which is `rounded`, the same as the subnormal branch. |
| src/float.rs:112, col 34 | `sign \| magnitude` with `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000` plus a carry that stays below bit 31, so the two share no bit. |
| src/lm.rs:461 (`loss_terms`), col 26 | `z > ONE` to `z >= ONE` | At `z == 1` the Huber branch gives `(2 * sqrt(1) - 1, 1 / sqrt(1))`, which is exactly `(1, 1)`, the value of the linear branch. |
