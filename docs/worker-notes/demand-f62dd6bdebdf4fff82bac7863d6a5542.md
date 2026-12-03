Review the existing Python binding work and the reported author checks.
Reduce function count using existing helpers without changing the public API.
Run Python checks and the project gate; keep changes within the authorized paths.
Baseline: 89 Python tests, Ruff and Refurb pass; AST confirms 14 functions in the factory module. Replace two context-manager boilerplate methods with standard-library behavior to meet 12.
After the change, the AST count is 12; Ruff lint/format, Refurb, and all 89 Python tests pass. The full project gate is running.
Full gate passed Rust tests/docs/no_std, then Staticcheck failed writing its cache outside the writable checkout. Rerun with XDG_CACHE_HOME under target/; no source change is needed.
The writable-cache rerun passed Staticcheck (0 issues), Go race tests and cross builds, and the C smoke test (229 checks). Remaining gate steps cover examples and Python.
Complete: factory function count reduced from 14 to 12 using a dataclass and AbstractContextManager; direct Refurb and Ruff pass, all 89 Python tests pass, and the full gate exits 0 with GATE GREEN using a writable cache.
