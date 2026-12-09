KEY_TAIL: SVERIF-FIX-R3-1-METHOD-TRACES
TITLE: Trace golden, Brent, bracket, Nelder-Mead and LM damping steps
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D2.1, D2.2, D2.3, D2.4, D2.7); no ignored test to turn on. Add independent 70-digit traces of the golden interval reduction, accepted and rejected Brent parabolic steps with the minimum step, the bracket growth recurrence, every Nelder-Mead simplex step, and LM mu and nu over accepted and rejected steps.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh golden and bracket problems, when tests/sverif.rs records the callback points, then they match the generated 70-digit sequence in both types.
2. Given Brent problems that force an accepted and a rejected interpolation, when the points are traced, then each step follows the spec rule.
3. Given a problem that takes every simplex step, when the callback points are recorded, then they match the independently calculated points.
4. Given an LM fit with accepted and rejected steps, when the trial points are recorded, then they match the generated 70-digit trace.
KEY_TAIL: SVERIF-FIX-R3-2-WASM-TEST-HOST
TITLE: Register the native host in the wasm iteration limit test
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F5 (D7.5); no ignored test to turn on. The test iteration_limits_and_integer_slots in wasm/src/lib.rs uses the host callback but does not register it, so it fails when it runs first or alone. Register the host in each test that uses it. Change only the test module.
Files it may change: wasm/src/lib.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the head, when `cargo test --offline -p ricemath-optim-small-wasm --lib iteration_limits_and_integer_slots` runs, then it passes.
2. Given each unit test of the wasm crate, when it runs alone with `--exact`, then it passes.
KEY_TAIL: SVERIF-FIX-R3-3-INPUT-POSITION-MATRIX
TITLE: Check every floating input position with special values
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D3.1); no ignored test to turn on. Substitute zero, negative, NaN, both infinities, a subnormal and the largest finite value into each floating argument, array element, option and callback result, one at a time.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function and floating position, when each special value is substituted in f32 and f64, then the documented result or error occurs without panic.
2. Given a public function that is missing from the matrix, when the guard runs, then the test fails.
KEY_TAIL: SVERIF-FIX-R3-4-STEP-AND-BRANCH-EDGES
TITLE: Trace finite-difference denominators and branch ties
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D3.12, D3.21); no ignored test to turn on. Trace the samples of each difference helper near zero, at subnormals and large coordinates, and compare the actual denominator. Trace NM ties, LM gain at zero, the Huber join and box faces on both sides and at equality.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a coordinate where addition rounds, when a helper samples it, then the result uses the representable step.
2. Given inputs on each side of a branch and at equality, when the method runs, then the documented branch and tie rule hold.
KEY_TAIL: SVERIF-FIX-R3-5-SPEC-NUMERIC-BOUNDS
TITLE: State numeric bounds in four specs and derive the sweep k
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D7.2); no ignored test to turn on. Add numeric bounds to the Richardson, Hessian, Cholesky extras and covariance extras specs. Derive the sweep factor from the float mirror, not from crate output, including the Brent endpoint and Cauchy rows listed in Recheck 2. Regenerate the table with the pinned packages. Needs owner authorization for spec/ and tools/oracle/.
Files it may change: spec/hessian_fd.yaml, spec/gradient_richardson.yaml, spec/cholesky_extras.yaml, spec/covariance_extras.yaml, tools/oracle/mirror.py, tests/fixtures/MANIFEST, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the four specs, when their validation text is read, then each states its bound formula.
2. Given the pinned generator, when it runs twice, then the table is byte-identical and no sweep bound exceeds its spec formula.
KEY_TAIL: SVERIF-FIX-R3-6-UPSTREAM-NAME-CROSSWALK
TITLE: Classify the upstream public names from pinned documentation
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D1.12); no ignored test to turn on. Needs the owner to approve a pinned upstream documentation source (documentation, not code) in PROVENANCE.md. Then classify each public name as counterpart, stated exclusion or uncovered.
Files it may change: PROVENANCE.md, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the approved documentation, when the crosswalk is read, then every public name has one of the three classes.
2. Given no approved documentation, when the row ends, then D1.12 stays SKIPPED with that reason.
