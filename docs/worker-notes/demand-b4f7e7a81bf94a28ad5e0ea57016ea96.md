Plan: fix retained review findings: Java odr methods/reasons, ruff baseline E501 for tools/gen_capi.py, xll coverage test, wasm names test, Cargo.lock.
tests ok: language_coverage, wasm names, check_lints. Next: Java methods/reasons.
Java: added Call stubs for odr callbacks; next OptimSmall odr methods + test + README
- 2026-12-26T02:13:25Z launcher: no commit for 60 s; 155 s elapsed. Files changed so far: docs/worker-notes/demand-b4f7e7a81bf94a28ad5e0ea57016ea96.md, java/src/main/java/com/ricemath/optimsmall/Call.java.
Java: OptimSmall odr methods written; next OdrTest.java, README, gate step wiring, compile
Java done+tested (OdrTest, CoverageTest, check_pages ok). Committing. C#, Perl, MATLAB, R still not done.
Last: Java committed (961c06e4). Not done: C#, Perl, MATLAB/Octave, R (pages still name the odr functions in Not in this language). Gate not run in full.
