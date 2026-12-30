Plan: add tools/gate_scope.py (verbatim from packet), insert SKYBUILD_REVIEW_BASE block in tools/gate.sh after cd line, add CHANGELOG.d line, add Rust test in tests/ running self-test. Do not run full gate.
- sha checked, self-test run
- tests/gate_scope.rs, changelog, gate.sh block done; running cargo test gate_scope
- committed 552ecd2a; finishing
