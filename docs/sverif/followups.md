KEY_TAIL: SVERIF-FIX-1-CORRELATION-SCALE
TITLE: Preserve finite normalized correlations at extreme scales
SIZE: m
DEPENDS_ON: none
TEXT:
F1; enable tests/sverif.rs::sverif_f1_correlation_large_diagonals and sverif_f1_correlation_f32. Allowed: src/covariance.rs, tests/covariance_extras.rs, tests/sverif.rs, spec/covariance_extras.yaml. Preserve diagonal validation and caller precision; fix overflow/underflow in normalization. Do not change protected fixtures or acceptance bounds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given generated finite SPD inputs at both extreme scales, when correlation runs in f32/f64, then both named tests in tests/sverif.rs are enabled and pass within eight eps.
2. Given invalid diagonals and ordinary SPD covariance, when tests/covariance_extras.rs replays, then documented errors and ordinary results remain correct.
KEY_TAIL: SVERIF-FIX-2-PRECISION-PROVENANCE
TITLE: State precision behavior and calculate Richardson references
SIZE: m
DEPENDS_ON: none
TEXT:
F2; no ignored test to enable. Allowed: numerical module docs in src/, PLAN.md with owner authorization, tools/oracle/gen_gradient_richardson.py and tests/data/gradient_richardson*.tsv through its generator, tests/gradient_richardson.rs. State caller-type arithmetic, units and citations; correct obsolete deferrals without changing the authorized task plan. Replace literal outputs with independently computed values and truthful metadata; obtain required owner authorization before changing protected source provenance.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given public numerical functions, when their docs are read and tests/doc_examples.rs runs, then each states its applicable f32 arithmetic rule and units without unsupported source locators.
2. Given the Richardson generator, when run with its pinned oracle, then tests/gradient_richardson.rs replays calculated references with truthful precision metadata.
KEY_TAIL: SVERIF-FIX-3-FRESH-VALIDATION
TITLE: Complete independent SVERIF numerical boundary checks
SIZE: m
DEPENDS_ON: none
TEXT:
F3; no ignored test to enable. Allowed: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Complete fresh scalar/helper boundary probes, coupled matrix identities and independent S/X routes with pinned packages; give missing-bound cases explicit independently justified exploratory bounds. Keep all existing passing tests. Report any remaining optimizer sweep as a dependent continuation at a useful boundary within forty minutes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given finite-difference and matrix helper domains, when tests/sverif.rs runs, then fresh zero/subnormal/large and coupled cases are checked in both types against independently generated values without changing spec bounds.
2. Given pinned oracle packages, when tools/sverif/fresh_points.py runs, then fresh O/S agreement and applicable X values are checked and tests/sverif.rs rejects changed expected values or a missing function group.
KEY_TAIL: SVERIF-FIX-4-BINDING-REPLAY
TITLE: Replay present binding extensions against oracle values
SIZE: m
DEPENDS_ON: none
TEXT:
F4; no ignored test to enable. Allowed: capi/tests/replay.rs, wasm/examples/fixture_results.rs, python/tests/test_replay.py and binding test modules only. Limits: tests only. Add successful weighted/robust/bounded fits from generated data and derivative reference replay to currently declared C/wasm/ctypes surfaces. Do not add absent cgo extensions, pyo3 or SIMD. Keep native comparison as marshalling evidence and include independent oracle checks.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given successful generated extension fits, when capi/tests/replay.rs and native wasm replay run, then present weighted/robust/bounded operations satisfy oracle bounds in both precisions.
2. Given native extension rows, when python/tests/test_replay.py runs, then each declared extension replays its results and representative core errors with per-call detail.
