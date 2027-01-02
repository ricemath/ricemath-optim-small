# OPTIMSMALL XLL add-in, for Excel

This page holds the install and technical text of the XLL route. The main page, with every function in plain words, is [the Excel page](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md). Choose the XLL if you use 64-bit Excel for Windows and want no web server; otherwise use the Office add-in on the main page.

## Install

The XLL supports **64-bit Excel for Windows only**. It is not signed or published.
The add-in is never code-signed.

### Unblock and load

Do these steps by hand on your computer:

1. Copy `ricemath_optimsmall.xll` to a trusted folder on the Windows computer.
2. Before adding a downloaded XLL, right-click that copy in File Explorer, choose
   **Properties**, tick **Unblock**, then **Apply** and **OK**. If absent, the file
   may already be unblocked. Unblock the copy Excel will load.
3. In 64-bit Excel, open **File > Options > Add-ins**. Under **Manage**, select
   **Excel Add-ins > Go > Browse**, select the XLL and enable its checkbox.
4. Enter an example formula below. Load only one OPTIMSMALL add-in.

The add-in is never signed. Windows SmartScreen or Excel may warn about an unsigned add-in. Verify its
origin before accepting it. Unblock removes the downloaded-file mark; a trusted folder alone may not.
Organizational policy may prevent loading. There is no certificate to install.

### Build

