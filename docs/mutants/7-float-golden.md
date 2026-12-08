Not caught before this row: 6; killed by this row: 0; listed as equivalent: 6.

cargo-mutants 27.1.0 on `src/float.rs` and `src/golden.rs` tested 114 mutants: 104 caught,
4 unviable, 6 missed, 0 timeout. The 6 missed mutants are the 6 of the work packet, at the
same lines. No test can tell one of them from the real code, so this row adds no test and
changes no line of `src/`.

| Location | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `src/float.rs:94:30`, `f64_to_f32` | `\|` to `^` | `fraction >> 29` is less than `2^23` (`fraction` has 52 bits), so it has no bit in common with `0x7f80_0000`, and OR equals XOR. |
| `src/float.rs:98:45`, `f64_to_f32` | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff` (bits 0 to 51), so it has no bit in common with `1 << 52`, and OR equals XOR. |
| `src/float.rs:100:37`, `f64_to_f32` | `<` to `<=` | At `exponent == 897` the subnormal shift `926 - 897` is 29, which is the normal shift, so the two branches give the same `shift`. |
| `src/float.rs:102:25`, `f64_to_f32` | `<` to `<=` | At `exponent == 897` the normal branch gives `((897 - 897) << 23) + rounded`, which is `rounded`, the value of the subnormal branch. |
| `src/float.rs:112:34`, `f64_to_f32` | `\|` to `^` | `sign` has only bit 31, and `magnitude` is at most `0x7fff_ffff` (NaN: `0x7f80_0000 \| 0x007f_ffff`; finite: a carry reaches at most `0x7f80_0000`), so the two have no bit in common, and OR equals XOR. |
| `src/golden.rs:92:33`, `golden` | `<` to `<=` | `check_finite` and the `a.partial_cmp(&b) == Some(Ordering::Equal)` check return an error before this line for equal endpoints (also `-0.0` with `+0.0`), so `a == b` never gets to the comparison. |

No mutant showed a defect in the real code.
