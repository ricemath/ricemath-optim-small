Implement the Hessian finite difference row within its named file set.
Read the plan and differentiation API, then add tests that fail before implementation.
Generate reference data with the authorized oracle packages and validate both float types.
Run focused tests and the project gate; record findings and any blockers here.
Read plan, provenance, differentiation code and gate; the named oracle interpreter is absent, checking the installed oracle environment. Add a quadratic failing test before implementation.
The quadratic test fails on the base because hessian_fd is absent. Found /tmp/oracle-venv with numpy 2.5.5, scipy 1.18.1 and mpmath 1.3.0; generator headers will record actual versions. Implemented restored sampling and the prescribed stencil.
Generated both data files from mpmath.diff and checked scipy Hessians; focused tests pass (148 entries, 20 evaluation rows, seven error rows per type). Next resolve generator lint and check the complete gate.
First gate reached generator lint checks: fixed line lengths and list construction without changing lint policy. Consolidated failure restoration checks into replay to cover all nine sample positions for both f32 and f64; checking no_std next.
Focused tests pass with no default features and generator lint is clean. Kept the implementation and tests within the row line limit; the full gate is running after final simplification.
Complete: full tools/gate.sh ended GATE GREEN, including default/no_std tests, doctests, lint, documentation and microcontroller build. Added only Hessian implementation, spec, generator, generated data, tests and this required note; oracle interpreter fallback and actual package versions are documented above.
