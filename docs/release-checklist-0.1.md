# Owner checklist: release 0.1.0

Release preparation only: nothing has been published or tagged. The owner performs the first
publish. `publish = false` remains in the prepared manifest.

1. Review this checklist, the README measurements and the open points below. Decide whether to
   include `tests/fixtures/` and `tools/` in the published package. The task estimate was
   about 0.3 MB for fixtures; the observed size is recorded below.
2. Remove `publish = false` from `Cargo.toml` when ready to publish.
3. Run `tools/gate.sh`; require exit 0 and the last line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` and review the complete file list again.
5. Run `cargo publish --dry-run` and review the packaged crate and verification result.
6. Run `cargo publish` for the first publication of version 0.1.0.
7. Tag the released revision `v0.1.0`.

## Open points and validation limits

- No direct `argmin` comparison has been performed. The overlap note in `PLAN.md` is based on
  known capabilities; its code was not read. Revisit scope if `argmin` or `scirs2-optimize`
  covers no_std, f32 and fixtures; do not add a general framework.
- MSRV 1.85 has lint coverage, but no build with the 1.85 toolchain has been performed.
- No CI workflow is supplied; adding one remains an owner step.
- Speed is not measured. The broader platform matrix remains later work.
- The oracle mirror uses the host C math library; the crate uses libm. The fixture factor 4
  accounts for differences; fixture validation is not a proof over all inputs.
- Route X for `bracket_min` and `covariance` remains a property check without an independent
  library value. The Rust implementations now replay the fixtures in the validation report;
  the seed's missing Rust implementations are no longer an open point.

## Owner decisions retained from PLAN.md

- The argmin overlap rationale is a small no_std, allocation-free API with libm and fixtures;
  a direct comparison remains open, as above.
- No LP/QP or BOBYQA in 0.1. LP/QP needs an owner dependency decision; BOBYQA needs the paper
  and a larger implementation task. Box constraints are also outside 0.1.
- Nelder-Mead starts with `x + 0.05 max(|x_i|, 1) e_i`, giving at least 0.05 start size.
- Levenberg-Marquardt uses `A + mu I` and gain-ratio damping:
  `mu = mu max(1/3, 1 - (2 rho - 1)^3)`; `nu` doubles on rejection.
- `IterationLimit` is an error with the best value; 1-D errors also carry the best point,
  and slice methods leave it in `x`.

## Package contents observed during preparation

Command: `cargo package --offline --locked --list --allow-dirty`.
The list below records that command's output for the prepared checkout. Cargo generates
`Cargo.toml.orig` and `.cargo_vcs_info.json` for the package. Recheck after owner edits.

Both `tests/fixtures/` and `tools/` are included. Fixture files total 138,311 bytes
(about 0.14 MB); the owner decides whether to retain them.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-aa9073abe5054b69b8551e92503071fe.md`
- `rust-toolchain.toml`
- `spec/bracket.yaml`
- `spec/brent.yaml`
- `spec/covariance.yaml`
- `spec/diff.yaml`
- `spec/golden.yaml`
- `spec/linalg.yaml`
- `spec/lm.yaml`
- `spec/nelder_mead.yaml`
- `spec/powell.yaml`
- `src/bracket.rs`
- `src/brent.rs`
- `src/covariance.rs`
- `src/diff.rs`
- `src/error.rs`
- `src/float.rs`
- `src/golden.rs`
- `src/lib.rs`
- `src/linalg.rs`
- `src/lm.rs`
- `src/nelder_mead.rs`
- `src/options.rs`
- `src/outcome.rs`
- `src/powell.rs`
- `tests/bracket.rs`
- `tests/brent.rs`
- `tests/common/mod.rs`
- `tests/common/problems.rs`
- `tests/covariance.rs`
- `tests/diff.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/cases_f32.tsv`
- `tests/golden.rs`
- `tests/linalg.rs`
- `tests/lm.rs`
- `tests/nelder_mead.rs`
- `tests/powell.rs`
- `tests/problems.rs`
- `tests/replay_guard.rs`
- `tests/validation_report.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`
