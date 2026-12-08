Not caught before this row: 13; killed by this row: 0; listed as equivalent: 13.

The counts cover the 13 mutations in the work packet. Locations refer to the
production lines, which this row does not change. No test can tell one of these
mutants from the real code, so this row adds no test.

| Equivalent location | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `src/brent.rs:84:18`, `Search<T>::trial` | `>` to `>=` | When `q` is zero (either sign), the bound `(T::HALF * q * self.e).abs()` is zero, so the strict test `p.abs() < 0` fails for both signs of `p` and `q`, and `p` and `q` are local values that are not used after that test. |
| `src/brent.rs:201:25`, `brent_min` | `<` to `<=` | `check_finite` and the `partial_cmp(&b) == Some(Ordering::Equal)` check return an error before this line for equal endpoints (including `-0.0` and `+0.0`), so `a == b` never gets to the comparison. |
| `src/golden.rs:92:33`, `golden` | `<` to `<=` | `check_finite` and the `partial_cmp(&b) == Some(Ordering::Equal)` check return an error before this line for equal endpoints, so `a == b` never gets to the comparison. |
| `src/diff.rs:400:51`, `hessian_fd` | `+` to `*` | `hessian_sample` gets the point `(i, v1, i, v2)`: `set(x, j, vj)` with `j == i` writes over the first value, and the restore uses the saved `x[i]`, so the first value has no effect. |
| `src/diff.rs:400:51`, `hessian_fd` | `+` to `-` | Same as above: the second `set` with `j == i` writes over the first coordinate of the diagonal sample. |
| `src/diff.rs:401:51`, `hessian_fd` | `-` to `+` | Same as above: the second `set` with `j == i` writes over the first coordinate of the diagonal sample. |
| `src/diff.rs:401:51`, `hessian_fd` | `-` to `/` | Same as above: the second `set` with `j == i` writes over the first coordinate of the diagonal sample, and a float division cannot panic. |
| `src/float.rs:94:30`, `f64_to_f32` | `\|` to `^` | `fraction >> 29` is less than `2^23`, so it has no bit in common with `0x7f80_0000`, and OR equals XOR. |
| `src/float.rs:98:45`, `f64_to_f32` | `\|` to `^` | `fraction` is masked to the low 52 bits, so it has no bit in common with `1 << 52`, and OR equals XOR. |
| `src/float.rs:100:37`, `f64_to_f32` | `<` to `<=` | At `exponent == 897` the subnormal shift `926 - 897` is 29, which is the normal shift. |
| `src/float.rs:102:25`, `f64_to_f32` | `<` to `<=` | At `exponent == 897` the normal branch gives `((897 - 897) << 23) + rounded`, which is `rounded`, the subnormal branch value. |
| `src/float.rs:112:34`, `f64_to_f32` | `\|` to `^` | `sign` has only bit 31 set, and `magnitude` is at most `0x7fc0_0000 \| 0x003f_ffff` or `0x7f80_0000`, so the two have no bit in common, and OR equals XOR. |
| `src/lm.rs:461:26`, `loss_terms` | `>` to `>=` | At `z == 1` the Huber branch gives `(2 * sqrt(1) - 1, 1 / sqrt(1))`, which is `(1, 1)` because `sqrt(1)` is exactly 1, and this is the same as the linear branch `(z, 1)`. |

Note on `src/float.rs:112`: the normal branch can carry into the exponent field
(`((exponent - 897) << 23) + rounded`), but at most into `0x7f80_0000`
(infinity), so bit 31 of `magnitude` is always clear.
