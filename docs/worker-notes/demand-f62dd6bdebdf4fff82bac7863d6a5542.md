Fix the author post-check findings in the existing Python ctypes package.
Read the project plan and provenance rules before changing source.
Keep the table-driven API and verify typing, focused tests, and the project gate.
Baseline Python tests passed; made exports explicit, narrowed AST/dataclass test types, and folded default options into the function factory.
Focused checks: 89 pytest cases pass, Pyright reports zero errors; removed three redundant helpers and fixed the Refurb environment merge finding. Full gate is running.
Gate reached Go static analysis after Rust checks passed, then hit a read-only external cache; retrying with build caches under target/ and no gate changes.
Final Python refactor uses explicit dictionary lookups for exports, removes dynamic rebinding, and passes Ruff, Pyright, Refurb and the focused tests; Go checks are rebuilding in the writable cache.
