1 previously uncaught; killed: 1; equivalent: 0.

| Location | Mutation | Evidence or code fact |
|---|---|---|
| `src/powell.rs:241` (`powell_impl`) | `<` to `<=` | `equal_extrapolation_does_not_start_an_extra_line_search` in `tests/mutants_4_powell.rs` requires identical callback samples at unit scale and at 2^1021, where equal extrapolated and starting values must skip the extra line search despite overflow in the inner test. |

The objective has exactly representable levels 5, 6 and 7 times the scale:
each coordinate inside the open interval (0.75, 1.25) contributes zero;
each coordinate outside contributes one, on top of a constant five.
Both coordinate searches decrease the value, and extrapolation returns to
level seven, exactly the starting level. One outer iteration and zero value
tolerances expose the boundary without waiting for convergence.

At scale 2^1021, all three levels are finite, but `2 * fx` overflows.
With the mutated comparison the inner expression becomes negative infinity
and starts another line search, changing the callback samples and evaluation
count. Thus the exact-arithmetic equivalence argument in the earlier
`2-brent-powell.md` report does not extend to all floating-point inputs.
The regression compares sample coordinates by their bits, checks the exact
minimum value, iteration limit and count against actual callbacks, and
replays the existing Powell reference fixtures through `common::replay`.

Validation uses cargo-mutants 27.1.0 and two jobs to follow the repository
CPU limit. Debug information and incremental compilation are disabled to
reduce temporary build storage. The focused regression tests pass in less
than 0.01 seconds; the fixture replay covers 54 value rows and six error rows.
The full-suite mutation run reports `src/powell.rs:241:15`, `<` to `<=`,
as `CaughtMutant` (successful build, failing test phase).

The complete run was resumed with `--iterate` after temporary-storage
exhaustion: 129 previously caught or unviable variants were excluded,
and all 14 remaining variants were caught (exit status 0).
No surviving or timed-out mutant was reported.

The gate passed every step before its final XLL Wine harness, then failed
because Wine could not create `/run/user/1000/wine` on the read-only runtime
filesystem. Writable caches and temporary directories resolved earlier
build-environment failures, but did not resolve Wine's runtime path.
This environment therefore did not produce `GATE GREEN`.
