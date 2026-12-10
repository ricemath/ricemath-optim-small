Plan: move the three replay command lists in python/tests/test_replay.py into a platform helper; win32 uses cargo/rustc and callbacks.dll; add a no-build test. Windows commands cannot run on this Linux box.
Edited test_replay.py: added build_commands helper and test; next: wire native_math, run tests and gate.
