# Worker notes: OPTIM-PYTHON-PYO3-PYRMOPTIMSMALL-1
- Plan: create python/pyo3 Cargo package (cdylib, pyo3 0.30.1 pinned abi3-py311 + extension-module, path dep on the crate, lint tables copied).
- Add exception classes in Rust equal to python/pyrmoptimsmall/_errors.py, map Error kinds to the same classes.
- Root Cargo.toml: workspace exclude only. tools/gate.sh: pyo3 build + pytest step.
- Tests: plain pytest in python/tests (project has no pytest-bdd; hand fix rule 0).
- pyo3 crate written; clippy run with copied lints
- tests written, 17 pass; ruff fixed; next: full gate
- removed noqa comments (check_lints forbids them); rerunning gate