Install mingw-w64 (`x86_64-w64-mingw32-gcc`), Rust's
`x86_64-pc-windows-gnu` target and Wine. Build the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-optim-small-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-optim-small-capi --lib --crate-type staticlib -- --print native-static-libs
```

## Which route

The [Office.js add-in](excel.md) supports web, Mac and Windows where Excel offers custom functions and a
shared runtime; it needs HTTPS. The XLL needs no web server and avoids JavaScript/wasm transport on Windows
desktop, making it faster for large sheets (timings vary). Both use `OPTIMSMALL.<ID>` names. Load only one
route per Excel session.

## Functions

Arithmetic is double precision (`f64`); units belong to the caller: `A` matrix units, `B` right-hand-side
units, `R` residual units, `U_i` parameter units; counts are dimensionless integers. The exports belong to the
[C library](c-api.md). LM, Nelder-Mead and Powell entries return workspace lengths; use the C API for solvers
requiring callbacks, which worksheets cannot accept.

Ranges flatten row by row; copied inputs leave worksheet cells unchanged. Output and scratch ranges require
finite numeric placeholders whose values are ignored. Counts below are minima; excess entries are ignored.
Arrays occupy one row in row-major order; rank-one update appends its modified vector. Scalars occupy one
cell. Leave sufficient adjacent cells for results.

Dimensions are integers in `0..4294967295`; matrix operations require `n >= 1`. Rank-one update and covariance
also require `n <= 32767`; other matrix operations require `n*n <= 2147483647`, covariance also `m*n <=
2147483647`. Memory and worksheet limits apply. Workspace helpers accept zero dimensions but reject `m*n + 4*m
+ 2*n*n + 5*n + 1 > 2^53-1` (`m = 0` for one-argument helpers), keeping counts exact.

| Excel name | Arguments in order, units and required lengths | C function |
|---|---|---|
| `OPTIMSMALL.CHOLESKY_FACTOR` | `matrix`: symmetric positive definite matrix (`A`), `n*n` entries; `n`. Reads lower triangle, preserves upper entries. Returns factor (`sqrt(A)`) with upper entries preserved. | `rm_optimsmall_cholesky_factor` |
| `OPTIMSMALL.CHOLESKY_SOLVE` | `matrix`: valid lower factor (`sqrt(A)`), `n*n` entries; `n`; `range`: right-hand side (`B`), `n` entries. Returns solution (`B/A`). | `rm_optimsmall_cholesky_solve` |
| `OPTIMSMALL.CHOLESKY_LOGDET` | `matrix`: lower factor, `n*n` entries with finite positive pivots; `n`. Returns dimensionless log determinant; normalize a dimensioned matrix first. | `rm_optimsmall_cholesky_logdet` |
| `OPTIMSMALL.CHOLESKY_INVERSE` | `matrix`: valid lower factor (`sqrt(A)`), `n*n` entries; `n`; `range`: `n*n` output placeholders. Returns inverse (`1/A`). | `rm_optimsmall_cholesky_inverse` |
| `OPTIMSMALL.CHOLESKY_RANK1_UPDATE` | `matrix`: lower factor (`sqrt(A)`), `n*n` entries with positive pivots; `n`; `range`: finite vector (`sqrt(A)`), `n` entries. Returns factor for `L L^T + v v^T` then modified vector, in factor units. | `rm_optimsmall_cholesky_rank1_update` |
| `OPTIMSMALL.COVARIANCE` | `jac`: `m*n` entries (`R/U_i`); `m > n`; `n`; `cost`: finite nonnegative half squared residual norm (`R²`); `cov`: `n*n` placeholders; `work`: `n*n+n` placeholders. Requires positive definite `J^T J`. Returns scaled covariance (`U_i U_j`). | `rm_optimsmall_covariance` |
| `OPTIMSMALL.COVARIANCE_UNSCALED` | `jac`: `m*n` entries (`R/U_i`); `m >= n`; `n`; `cov`: `n*n` placeholders; `work`: `n*n+n` placeholders. Requires positive definite `J^T J`. Returns `(J^T J)^-1` (`U_i U_j/R²`). | `rm_optimsmall_covariance_unscaled` |
| `OPTIMSMALL.STANDARD_ERRORS` | `matrix`: covariance (`U_i U_j`), `n*n` entries with finite nonnegative diagonal; `n`; `range`: `n` placeholders. Returns standard errors (`U_i`). | `rm_optimsmall_standard_errors` |
| `OPTIMSMALL.CORRELATION` | `matrix`: covariance (`U_i U_j`), `n*n` entries with finite positive diagonal; `n`; `range`: `n*n` placeholders. Returns dimensionless correlation with unit diagonal. | `rm_optimsmall_correlation` |
| `OPTIMSMALL.LM_WORK_LEN` | `m`, `n`: residual and parameter counts. Returns workspace length in double elements. | `rm_optimsmall_lm_work_len` |
| `OPTIMSMALL.LM_ROBUST_WORK_LEN` | `m`, `n`: residual and parameter counts. Returns robust LM workspace length in double elements. | `rm_optimsmall_lm_robust_work_len` |
| `OPTIMSMALL.NELDER_MEAD_WORK_LEN` | `n`: variable count. Returns workspace length in double elements. | `rm_optimsmall_nelder_mead_work_len` |
| `OPTIMSMALL.POWELL_WORK_LEN` | `n`: variable count. Returns workspace length in double elements. | `rm_optimsmall_powell_work_len` |
| `OPTIMSMALL.NNLS` | `a`: `m*n` entries; `m`; `n` (at most 64); `b`: `m` entries. Returns the `n` unknowns (not below 0), then the residual norm. | `rm_optimsmall_nnls` |
| `OPTIMSMALL.NNLS_WEIGHTED` | As `NNLS`, then `sigma`: `m` standard deviations, one for each row. Returns the `n` unknowns, then the residual norm of the scaled problem. | `rm_optimsmall_nnls_weighted` |
| `OPTIMSMALL.NNLS_WITH_SUM_CONSTRAINT` | As `NNLS`, then `total`: the sum that the unknowns must have (not below 0). Returns the `n` unknowns, then the residual norm. | `rm_optimsmall_nnls_with_sum_constraint` |
| `OPTIMSMALL.BOUNDED_LEAST_SQUARES` | As `NNLS`, then `lower` and `upper`: `n` bounds each. Returns the `n` unknowns, then the residual norm. | `rm_optimsmall_bounded_least_squares` |
| `OPTIMSMALL.CURVE_INVERSE` | `curve`: 0 (4-parameter logistic), 1 (5-parameter logistic) or 2 (Michaelis-Menten); `p`: parameters; `np`: parameter count; `y`: signal. Returns the concentration. | `rm_optimsmall_curve_inverse` |
| `OPTIMSMALL.CURVE_INVERSE_U` | As `CURVE_INVERSE`, with `cov`: `np*np` covariance of the parameters (after `p`, `np`) and `sigma_y`: standard deviation of `y` (last). Returns value, std_dev and note. | `rm_optimsmall_curve_inverse_u` |
| `OPTIMSMALL.CURVE_HALF_RESPONSE` | `curve`; `p`; `np`. Returns the concentration at half of the response range. | `rm_optimsmall_curve_half_response` |
| `OPTIMSMALL.CURVE_HALF_RESPONSE_U` | As `CURVE_HALF_RESPONSE`, then `cov`: `np*np` covariance of the parameters. Returns value, std_dev and note. | `rm_optimsmall_curve_half_response_u` |
| `OPTIMSMALL.CURVE_COVARIANCE` | `curve`; `x`: `m` concentrations; `m`; `w`: `m` weights; `p`: fitted parameters; `np`; `cost`: cost of the fit. Returns the `np*np` covariance in one row. | `rm_optimsmall_curve_covariance` |
| `OPTIMSMALL.CURVE_FIT` | `curve`; `x`: `m` concentrations; `y`: `m` signals; `w`: `m` weights; `m`; `p`: `np` start values; `np`. Returns the fitted parameters, then the cost. | `rm_optimsmall_curve_fit` |
| `OPTIMSMALL.ODR_FIT_MODEL` | `model`; `x`: `m` values; `y`: `m` values; `sigma_x`: `m` standard deviations; `sigma_y`: `m` standard deviations; `m`; `p`: `np` start values; `np`. Returns the fitted parameters, then the sum of squares. | `rm_optimsmall_odr_fit_model` |
| `OPTIMSMALL.CURVE_VALUE` | `curve`; `p`: parameters; `np`; `x`: concentration. Returns the signal. | `rm_optimsmall_curve_value` |
| `OPTIMSMALL.CURVE_GRADIENT` | As `CURVE_VALUE`. Returns signal followed by the `np` derivatives with respect to the parameters, in parameter order. | `rm_optimsmall_curve_gradient` |
| `OPTIMSMALL.CURVE_VALUE_U` | `curve`; `p`; `np`; `cov`: `np*np` parameter covariance; `x`. Returns signal, standard deviation and note. | `rm_optimsmall_curve_value_u` |
| `OPTIMSMALL.CURVE_START` | `curve`; `x`: concentrations; `y`: signals; `m`: point count (1 to 32767); `np`: parameter count (1 to 32). Returns `np` starting parameters. | `rm_optimsmall_curve_start` |
| `OPTIMSMALL.NNLS_COVARIANCE` | `a`: `m*n` matrix entries; `m` (1 to 32767); `n` (1 to 64); `x`: `n` fitted unknowns; `residual_norm`. Returns `n*n` covariance entries in one row, with zeros for fixed parameters. | `rm_optimsmall_nnls_covariance` |
| `OPTIMSMALL.VERSION` | No arguments. Returns the C library version as text. | `rm_optimsmall_version` |

Not offered: `bfgs`, `bfgs_fd`, `lbfgs`, `bfgs_work_len`, `bfgs_fd_work_len` and `lbfgs_work_len`. These functions need a rule that the library calls many times, and a worksheet cell cannot hold a rule. The work-size functions are of use only with the minimizers, so the add-in has none for them.

No argument takes an enum. Boundary types: `xltypeNum = 1`, `xltypeStr = 2`, `xltypeErr = 16`, `xltypeMulti =
64`, `xltypeInt = 2048`; errors: `xlerrValue = 15`, `xlerrNum = 36` (not cell inputs).

### Fits with errors in x and y

`ODR_FIT_MODEL` fits a fixed model to points that have errors in x and in y. `model` is 0 for a straight line
`a + b x`, 1 for a polynomial (`np` coefficients, 1 to 6), 2 for `a exp(b x)`, 3 for `a x^b` and 4 for a circle
(centre x, centre y, radius). The result is one row: the fitted parameters, then the sum of squares. An invalid
input gives `#NUM!`. The worksheet has no function for `odr_fit`, `odr_fit_cov`, `odr_fit_fd`, `odr_fit_implicit`,
`odr_fixed` and `odr_work_len`: they need a model rule that a cell cannot hold, or a work array that the add-in
makes itself. Use the [C library](c-api.md), C#, Java, Python, Perl, MATLAB, R or Fortran for them.

