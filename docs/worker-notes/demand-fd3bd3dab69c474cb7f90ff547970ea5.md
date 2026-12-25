# Worker notes OPTIM-FIT-WITH-ERRORS-IN-BOTH-AXES-RS
- Plan: one core in src/odr.rs (ODR LM from the task formulas), wrappers odr_fit, _cov, _fd, _implicit, _fixed; work_len.
- Then generator tools/oracle/gen_odr.py (mpmath full-sum minimum), tests/odr.rs, spec, docs, CHANGELOG, lib.rs export.
- Gate not run whole (too long); run cargo test --test odr, clippy on the crate.
- src/odr.rs written (core+5 fns), lib.rs export; next: compile, clippy, tests
- odr.rs compiles, clippy clean; next gen_odr.py + tests/odr.rs
- gen_odr.py + tests/odr.rs written; run tests
- tests/odr.rs 18 pass; next spec, docs, README, functions.md, CHANGELOG, PLAN, language lines
- spec, docs, README, functions.md, CHANGELOG, PROVENANCE, language lines done; next: run clippy tests, readme/doc tests, commit
- generator made ruff clean; fixing doctests, then run focused tests
