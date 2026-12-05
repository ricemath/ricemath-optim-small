# Excel Office.js add-in

## Status

The Office.js add-in is implemented and nothing is published: no AppSource listing or npm package.
The Excel XLL chain follows this Office.js chain; its native library is separate from this add-in.
The package in `excel/` is private and has no runtime npm dependency.

## Functions

Use the namespace `OPTIMSMALL`, for example `=OPTIMSMALL.LM_WORK_LEN(3,2)`.
All arithmetic uses double precision (`f64`); there is no `f32` worksheet form.
Units belong to the caller. In the table, `A` denotes matrix units, `B` right-hand-side units,
`R` residual units and `U_i` parameter units. Counts are dimensionless.
All dimensions are integers at most 4294967295. Matrix functions require `n >= 1`;
workspace length functions also accept zero. Dimensions and workspace arithmetic must fit the
WebAssembly target's `usize`; this maximum is not a promise that a matrix of that size can be allocated.

Ranges flatten row by row. The lengths below are minimum entry counts; supply the exact counts
for portable use with the underlying Rust API. Inputs are copied and worksheet cells are unchanged.
Output-space and scratch ranges are required for the stated lengths, but their values are ignored.
Results spill as one column in row-major order, except the rank-one update, which spills one row
containing the factor followed by the modified vector. Scalar results occupy one cell.

| Excel name | Arguments in order, units and ranges | Rust function |
|---|---|---|
| `OPTIMSMALL.CHOLESKY_FACTOR` | `a`: symmetric positive definite matrix (`A`), at least `n*n` entries; `n >= 1`. Reads the lower triangle, preserves upper entries. Returns lower factor (`sqrt(A)`) with preserved upper entries. | `cholesky_factor` |
| `OPTIMSMALL.CHOLESKY_SOLVE` | `l`: lower factor (`sqrt(A)`), at least `n*n` entries; `n >= 1`; `b`: at least `n` entries (`B`). Supply a valid factor. Returns solution (`B/A`). | `cholesky_solve` |
| `OPTIMSMALL.CHOLESKY_LOGDET` | `l`: lower factor, at least `n*n` entries, finite positive pivots; `n >= 1`. Returns dimensionless log determinant; normalize a dimensioned matrix first. | `cholesky_logdet` |
| `OPTIMSMALL.CHOLESKY_INVERSE` | `l`: lower factor (`sqrt(A)`), at least `n*n` entries, finite positive pivots; `n >= 1`; `out`: at least `n*n` entries, values ignored. Returns inverse (`1/A`). | `cholesky_inverse` |
| `OPTIMSMALL.CHOLESKY_RANK1_UPDATE` | `l`: lower factor (`sqrt(A)`), at least `n*n` entries, positive pivots; `n >= 1`; `v`: finite vector (`sqrt(A)`), at least `n` entries. Returns factor for `L L^T + v v^T` and modified vector, both in factor units. | `cholesky_rank1_update` |
| `OPTIMSMALL.COVARIANCE` | `jac`: at least `m*n` row-major entries (`R/U_i`); `m > n`; `n >= 1`; `cost`: finite, nonnegative half squared residual norm (`R²`); `cov`: at least `n*n` entries; `work`: at least `n*n+n` entries, both values ignored. Requires positive definite `J^T J`. Returns scaled covariance (`U_i U_j`). | `covariance` |
| `OPTIMSMALL.COVARIANCE_UNSCALED` | `jac`: at least `m*n` row-major entries (`R/U_i`); `m >= n`; `n >= 1`; `cov`: at least `n*n` entries; `work`: at least `n*n+n` entries, both values ignored. Requires positive definite `J^T J`. Returns inverse normal matrix (`U_i U_j/R²`); for residuals normalized by known standard deviations, units are `U_i U_j`. | `covariance_unscaled` |
| `OPTIMSMALL.STANDARD_ERRORS` | `cov`: at least `n*n` row-major entries (`U_i U_j`), finite nonnegative diagonal; `n >= 1`; `se`: at least `n` entries, values ignored. Returns standard errors (`U_i`). | `standard_errors` |
| `OPTIMSMALL.CORRELATION` | `cov`: at least `n*n` row-major entries (`U_i U_j`), finite positive diagonal; `n >= 1`; `corr`: at least `n*n` entries, values ignored. Returns dimensionless correlations with unit diagonal. | `correlation` |
| `OPTIMSMALL.LM_WORK_LEN` | `m`, `n`: counts, each in `0..4294967295`. Returns workspace entry count. | `lm_work_len` |
| `OPTIMSMALL.LM_ROBUST_WORK_LEN` | `m`, `n`: counts, each in `0..4294967295`. Returns workspace entry count. | `lm_robust_work_len` |
| `OPTIMSMALL.NELDER_MEAD_WORK_LEN` | `n`: count in `0..4294967295`. Returns workspace entry count. | `nelder_mead_work_len` |
| `OPTIMSMALL.POWELL_WORK_LEN` | `n`: count in `0..4294967295`. Returns workspace entry count. | `powell_work_len` |

