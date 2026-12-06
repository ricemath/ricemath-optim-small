# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. Owner decision D55: this add-in is never code-signed. There is no
signing step or certificate placeholder in the build.

## Which route

The [Office.js add-in](excel.md) works where Excel supports its custom functions
and shared runtime: web, Mac and Windows. It needs an HTTPS server. The XLL runs
in Windows desktop Excel, needs no web server, and avoids the JavaScript/wasm
transport, making it the faster route for large sheets; timings depend on the
workbook and host. Both routes use the same names, `OPTIMSMALL.<ID>`. Load only
one route in an Excel session to avoid name conflicts.

## Functions

All worksheet arithmetic is double precision (`f64`). Units belong to the caller:
`A` is matrix units, `B` right-hand-side units, `R` residual units and `U_i`
parameter units. Counts are dimensionless integers. The C exports below are
from the [C library](c-api.md); no callback is accepted by a worksheet function.
The LM, Nelder-Mead and Powell entries calculate workspace lengths, not fits or
minima. Use the C API for solvers that need callbacks.

Ranges flatten row by row. Inputs are copied and worksheet cells are unchanged.
Supply numeric cells, including finite numeric placeholders in output and scratch
ranges. Those placeholders supply storage lengths; their values are ignored.
Lengths in the table are minimum entry counts; excess entries are ignored.
Array results occupy **one row**, in row-major order. The rank-one update returns
its factor followed by its modified scratch vector in that row. Scalar results
occupy one cell. Leave enough adjacent cells for the result.

Dimensions are integers in `0..4294967295`, with `n >= 1` for matrix operations.
The rank-one update and covariance functions additionally require `n <= 32767`.
For the other matrix functions, `n*n <= 2147483647`; covariance also requires
`m*n <= 2147483647`. These bounds do not guarantee that memory or worksheet
space is available. Workspace counts accept zero dimensions; the adapter rejects
inputs whose conservative bound `m*n + 4*m + 2*n*n + 5*n + 1` exceeds `2^53-1`
(with `m = 0` for the one-argument helpers), so returned counts are exact numbers.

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

No worksheet argument takes an enum. At the boundary the cell type numbers are
`xltypeNum = 1`, `xltypeStr = 2`, `xltypeErr = 16`, `xltypeMulti = 64` and
`xltypeInt = 2048`. The error numbers are `xlerrValue = 15` and `xlerrNum = 36`.
These are adapter details, not numbers to enter in cells.

## Errors

| Condition | Excel cell |
|---|---|
| Invalid dimension, inadequate/non-numeric range, or C `INVALID_INPUT` / `NON_FINITE_VALUE` | `#NUM!` |
| Other C error, including a matrix that is not positive definite | `#VALUE!` |
| Result allocation failure | `#VALUE!` |

The adapter classifies a C status with `rm_optimsmall_error_kind`: invalid input
is kind 1 and non-finite value is kind 2. It returns an error cell, without the
C error detail or an Office.js hover message. An allocation failure while reading
an input range also follows the invalid-range `#NUM!` path.

## Build

From the checkout root, run the project gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps need `x86_64-w64-mingw32-gcc` (mingw-w64), an installed Rust
`x86_64-pc-windows-gnu` target, and Wine for execution. The owner installs these
outside the gate. Missing tools print `SKIPPED`; a skipped harness is not proof
that the add-in loads in Excel.

The gate builds the static C library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-optim-small-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-optim-small-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links `excel-xll/src/xll.c` as a shared library and
`excel-xll/tests/harness.c` as an executable against
`target/x86_64-pc-windows-gnu/release/libricemath_optim_small_capi.a` and the
reported native static libraries, in their reported order. The output is
`target/xll/ricemath_optimsmall.xll`; the test host is `target/xll/harness.exe`.
There is no separate runtime C-library DLL to install.

## Install and unblock

These are **owner steps**, not gate actions:

1. Copy `ricemath_optimsmall.xll` to a trusted folder on the Windows computer.
2. Before adding a downloaded file, right-click that XLL in File Explorer,
   choose **Properties**, tick **Unblock**, and select **Apply**, then **OK**.
   If Unblock is absent, the file may already be unblocked. Unblock the copy
   that Excel will load.
3. Start 64-bit Excel. Open **File > Options > Add-ins**. In **Manage**, choose
   **Excel Add-ins**, select **Go**, then **Browse**. Select the copied XLL and
   enable its checkbox.
4. Enter one of the example formulas below. Load only one OPTIMSMALL add-in.

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about an
unsigned add-in. Verify the file's origin before accepting it; organizational
policy may prevent loading it. Unblocking removes the downloaded-file mark; it
does not sign the add-in or override organizational policy. A trusted folder
alone may not remove that mark. There is no certificate to install.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own minimal declarations for
the public Excel C interface, under the repository's `MIT OR Apache-2.0` licence.
No Microsoft SDK file is in the tree, used by the build, or fetched by the gate.
The header records that external reference text was not read in its offline
implementation; these declarations must not be described as copied from a public
reference or an SDK. This guide adds no external citation.

The declarations cover only the types and callbacks this adapter uses. Compile-time
size checks pin 64-bit pointers to 8 bytes, UTF-16 `XCHAR` to 2 bytes, `XLOPER12`
to 32 bytes and its type field offset to 24 bytes. The 24-byte union reserves the
space required by the public ABI. The Wine host checks registration and dispatch;
an owner check in actual Excel is still needed for installation behavior.

## Lint and tests

The gate uses mingw-w64 gcc with these flags for the XLL and harness:

```text
-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

It runs `clang-tidy` with `excel-xll/.clang-tidy` for the Windows target and
`cppcheck --platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11`. Missing analyzers print `SKIPPED`.
Exceptions use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` at the affected code.

The Wine harness emulates the Excel callbacks, checks all thirteen registrations,
compares UDF results bit for bit with the C library and native Rust fixture
results, and exercises invalid inputs. `excel-xll/tests/docs.c` is compiled into
the harness by inclusion. It requires one function table row per registered id,
prints the example through exported UDFs, and compares the marked output block
line by line. It reports the first differing document line, including expected
and actual text. It also rejects a missing document or an incomplete output block.

The gate generates native results and runs the host from the checkout root:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-optim-small-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_optimsmall.xll target/xll/fixture_results.tsv tests/fixtures
```

`target/xll/wine` isolates the Wine prefix; the DLL overrides disable Mono and
HTML components so the host needs neither. The document path defaults to
`docs/excel-xll.md`, relative to this working folder. An optional argument after
`tests/fixtures` selects a document copy for negative checks: change an example
line in the copy and the harness must exit nonzero and print that line.
The full gate must exit zero and end with `GATE GREEN`.

## Example

The harness prints these three UDF results from the linalg, covariance and LM
modules and one invalid-dimension error. Numbers use `%.12g` (12 significant
digits, omitting trailing zeros). Run the Wine command above to reproduce them;
its registration/replay summary lines are outside the checked example block.
These are demonstration inputs, not hand-written oracle fixtures.

Formulas use English Excel separators: commas between arguments and array
columns, semicolons between array rows. Adapt them for your locale. Semicolons
in the result text separate successive entries of the single output row.

<!-- expected output of the XLL harness example -->
```text
=OPTIMSMALL.CHOLESKY_FACTOR({4,2;2,3},2) | 2; 2; 1; 1.41421356237
=OPTIMSMALL.COVARIANCE({1;1},2,1,1,{0},{0;0}) | 1
=OPTIMSMALL.LM_WORK_LEN(3,2) | 26
=OPTIMSMALL.CHOLESKY_LOGDET({2},0) | #NUM!
```
