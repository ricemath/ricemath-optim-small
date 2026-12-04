Mutants not caught before this row: 2; killed by this row: 1 (the 2 work-length mutants, counted as one function; by hand analysis, cargo-mutants not re-run); listed as equivalent: 0.

Killed: `rm_optimsmall_lm_robust_work_len` replaced by `0` or `1` (`capi/src/lib.rs`, line 665). The tests in `capi/tests/mutants_1_lm_robust.rs` compare the exported function with the core `lm_robust_work_len` for many `(m, n)` pairs, including saturation at `usize::MAX`.

Timeout (1): `copy_text`, line 123, col 13, `-=` to `/=` in `end -= 1`.

- The loop `while !source.is_char_boundary(end)` is real code that stops, because `end` falls by 1 each pass and index 0 is always a char boundary.
- With `end /= 1`, `end` does not change. If `source` has a multi-byte char that crosses the cut, the loop has no limit and runs forever. This is why the run timed out.
- The code is not changed in this row. Location for the owner: `capi/src/lib.rs` `copy_text`, line 123. The mutant is seen only if a field or reason text is non-ASCII and is cut inside a char; the texts of the core crate are ASCII, so no exported call reaches it.