Counts above 2^53 are returned as decimal digit text to preserve their value.
The wrapper limits each list to 16777216 values; memory limits can be lower.

Functions requiring JavaScript callbacks have no Excel form: `golden`, `brent_min`, `bracket_min`,
`nelder_mead`, `powell`, `nelder_mead_bounded`, `powell_bounded`, `levenberg_marquardt`,
`levenberg_marquardt_fd`, `levenberg_marquardt_weighted`, `levenberg_marquardt_robust`,
`gradient_fd`, `gradient_richardson`, `hessian_fd`, `derivative_richardson` and `jacobian_fd`.
Use the [JavaScript wrapper](wasm.md) for these functions.

## Errors

The adapter maps the low byte of a wrapper status to an Excel error cell.

| Wrapper status kind | Cell |
|---|---|
| `INVALID_INPUT`, `NON_FINITE_VALUE` | `#NUM!` |
| `ITERATION_LIMIT`, `NOT_POSITIVE_DEFINITE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_CALL`, other kinds | `#VALUE!` |

Hover over an error cell to see the wrapper message: the kind, input field when supplied,
and reason. For example, an invalid dimension names `n` and its accepted range.
`#N/A` has a runtime error-code entry but no current wrapper-status mapping.
An exception outside `OptimSmallError` propagates to the host; the adapter does not translate it.

## How it works

The manifest selects `excel/src/functions.html` as the shared runtime page.
It loads Office.js and `register.js`. After `Office.onReady`, registration fetches the adjacent
`ricemath_optim_small_wasm.wasm`, loads it through `wasm/js/optim-small.js`, calls `setEngine`,
installs the Office error factory and associates every id with its TypeScript function.

`excel/generated/functions.json` is generated from the `@customfunction` and `@param` JSDoc in
`excel/src/functions.ts`. It supplies the worksheet ids, argument descriptions, and result shapes.
`node excel/tools/addin.mjs functions-json --check` checks it against that source.
The TypeScript functions flatten ranges and shape results; the wrapper transports calls to the
Rust WebAssembly module. Rust performs the numerical work, with transcendental operations through
`libm`. The add-in has one module instance in its shared runtime.

## Build and sideload

Owner steps (not run by the gate as a sideload or publication):

1. Install the Rust target once with `rustup target add wasm32-unknown-unknown` and install the
   JavaScript host tools listed below.
2. Build the module with
   `cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-optim-small-wasm`.
3. Put the host tool binaries on `PATH`, then run
   `node excel/tools/addin.mjs build target/excel/dist`.
   The build copies the module from `target/wasm/` if present, otherwise from the release target.
   Ensure that any existing `target/wasm/ricemath_optim_small_wasm.wasm` is the intended build.
4. Serve `target/excel/dist` as the HTTPS root on `localhost:3000`, with a certificate trusted by
   Excel. The manifest's `https://localhost:3000/` URLs are sideload placeholders, not hosted services.
   Keep the `excel/` and `wasm/` subdirectories in the output layout.
5. In Excel with custom functions and shared runtime support, use **Insert > Add-ins > Upload My Add-in**
   and select `target/excel/dist/excel/manifest.xml`. Load the add-in, then enter a formula above.

The build does not start a server, install a certificate or open Excel.
The local manifest check validates the repository's required resources and namespace.
An online `office-addin-manifest validate excel/manifest.xml` is a separate owner check;
it is not run by the gate. Nothing here publishes the add-in.