### Calibration curves

The worksheet has `CURVE_VALUE`, `CURVE_GRADIENT`, `CURVE_START`, `CURVE_VALUE_U`, `CURVE_FIT`,
`CURVE_COVARIANCE`, `CURVE_INVERSE`, `CURVE_INVERSE_U`, `CURVE_HALF_RESPONSE` and `CURVE_HALF_RESPONSE_U`.
The forms that end in `_U` take the parameter covariance; `CURVE_INVERSE_U` also takes `sigma_y`.
They return three cells: value, std_dev and note. The note is text.
The add-in allocates curve workspace internally. For `curve_work_len`, use the [C library](c-api.md),
C#, Java, Python, Perl, MATLAB, R or Fortran.

## Errors

| Condition | Excel cell |
|---|---|
| Invalid dimension, inadequate/non-numeric range, C `INVALID_INPUT` / `NON_FINITE_VALUE`, or allocation failure reading an input range | `#NUM!` |
| Other C error (including a matrix that is not positive definite), or result allocation failure | `#VALUE!` |

Classification uses `rm_optimsmall_error_kind`: invalid input is kind 1, non-finite value kind 2. Cells
contain no C error detail or Office.js hover message.

## Example

Three results cover linalg, covariance and LM; a fourth shows an invalid dimension. Numbers use `%.12g` (12
significant digits, trailing zeros omitted); summaries are outside the block. These demonstration inputs are
not oracle fixtures. Adapt English Excel separators to your locale: commas separate arguments/array columns;
semicolons separate array rows and output entries.

