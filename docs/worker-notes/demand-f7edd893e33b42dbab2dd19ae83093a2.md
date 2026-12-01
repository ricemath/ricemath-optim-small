Implement the permanent public-function rustdoc section check and gate integration.
Read repository scope, provenance, and lint rules before changing code.
Verify missing-section rejection and successful checks against the crate.
Run the declared gate, including strict rustdoc link validation, and report results.
The initial Rust CLI tests failed without the checker; five parser cases now pass and the crate check identifies five public helpers with incomplete sections. Strict cargo doc already exists in the gate; next add missing docs and the checker step.
Added the checker, six passing Rust CLI tests, required docs for five helpers, and a gate step. Existing strict rustdoc step is retained. Fixed Ruff findings without exceptions; the full gate is running.
