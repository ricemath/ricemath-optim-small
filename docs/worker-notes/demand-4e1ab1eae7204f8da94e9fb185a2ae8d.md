Plan: rebuild python/README.md with a generator script kept outside the repo (examples run for real, output captured).
The 16 crate functions copy their plain words from docs/pages/functions.md; the other 15 Python functions get new plain words.
Then update pyproject.toml fields, test_readme.py (runs every example), and the gate.