<!-- expected output of the XLL harness example -->
```text
=OPTIMSMALL.CHOLESKY_FACTOR({4,2;2,3},2) | 2; 2; 1; 1.41421356237
=OPTIMSMALL.COVARIANCE({1;1},2,1,1,{0},{0;0}) | 1
=OPTIMSMALL.LM_WORK_LEN(3,2) | 26
=OPTIMSMALL.CHOLESKY_LOGDET({2},0) | #NUM!
```

## Technical notes

### Build

The build has no signing step or certificate placeholder.

From the checkout root, run `nice -n 10 tools/gate.sh`. The owner installs mingw-w64
(`x86_64-w64-mingw32-gcc`), Rust's `x86_64-pc-windows-gnu` target and Wine outside the gate. A missing tool
prints `MISSING TOOL: name` and stops the gate. The commands in Install build the static C library.

The gate links `excel-xll/src/xll.c` and `excel-xll/tests/harness.c` (with `docs.c`) against
`target/x86_64-pc-windows-gnu/release/libricemath_optim_small_capi.a` plus reported native libraries in order.
Outputs: `target/xll/ricemath_optimsmall.xll`, `target/xll/harness.exe`; no C-library DLL needed.

### The declarations

`excel-xll/src/xll_abi.h` holds original minimal Excel C declarations under `MIT OR Apache-2.0`. No Microsoft
SDK file is in the tree, used or fetched. The header states external reference text was not read; these
declarations are not copied from a reference or SDK. No external citation is added. Compile-time checks pin
pointers to 8 bytes, UTF-16 `XCHAR` to 2, `XLOPER12` to 32, its type offset to 24; the 24-byte union reserves
ABI space. Wine checks registration/dispatch; owners check Excel installation.

### Lint and tests

The gate uses mingw-w64 gcc for the XLL and harness with:

```text
-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

It runs Windows-target `clang-tidy` with `excel-xll/.clang-tidy` and `cppcheck --platform=win64
--enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11`. A missing analyzer
prints `MISSING TOOL: name` and stops the gate. Exceptions use `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>` at
the affected code. The Wine host checks 24 registrations, invalid inputs, and bit equality with C and
native Rust fixtures. Its document check, `excel-xll/tests/docs.c`, requires one table row per id, compares live UDF
output with the marked block, and prints the first differing line (expected/actual). Missing
documents/incomplete blocks fail. Run:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-optim-small-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_optimsmall.xll target/xll/fixture_results.tsv tests/fixtures
```

The prefix is isolated in `target/xll/wine`; overrides disable Mono and HTML. The guide defaults to
`docs/excel-xll.md`, relative to this folder. An optional argument after `tests/fixtures` selects a copy:
changing an example line must fail and print that line. The gate must end with `GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

Batch calls pending: `rm_optimsmall_curve_inverse_batch`, `rm_optimsmall_curve_inverse_batch_f32`, `rm_optimsmall_curve_value_batch`, `rm_optimsmall_curve_value_batch_f32`: the other languages get the batch calls with a later task.
