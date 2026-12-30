# Release notes

## Unreleased

<!-- parts -->
- CI: the GitHub gate runs with corrected tool versions in the updated shared image.

- Pages: new pages for Kotlin, PHP, Swift and Visual Basic (package in preparation); the Languages line links to them; `tools/gate.sh` runs the `gate.sh` of each folder when it exists.
- C library: the shared library now names itself (`libricemath_optim_small_capi.so` on Linux, `@rpath/libricemath_optim_small_capi.dylib` on macOS), so a program that links with it no longer looks for the build folder of the build machine.
- CI: each wheel build of `wheels.yml` stages `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` first (`tools/python/stage_licences.sh`), and each wheel job checks their copies in its wheels before the upload (`tools/python/check_wheel_licences.py`); `tests/wheel_licences.rs` refuses a workflow without these calls.
- Licences: `NOTICE` has the licence texts of each crate that a compiled package contains (`tools/third_party_notices.py --write`; the gate runs `--check`). `libm` is listed as MIT only. The wheel, the npm package and the C archive copy `NOTICE` next to `LICENSE-MIT` and `LICENSE-APACHE`; `go/NOTICE` equals the root file.
- Tests: the Windows test manifest path in `tests/sverif.rs` is a TOML literal string, so backslashes are valid TOML. The Cholesky extras replay in `tests/cholesky_extras.rs` reads each size as `u64`; a row whose size does not fit into `usize` is counted as "not possible on this system" (32-bit systems), and every row runs on 64-bit systems.
- CI: `tools/gate.sh` and `release-ci.yml` test the unpacked crate package; tests that read files outside the package or start python3 are left out of it (`check_fn_docs`, `check_lints`, `doc_examples`, `validation_report`, `validation_report_coverage`, `language_coverage`, `odr_nist`, `odr_validation`, `platform_template`, `bibliography`, `capi/tests/c_release_workflow`) and still run in the gate and on the native systems.
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests. A newer push stops the older run of the same branch.
- Repository: the compiled Fortran module files (`fortran/**/*.mod`, `*.smod`) are no longer tracked by git; `tools/gate.sh` rejects them and `.gitignore` ignores them. The Fortran step builds them under `fortran/build/`.
- JavaScript with WebAssembly: `odrFit`, `odrFitCov`, `odrFitFd`, `odrFitImplicit`, `odrFixed` and `odrWorkLen` (`wasm/tests/odr.mjs`, npm page `wasm/js/README.md`).
- Go and Ada (native ports): `odr_fit`, `odr_fit_cov`, `odr_fit_fd`, `odr_fit_implicit`, `odr_fixed` and `odr_work_len` (Go `OdrFit` and others; Ada package `Generic_Odr`), tested against `tests/data/odr.tsv`.
- Excel add-in: the six `ODR_` functions for the fixed models straight line, polynomial to degree 5, exponential, power law and circle (`excel/tests/odr.test.ts`).
- Rust: validation of the fits with errors in x and in y: 9 problems with two independent oracle minima (`docs/pages/validation-odr.md`) and five NIST StRD sets with x error 0 (`docs/pages/validation-odr-nist.md`) and the guide `docs/pages/move-from-scipy-odr.md`; no change in `src/`.
- Rust: `odr_fit`, `odr_fit_cov`, `odr_fit_fd`, `odr_fit_implicit`, `odr_fixed` and `odr_work_len` fit a model with errors in x and in y (orthogonal distance regression). The C library (also with one fixed-model function, `odr_fit_model`, model numbers 0 to 4), Python (ctypes), C#, Java, Fortran, COBOL (fixed models only) and the Excel XLL (`ODR_FIT_MODEL`, fixed models only) have them now; Perl, MATLAB and Octave and R do not have them yet.
- Fortran, Excel XLL and COBOL: `nnls`, `nnls_weighted`, `bounded_least_squares` and `nnls_with_sum_constraint` in all three; `curve_covariance`, `curve_fit`, `curve_inverse` and `curve_half_response` (with the `_U` forms) in the XLL; `curve_start`, `curve_covariance`, `curve_inverse_u` and `curve_half_response_u` in COBOL; a test `tests/language_coverage.rs` reads the C header and names each function that a folder lacks.
- C library, C#, Java, Python, Perl, MATLAB and Octave, R, Fortran and COBOL: `bfgs`, `bfgs_fd`, `lbfgs` and the three work-size functions; the Excel XLL does not offer them (see `docs/excel-xll.md`).
- Go, Ada, and JavaScript with WebAssembly: `bfgs`, `bfgs_fd`, `lbfgs` and the three work-size functions (native ports in Go and Ada); the Excel add-in does not offer them.
- The NNLS and bounded least-squares functions are also in Go and Ada (native ports), JavaScript and WebAssembly, and the Excel add-in.
- The NNLS and bounded least-squares functions are in the C library, Python, C#, Java, Perl and R.
- Python: a source package that needs no built C library, and wheels for free-threaded Python 3.14t (`wheels.yml` jobs `sdist` and `freethreaded`, artifacts `extra-*`, not published).
- Calibration curves in the C library, C# and Java: `rm_optimsmall_curve_*` (11 functions, each with an `_f32` form except `curve_work_len`), `OptimSmall.Curve*` in C# and Java. Also in Python (ctypes), Perl, MATLAB and Octave, R and Fortran. The Excel add-in has no worksheet form of them.
- Rust: quasi-Newton minimization with a caller gradient in `ricemath_optim_small::bfgs`: `bfgs`, `bfgs_fd` (difference gradient) and `lbfgs`, with a strong Wolfe line search and the work-size functions `bfgs_work_len`, `bfgs_fd_work_len` and `lbfgs_work_len`.
- Rust: `ricemath_optim_small::nnls` with `nnls`, `nnls_weighted`, `bounded_least_squares`, `nnls_covariance`, `nnls_with_sum_constraint` and `nnls_work_len`: least squares with non-negative or bounded unknowns, for `n` up to 64.
- C library downloads: new archive for Windows on ARM64 and archives for the fixed processor levels x86-64-v3 and x86-64-v4 (Linux and Windows x86-64); the normal archives stay baseline.
- COBOL: the ten C library functions `bracket_min`, `brent_min`, `derivative_richardson`, `gradient_fd`, `gradient_richardson`, `hessian_fd`, `levenberg_marquardt_robust`, `levenberg_marquardt_weighted`, `nelder_mead_bounded` and `powell_bounded` are tested against the reference data (through the adapter `cobol/shim/rmcobol_shim.c`); the gate runs all tests of `cobol/`; new user page `cobol/README.md`.
- Rust: calibration curves in `ricemath_optim_small::calibration`: four- and five-parameter logistic and Michaelis-Menten curves with derivatives, start values, a weighted fit, parameter covariance, the inverse with its uncertainty and the half-response concentration.
- Go: the 11 calibration curve functions (`CurveValue`, `CurveFit`, `CurveInverse` and others) for four- and five-parameter logistic and Michaelis-Menten curves.
- Ada: `Gradient_FD`, `Gradient_Richardson`, `Derivative_Richardson`, `Hessian_FD`, `Covariance_Unscaled`, `Standard_Errors`, `Correlation` and `Levenberg_Marquardt_Robust`, tested against the reference tables.
- Ada: the 11 calibration curve functions in `Generic_Calibration` (`Curve_Value`, `Curve_Fit`, `Curve_Inverse` and others), with a weighted `Levenberg_Marquardt_Weighted` and `Generic_Covariance`.
- WebAssembly and JavaScript: the 11 calibration curve functions (`curveValue`, `curveFit`, `curveInverse` and others).
- Excel add-in: the 11 calibration curve custom functions for four- and five-parameter logistic and Michaelis-Menten curves.
- C library in `capi/`: a static and a shared library with a header file. Each function works with `f64` and `f32` and takes C callbacks. A static library for `no_std` targets is also built.
- Go package in `go/`, built from a checkout.
- Perl, MATLAB and Octave, and Excel interfaces, built from a checkout.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 (2026-12-13)

