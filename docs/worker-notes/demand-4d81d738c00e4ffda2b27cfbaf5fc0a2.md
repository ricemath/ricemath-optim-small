# Worker notes: OPTIM-PYTHON-PYO3-PYRMOPTIMSMALL-1
- Plan: create python/pyo3 Cargo package (cdylib, pyo3 0.30.1 pinned abi3-py311 + extension-module, path dep on the crate, lint tables copied).
- Add exception classes in Rust equal to python/pyrmoptimsmall/_errors.py, map Error kinds to the same classes.
- Root Cargo.toml: workspace exclude only. tools/gate.sh: pyo3 build + pytest step.
- Tests: plain pytest in python/tests (project has no pytest-bdd; hand fix rule 0).
- pyo3 crate written; clippy run with copied lints
- tests written, 17 pass; ruff fixed; next: full gate
- removed noqa comments (check_lints forbids them); rerunning gate
- 2026-12-07T20:10:59Z launcher: no commit for 60 s; 467 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-4d81d738c00e4ffda2b27cfbaf5fc0a2.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:12:08Z launcher: no commit for 62 s; 536 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-4d81d738c00e4ffda2b27cfbaf5fc0a2.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
