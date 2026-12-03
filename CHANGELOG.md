# Changelog

## Unreleased

- Python package `python/ricemath_optim_small` (standard-library ctypes, f64 and f32, equal-bit fixture and thread tests, checked example and guide, not published; no wheel).

- C library `capi/` (static and shared library, generated header `capi/include/ricemath_optimsmall.h`, every function in f64 and f32 with C callbacks, no_std static library, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (every function in f64 and f32, Node example checked by the gate, not published).

## 0.1.0 (not yet published)

- Shared API: sealed `Float` (`f32`, `f64`, `libm`), `Error`, `Options`, `Stop`, `Scalar`,
  `Bracket`, `Minimum` and `VERSION`; no allocation, optional `std`, no unsafe code.
- Bounded 1-D minimization: `golden` and `brent_min`; downhill bracketing: `bracket_min`.
- Derivative-free minimization: `nelder_mead`, `nelder_mead_work_len`, `powell` and
  `powell_work_len`.
- Nonlinear least squares: `levenberg_marquardt`, `levenberg_marquardt_fd` and `lm_work_len`;
  fitted-parameter `covariance`.
- Helpers: `cholesky_factor`, `cholesky_solve`, `gradient_fd` and `jacobian_fd`.
- All functions re-exported at the crate root. Oracle fixtures for both float types, independent
  mpmath validation, scipy/numpy checks and evaluation-count/property tests.
- Committed [validation report](docs/validation-report.json), compared by
  `tests/validation_report.rs`; README measurements and examples, lint standard v1 and offline gate.
- [Owner release checklist](docs/release-checklist-0.1.md). Version 0.1.0 is prepared;
  `publish = false` remains set and nothing is on crates.io yet.
