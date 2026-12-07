KEY_TAIL: SVERIF-FIX-R2-1-OPTIMIZER-SWEEPS
TITLE: Add optimizer regime sweeps to SVERIF fresh checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D2.1 to D2.17, D4.10, D4.11, D7.2); no ignored test to turn on. Add fresh oracle checks for golden, Brent, bracketing, bounded and unbounded Nelder-Mead and Powell, and analytic, finite-difference, weighted and robust LM, in f32 and f64: nonzero-residual coupled fits, uniformly rescaled weights, active box bounds. Keep spec bounds; record exploratory bounds separately. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given generated oracle rows for each optimizer family, when tests/sverif.rs runs, then results agree in both types within stated bounds.
2. Given a changed expected value or a missing family, when the table guard runs, then the test fails.
KEY_TAIL: SVERIF-FIX-R2-2-SEALING-PROBE
TITLE: Add external sealing probe and position sweep checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D1.10, D3.1, D3.12, D3.21); no ignored test to turn on. Add a check that an outside crate cannot implement the sealed Float trait, and a bounded floating-position sweep of the evaluation points of the scalar methods. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given an external type that implements the trait, when it is compiled, then compilation fails.
2. Given the generated position sweep, when tests/sverif.rs runs, then every point passes in both types.
KEY_TAIL: SVERIF-FIX-R2-3-PLAN-DEFERRALS
TITLE: Align PLAN.md Later list with implemented methods
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (D1.14); no ignored test to turn on. PLAN.md "Later" still lists bounds, robust loss and weighted least squares that are implemented. Needs owner authorization for PLAN.md. Files it may change: PLAN.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when the Later section is read, then it lists no implemented method.
2. Given the gate, when it runs, then it exits 0 with GATE GREEN.
