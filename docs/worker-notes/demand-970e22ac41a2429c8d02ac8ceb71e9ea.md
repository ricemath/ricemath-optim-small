# Worker notes demand-970e22ac
- Plan: move the three subprocess command lists of native_math in python/tests/test_replay.py into a platform helper (win32 uses cargo/rustc, dll name), add a no-build test, and fix the ruff errors (S603) without suppression.
- Scope: python/tests/ only; gate must stay green.
- Result: literal lists clear S603 for linux but win32 shutil.which element triggers S603 and bare names trigger S607. Gate still red (3 ruff errors). Stopping for owner: no suppression allowed.
