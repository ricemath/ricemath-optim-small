# demand-4d81d738 notes
Fix post-check: pyright unknown import (use importlib), and cut the diff from 580 to under 400 lines.
Plan: compact python/pyo3/src/lib.rs (string bases from builtins, match tables), shorten the two pytest files.
- lib.rs rewritten compact: 337 -> 202 lines, clippy + cargo test green; next: shorten pytest files
- tests shortened (importlib import fixes pyright), ruff/pyright clean, 15 focused tests pass; diff ~360 lines w/o Cargo.lock; running gate
- 2026-12-07T20:29:36Z launcher: no commit for 60 s; 307 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-4d81d738c00e4ffda2b27cfbaf5fc0a2.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:30:37Z launcher: no commit for 60 s; 368 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-4d81d738c00e4ffda2b27cfbaf5fc0a2.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
- 2026-12-07T20:31:39Z launcher: no commit for 60 s; 429 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-4d81d738c00e4ffda2b27cfbaf5fc0a2.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_bdd_pyo3_errors.py, python/tests/test_bdd_pyo3_package.py, tools/gate.sh.
- gate run: GATE GREEN. Done.
