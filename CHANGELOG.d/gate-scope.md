# Release notes

## Unreleased

- Review: with `SKYBUILD_REVIEW_BASE` set to the base commit, `tools/gate.sh` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing step runs the whole gate. The merge gate runs every step as before.
