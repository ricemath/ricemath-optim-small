# Worker notes demand-970e22ac
- Plan: move the three subprocess command lists of native_math in python/tests/test_replay.py into a platform helper (win32 uses cargo/rustc, dll name), add a no-build test, and fix the ruff errors (S603) without suppression.
- Scope: python/tests/ only; gate must stay green.
