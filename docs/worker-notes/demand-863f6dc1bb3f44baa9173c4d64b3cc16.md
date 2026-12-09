# Worker notes
Plan: the branch already holds the optimizer sweeps; the committed dev-001 merge left conflict markers.
Resolve them (keep both sides), regenerate the table with tools/sverif/fresh_points.py, run tests and the gate.
Why: tests only; no src, spec or fixture change.
- 2026-12-09T00:38:42Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/npm.yml, .github/workflows/release.yml, .github/workflows/wheels.yml, .gitignore, CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, docs/mutants/5-float-diff.md, docs/mutants/6-float-diff.md.
- 2026-12-09T00:39:42Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/npm.yml, .github/workflows/release.yml, .github/workflows/wheels.yml, .gitignore, CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, docs/mutants/5-float-diff.md, docs/mutants/6-float-diff.md.
- 2026-12-09T00:40:43Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/npm.yml, .github/workflows/release.yml, .github/workflows/wheels.yml, .gitignore, CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, docs/mutants/5-float-diff.md, docs/mutants/6-float-diff.md.