## Lint and tests

Host tools are installed outside the repository, by the owner:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. TypeScript is erasable syntax only.
A lint exception must use `// eslint-disable-next-line <rule> -- <reason>` on the affected line.
Keep files prettier clean; do not add runtime dependencies.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- `functions-json --check` against JSDoc.
- `tsc --strict --noEmit` for the source and Node tests.
- Strict type-checked typescript-eslint and `prettier --check`, plus the exception syntax check.
- `check-manifest` for local XML, namespace, version and resource checks.
- Native Rust fixture results and `node --experimental-strip-types --test excel/tests/*.test.ts`
  over the built wasm module, with `RICEMATH_OPTIM_SMALL_WASM` and `RICEMATH_OPTIM_SMALL_RESULTS` set.
- `node excel/tools/addin.mjs build target/excel/dist` to check the output layout.

These checks need no Excel host. Dispatch and replay tests check the f64 adapter against the wrapper
and native results. `excel/tests/docs.test.ts` runs this example, compares each output line and the
source block below, checks every metadata id is documented, and verifies that output mutations
report their document line. The full gate must exit zero and end with `GATE GREEN`.

## Example

Run `node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm`.
The first argument names the module. Numbers print with 12 significant digits.
The formulas use English Excel separators: commas between arguments and array columns,
semicolons between array rows. Adapt separators for your Excel locale.
Spilled results appear below in order, separated by semicolons. Error text represents the
cell code followed by the hover message. The source and output are checked by Node tests.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell result (spilled values in order; error hover message)
=OPTIMSMALL.CHOLESKY_FACTOR({4,2;2,3},2) | 2.00000000000; 2.00000000000; 1.00000000000; 1.41421356237
=OPTIMSMALL.COVARIANCE({1;1},2,1,1,{0},{0;0}) | 1.00000000000
=OPTIMSMALL.LM_WORK_LEN(3,2) | 26.0000000000
=OPTIMSMALL.NELDER_MEAD_WORK_LEN(2) | 15.0000000000
=OPTIMSMALL.POWELL_WORK_LEN(2) | 10.0000000000
=OPTIMSMALL.CHOLESKY_LOGDET({2},0) | #NUM!: InvalidInput (n): must be an integer in 1..4294967295
=OPTIMSMALL.CHOLESKY_FACTOR({-1},1) | #VALUE!: not_positive_definite:
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/optim-small.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
setEngine(await load(await readFile(path)));

type Cell = number | string | number[][];
const rows: [string, () => Cell][] = [
  [
    "=OPTIMSMALL.CHOLESKY_FACTOR({4,2;2,3},2)",
    (): Cell =>
      functions.cholesky_factor(
        [
          [4, 2],
          [2, 3],
        ],
        2,
      ),
  ],
  [
    "=OPTIMSMALL.COVARIANCE({1;1},2,1,1,{0},{0;0})",
    (): Cell => functions.covariance([[1], [1]], 2, 1, 1, [[0]], [[0], [0]]),
  ],
  ["=OPTIMSMALL.LM_WORK_LEN(3,2)", (): Cell => functions.lm_work_len(3, 2)],
  ["=OPTIMSMALL.NELDER_MEAD_WORK_LEN(2)", (): Cell => functions.nelder_mead_work_len(2)],
  ["=OPTIMSMALL.POWELL_WORK_LEN(2)", (): Cell => functions.powell_work_len(2)],
  ["=OPTIMSMALL.CHOLESKY_LOGDET({2},0)", (): Cell => functions.cholesky_logdet([[2]], 0)],
  ["=OPTIMSMALL.CHOLESKY_FACTOR({-1},1)", (): Cell => functions.cholesky_factor([[-1]], 1)],
];
console.log("Formula | Cell result (spilled values in order; error hover message)");
for (const [formula, calculate] of rows) {
  let result: string;
  try {
    const value = calculate();
    result = Array.isArray(value)
      ? value
          .flat()
          .map((x: number): string => x.toPrecision(12))
          .join("; ")
      : typeof value === "number"
        ? value.toPrecision(12)
        : value;
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    result = error.message.trimEnd();
  }
  console.log(`${formula} | ${result}`);
}
```
