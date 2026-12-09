Not caught before this row: 13; killed by this row: 0; listed as equivalent: 13.

The counts cover the 13 mutations in the work packet. No test can tell one of
these mutants from the real code, so this row adds no test and does not make the
file `tests/mutants_8_float_diff.rs`. Each reason comes from a reading of the
code; `cargo mutants` was not run for this document.

| Location | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `src/brent.rs:84:18`, `Search<T>::trial` | `>` to `>=` | The two differ only for `q` equal to zero, where the strict test `p.abs() < (T::HALF * q * self.e).abs()` is false for each sign of `p` and `q` (the bound is zero or NaN) and neither value is used after it. |
| `src/brent.rs:201:25`, `brent_min` | `<` to `<=` | Equal endpoints (also `-0.0` with `+0.0`) return an error at the `partial_cmp` check before this line, so `a == b` never gets here. |
| `src/diff.rs:400:51`, `hessian_fd` | `+` to `*` | This is the first value of the diagonal point `(i, v, i, v)`, and `hessian_sample` writes the second value over it (`j == i`) before it calls `f`. |
| `src/diff.rs:400:51`, `hessian_fd` | `+` to `-` | This is the first value of the diagonal point, which the second `set` of `hessian_sample` writes over before it calls `f`. |
| `src/diff.rs:401:51`, `hessian_fd` | `-` to `+` | This is the first value of the diagonal point, which the second `set` of `hessian_sample` writes over before it calls `f`. |
| `src/diff.rs:401:51`, `hessian_fd` | `-` to `/` | This is the first value of the diagonal point, which the second `set` of `hessian_sample` writes over before it calls `f`, and a float division does not panic. |
| `src/float.rs:94:30`, `f64_to_f32` | `\|` to `^` | `fraction >> 29` is less than `2^23`, so it has no bit in common with `0x7f80_0000`. |
| `src/float.rs:98:45`, `f64_to_f32` | `\|` to `^` | `fraction` is masked to the low 52 bits, so it has no bit in common with `1 << 52`. |
| `src/float.rs:100:37`, `f64_to_f32` | `<` to `<=` | At `exponent == 897` the subnormal shift `926 - exponent` is 29, which is the normal shift. |
| `src/float.rs:102:25`, `f64_to_f32` | `<` to `<=` | At `exponent == 897` the normal branch `((exponent - 897) << 23) + rounded` is `rounded`, the value of the subnormal branch. |
| `src/float.rs:112:34`, `f64_to_f32` | `\|` to `^` | `sign` has only bit 31, and `magnitude` is at most `0x7fff_ffff` (a NaN, or a finite value whose carry reaches at most `0x7f80_0000`), so the two have no bit in common. |
| `src/golden.rs:92:33`, `golden` | `<` to `<=` | Equal endpoints return an error at the `partial_cmp` check before this line, so `a == b` never gets here. |
| `src/lm.rs:461:26`, `loss_terms` | `>` to `>=` | At `z == 1` the Huber branch gives `(2 * sqrt(1) - 1, 1 / sqrt(1))`, which is exactly `(1, 1)`, the value of the linear branch `(z, 1)`. |

No mutant showed a defect in the real code.
