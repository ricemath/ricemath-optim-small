# Release notes

## Unreleased

- Review: with `SKYBUILD_REVIEW_BASE` set to the base commit, `tools/gate.sh` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing step runs the whole gate. The merge gate runs every step as before.
- Review: a change only in `tests/` runs the Rust steps and the repository checks, with no language step; files in `tools/gate.d/`, `tools/language_gaps/` and `tools/lint/` count for their language; `AGENTS.md`, `README.md` and `docs/` pages no longer force the whole gate. `src/`, `capi/` and unknown files still run the whole gate.
