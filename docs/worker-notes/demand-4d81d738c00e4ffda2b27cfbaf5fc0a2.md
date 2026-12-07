# demand-4d81d738 notes
Fix post-check: pyright unknown import (use importlib), and cut the diff from 580 to under 400 lines.
Plan: compact python/pyo3/src/lib.rs (string bases from builtins, match tables), shorten the two pytest files.
- lib.rs rewritten compact: 337 -> 202 lines, clippy + cargo test green; next: shorten pytest files
- tests shortened (importlib import fixes pyright), ruff/pyright clean, 15 focused tests pass; diff ~360 lines w/o Cargo.lock; running gate