- First release of the Python package `pyrmathoptimsmall` on PyPI.
- It calls the Rust library through the standard `ctypes` module. It works with `f64` and `f32`.

## JavaScript 0.1.1 (2026-12-10)

- First release of the npm package `@ricemath/optim-small`.
- It gives JavaScript and TypeScript programs every function of the library, in `f64` and `f32`, through WebAssembly.

## Rust 0.1.1 (2026-12-08)

- The version number is the same in the whole repository. The functions are the same as in 0.1.0.

## Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-optim-small` on crates.io.
- One-variable search: `golden` and `brent_min` find a minimum between two limits. `bracket_min` finds an interval that holds a minimum.
- Search without slopes: `nelder_mead` and `powell`, with `nelder_mead_work_len` and `powell_work_len` for the work space.
- Nonlinear least squares: `levenberg_marquardt`, `levenberg_marquardt_fd` and `lm_work_len`. `covariance` gives the uncertainty of the fitted values.
- Helpers: `cholesky_factor` and `cholesky_solve` for symmetric positive definite matrices, and `gradient_fd` and `jacobian_fd` for slopes.
- Shared types: `Float` (`f32` and `f64`), `Error`, `Options`, `Stop`, `Scalar`, `Bracket`, `Minimum` and `VERSION`.
- The library does not allocate memory. It has an optional `std` mode and no `unsafe` code.
- All functions are available at the crate root.
