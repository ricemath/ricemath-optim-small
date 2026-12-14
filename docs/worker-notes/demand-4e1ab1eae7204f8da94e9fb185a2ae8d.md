Plan: rebuild python/README.md with a generator script kept outside the repo (examples run for real, output captured).
The 16 crate functions copy their plain words from docs/pages/functions.md; the other 15 Python functions get new plain words.
Then update pyproject.toml fields, test_readme.py (runs every example), and the gate.
- 2026-12-14T09:45:39Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-4e1ab1eae7204f8da94e9fb185a2ae8d.md.
- 2026-12-14T09:46:39Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-4e1ab1eae7204f8da94e9fb185a2ae8d.md.
- 2026-12-14T09:47:40Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-4e1ab1eae7204f8da94e9fb185a2ae8d.md.
- gen script built README (31 functions), check_pages ok; next: verify outputs, pyproject, test_readme
