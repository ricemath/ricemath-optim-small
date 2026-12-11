Counts: 13 mutants not caught before this row, 0 killed by this row, 13 listed as equivalent.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/brent.rs:84 `Search::trial` col 18 | `>` to `>=` | When `q == 0` the branch only changes the sign of `p`, and the next test `p.abs() < (HALF * q * e).abs()` is `p.abs() < 0`, which is false for either sign. |
| src/brent.rs:201 `brent_min` col 25 | `<` to `<=` | `a == b` returns an error before this line and `a`, `b` are finite, so `a < b` and `a <= b` agree. |
| src/diff.rs:400 `hessian_fd` col 51 | `+` to `*` | In the diagonal sample both index slots are `i`; `hessian_sample` writes `vj` last, so the value `vi` at this column is overwritten before `f` is called. |
| src/diff.rs:400 `hessian_fd` col 51 | `+` to `-` | Same code fact: `vi` is overwritten by `vj` on the same index. |
| src/diff.rs:401 `hessian_fd` col 51 | `-` to `+` | Same code fact: `vi` is overwritten by `vj` on the same index. |
| src/diff.rs:401 `hessian_fd` col 51 | `-` to `/` | Same code fact: `vi` is overwritten by `vj` on the same index. |
| src/float.rs:94 `f64_to_f32` col 30 | `\|` to `^` | `0x7f80_0000` and `fraction >> 29` (23 bits) share no set bit, so `\|` and `^` give the same value. |
| src/float.rs:98 `f64_to_f32` col 45 | `\|` to `^` | `1 << 52` and `fraction` (52 bits) share no set bit. |
| src/float.rs:100 `f64_to_f32` col 37 | `<` to `<=` | At `exponent == 897` the subnormal shift is `926 - 897 = 29`, the same as the normal shift. |
| src/float.rs:102 `f64_to_f32` col 25 | `<` to `<=` | At `exponent == 897` the normal branch adds `(897 - 897) << 23 = 0` to `rounded`, which is the subnormal result. |
| src/float.rs:112 `f64_to_f32` col 34 | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000`, so no bit is shared. |
| src/golden.rs:92 `golden` col 33 | `<` to `<=` | `a == b` returns an error earlier and `a`, `b` are finite, so both comparisons agree. |
| src/lm.rs:461 `loss_terms` col 26 | `>` to `>=` | At `z == 1` the Huber branch gives `(2 * sqrt(1) - 1, 1 / sqrt(1)) = (1, 1)`, which is exactly the `(z, ONE)` of the next arm. |
