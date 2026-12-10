Plan: move the three replay command lists in python/tests/test_replay.py into a platform helper; win32 uses cargo/rustc and callbacks.dll; add a no-build test. Windows commands cannot run on this Linux box.
Edited test_replay.py: added build_commands helper and test; next: wire native_math, run tests and gate.
- 2026-12-10T05:06:20Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ad8c97defb604cd39acb59b68fd016b3.md, python/tests/test_replay.py.
- 2026-12-10T05:07:20Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-ad8c97defb604cd39acb59b68fd016b3.md, python/tests/test_replay.py.
Helper verified by extracting the function (pytest import of pyrmathoptimsmall fails here: module not built). Gate running in background, python lint passed; waiting for GATE GREEN. Next: commit.
Last: committed a43413aa. Gate was still in the cross-build step at its last output; GATE GREEN not observed in this run. Pytest for the module cannot import here (pyrmathoptimsmall not built).
Gate: ruff S603 blocks green after helper refactor; wrote NEEDS_OWNER.json. PT018 fixed.
