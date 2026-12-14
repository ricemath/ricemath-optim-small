# OPTIMSMALL, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)



## Install

Excel has two routes. Both give the same formulas, `=OPTIMSMALL.<NAME>(...)`. Load only one route in an Excel session. Nothing is in a store or registry: build from a checkout.

- **Office add-in** (use this one first). It runs in web, Mac and Windows Excel with custom functions and a shared runtime. It needs a local HTTPS server. See the build steps in Technical notes.
- **XLL add-in.** It runs in 64-bit Excel for Windows only. It needs no web server and is faster on large sheets. It is not signed. See [the XLL page](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel-xll.md) for the install and the unblock steps.

Build the Office add-in from the checkout root:

1. `rustup target add wasm32-unknown-unknown`
2. `cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-optim-small-wasm`
3. `node excel/tools/addin.mjs build target/excel/dist`
4. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel trusts.
5. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/excel/manifest.xml`.

No import line is needed. Type a formula in a cell.

## Quick start

A formula that gets a result, and a formula that shows an error. Type them in cells. English separators are used: commas between arguments and array columns, semicolons between array rows.

- `=OPTIMSMALL.LM_WORK_LEN(3,2)` gives `26`.
- `=OPTIMSMALL.CHOLESKY_LOGDET({2},0)` gives `#NUM!`. Hover to see why.

This program runs the same calls through the add-in code. Run `node --experimental-strip-types excel/examples/example.ts <wasm file>`. Numbers print with 12 significant digits. A spilled result shows its values in order, separated by semicolons. An error shows the cell code and the hover message.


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

## Functions

Click a name to go to its section. Results spill as one column in row order. The rank-one update spills one row. A scalar uses one cell. Leave empty cells below for a spill. A range is read row by row. The wrapper limits a list to 16777216 values.

| Function | What it does |
|---|---|
| [`CHOLESKY_FACTOR`](#cholesky_factor) | Splits a symmetric matrix into a triangle that you can reuse. |
| [`CHOLESKY_SOLVE`](#cholesky_solve) | Solves a set of equations that has a symmetric matrix, after you have split the matrix. |
| [`CHOLESKY_LOGDET`](#cholesky_logdet) | Gives the logarithm of the determinant of a matrix from its factor. |
| [`CHOLESKY_INVERSE`](#cholesky_inverse) | Gives the inverse of a matrix from its factor. |
| [`CHOLESKY_RANK1_UPDATE`](#cholesky_rank1_update) | Changes a factor when you add a rank-one term to its matrix. |
| [`COVARIANCE`](#covariance) | Tells you how uncertain your fitted values are. |
| [`COVARIANCE_UNSCALED`](#covariance_unscaled) | Gives the uncertainty table of the model values without the scale of the residual variance. |
| [`STANDARD_ERRORS`](#standard_errors) | Gives the error bar of each model value from a covariance table. |
| [`CORRELATION`](#correlation) | Turns a covariance table into a table of correlations. |
| [`LM_WORK_LEN`](#lm_work_len) | Tells you how many spare numbers the two fitting functions need. |
| [`LM_ROBUST_WORK_LEN`](#lm_robust_work_len) | Tells you how many spare numbers the robust fit needs. |
| [`NELDER_MEAD_WORK_LEN`](#nelder_mead_work_len) | Tells you how many spare numbers `nelder_mead` needs. |
| [`POWELL_WORK_LEN`](#powell_work_len) | Tells you how many spare numbers `powell` needs. |

Not in this language: bracket_min, golden, brent_min, nelder_mead, powell, levenberg_marquardt, levenberg_marquardt_fd, gradient_fd, jacobian_fd. These need a callback, and a cell cannot hold one. Use the [JavaScript page](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md).

### `CHOLESKY_FACTOR`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

- **Call:** type `=OPTIMSMALL.CHOLESKY_FACTOR(A1:B2, 2)` in a cell. The name is `OPTIMSMALL.CHOLESKY_FACTOR`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | range | matrix unit | Symmetric positive definite matrix. Only the lower triangle counts. | At least `n*n` cells. |
| n | number | count | The size. | Whole number, 1 to 4294967295. |

- **Result:** The lower factor, spilled as one column in row order. The upper cells are as given. The result uses double precision.
- **Errors:** `#VALUE!` when the matrix is not positive definite: correct the matrix. `#NUM!` when `n` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.CHOLESKY_FACTOR({4,2;2,3},2) | 2.00000000000; 2.00000000000; 1.00000000000; 1.41421356237
=OPTIMSMALL.CHOLESKY_FACTOR({-1},1) | #VALUE!: not_positive_definite:
```
- **Method:** Writes the matrix as L times the mirror of L.

### `CHOLESKY_SOLVE`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

- **Call:** type `=OPTIMSMALL.CHOLESKY_SOLVE(A1:B2, 2, D1:D2)` in a cell. The name is `OPTIMSMALL.CHOLESKY_SOLVE`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | range | square root of matrix unit | The lower factor. | At least `n*n` cells, a valid factor. |
| n | number | count | The size. | Whole number, at least 1. |
| b | range | right-hand side unit | The right-hand side. | At least `n` cells. |

- **Result:** The answer, spilled as one column. Unit: right-hand side per matrix unit. The result uses double precision.
- **Errors:** `#NUM!` when `n` or a range is not valid.
- **Example:** `=OPTIMSMALL.CHOLESKY_SOLVE(A1:B2, 2, D1:D2)`. The result depends on your cells.
- **Method:** Solves forward, then backward.

### `CHOLESKY_LOGDET`

**In plain words:** Gives the logarithm of the determinant of a matrix from its factor.

- **Call:** type `=OPTIMSMALL.CHOLESKY_LOGDET(A1:B2, 2)` in a cell. The name is `OPTIMSMALL.CHOLESKY_LOGDET`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | range | matrix unit root | The lower factor. | Finite positive pivots. |
| n | number | count | The size. | Whole number, at least 1. |

- **Result:** One number, no unit. The result uses double precision.
- **Errors:** `#NUM!` when `n` is 0 or a range is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.CHOLESKY_LOGDET({2},0) | #NUM!: InvalidInput (n): must be an integer in 1..4294967295
```
- **Method:** Sums the logarithms of the diagonal.

### `CHOLESKY_INVERSE`

**In plain words:** Gives the inverse of a matrix from its factor.

- **Call:** type `=OPTIMSMALL.CHOLESKY_INVERSE(A1:B2, 2, F1:G2)` in a cell. The name is `OPTIMSMALL.CHOLESKY_INVERSE`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | range | square root of matrix unit | The lower factor. | At least `n*n` cells. |
| n | number | count | The size. | Whole number, at least 1. |
| out | range | none | Output space. Values are ignored. | At least `n*n` cells. |

- **Result:** The inverse, spilled as one column in row order. The result uses double precision.
- **Errors:** `#NUM!` when `n` or a range is not valid.
- **Example:** `=OPTIMSMALL.CHOLESKY_INVERSE(A1:B2, 2, F1:G2)`. The result depends on your cells.
- **Method:** Inverts the triangle and multiplies it with its mirror.

### `CHOLESKY_RANK1_UPDATE`

**In plain words:** Changes a factor when you add a rank-one term to its matrix.

- **Call:** type `=OPTIMSMALL.CHOLESKY_RANK1_UPDATE(A1:B2, 2, D1:D2)` in a cell. The name is `OPTIMSMALL.CHOLESKY_RANK1_UPDATE`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| l | range | square root of matrix unit | The lower factor. | Positive pivots. `n` at most 32767 in the XLL. |
| n | number | count | The size. | Whole number, at least 1. |
| v | range | square root of matrix unit | The update vector. | At least `n` finite cells. |

- **Result:** One row: the new factor, then the changed vector. The result uses double precision.
- **Errors:** `#NUM!` when an input is not valid. `#VALUE!` for other errors.
- **Example:** `=OPTIMSMALL.CHOLESKY_RANK1_UPDATE(A1:B2, 2, D1:D2)`. The result depends on your cells.
- **Method:** A rank-one update of the factor.

### `COVARIANCE`

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

- **Call:** type `=OPTIMSMALL.COVARIANCE(A1:B3, 3, 2, C1, E1:F2, G1:G6)` in a cell. The name is `OPTIMSMALL.COVARIANCE`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| jac | range | residual per parameter unit | Slope table, row by row. | At least `m*n` cells. |
| m, n | numbers | count | Residuals and model values. | `m` more than `n`, `n` at least 1. |
| cost | number | residual unit squared | Half the sum of the squared residuals. | Finite, at least 0. |
| cov, work | ranges | none | Output space and work space. Values are ignored. | `n*n` and `n*n+n` cells. |

- **Result:** The covariance table, spilled as one column. The square roots of its diagonal are the error bars. The result uses double precision.
- **Errors:** `#VALUE!` when the slope table is singular: remove a zero column. `#NUM!` for an invalid size or cost.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.COVARIANCE({1;1},2,1,1,{0},{0;0}) | 1.00000000000
```
- **Method:** Inverts the product of the slope table with itself and scales it by the residual variance.

### `COVARIANCE_UNSCALED`

**In plain words:** Gives the uncertainty table of the model values without the scale of the residual variance.

- **Call:** type `=OPTIMSMALL.COVARIANCE_UNSCALED(A1:B3, 3, 2, E1:F2, G1:G6)` in a cell. The name is `OPTIMSMALL.COVARIANCE_UNSCALED`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| jac | range | residual per parameter unit | Slope table, row by row. | At least `m*n` cells. |
| m, n | numbers | count | Residuals and model values. | `m` at least `n`. |
| cov, work | ranges | none | Output and work space. Values are ignored. | `n*n` and `n*n+n` cells. |

- **Result:** The table, spilled as one column. The result uses double precision.
- **Errors:** `#VALUE!` when the slope table is singular. `#NUM!` for an invalid size.
- **Example:** `=OPTIMSMALL.COVARIANCE_UNSCALED(A1:B3, 3, 2, E1:F2, G1:G6)`. The result depends on your cells.
- **Method:** Inverts the product of the slope table with itself.

### `STANDARD_ERRORS`

**In plain words:** Gives the error bar of each model value from a covariance table.

- **Call:** type `=OPTIMSMALL.STANDARD_ERRORS(A1:B2, 2, D1:D2)` in a cell. The name is `OPTIMSMALL.STANDARD_ERRORS`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| cov | range | parameter unit squared | Covariance table. | `n*n` cells, finite non-negative diagonal. |
| n | number | count | The size. | At least 1. |
| se | range | none | Output space. Values are ignored. | At least `n` cells. |

- **Result:** The error bars, spilled as one column. The result uses double precision.
- **Errors:** `#NUM!` when an input is not valid.
- **Example:** `=OPTIMSMALL.STANDARD_ERRORS(A1:B2, 2, D1:D2)`. The result depends on your cells.
- **Method:** Takes the square roots of the diagonal.

### `CORRELATION`

**In plain words:** Turns a covariance table into a table of correlations.

- **Call:** type `=OPTIMSMALL.CORRELATION(A1:B2, 2, D1:E2)` in a cell. The name is `OPTIMSMALL.CORRELATION`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| cov | range | parameter unit squared | Covariance table. | `n*n` cells, finite positive diagonal. |
| n | number | count | The size. | At least 1. |
| corr | range | none | Output space. Values are ignored. | At least `n*n` cells. |

- **Result:** The correlations, spilled as one column. The diagonal is 1. The result uses double precision.
- **Errors:** `#NUM!` when an input is not valid.
- **Example:** `=OPTIMSMALL.CORRELATION(A1:B2, 2, D1:E2)`. The result depends on your cells.
- **Method:** Divides each entry by the square roots of the two diagonal entries.

### `LM_WORK_LEN`

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

- **Call:** type `=OPTIMSMALL.LM_WORK_LEN(3,2)` in a cell. The name is `OPTIMSMALL.LM_WORK_LEN`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m, n | numbers | count | Residuals and model values. | Whole numbers, 0 to 4294967295. |

- **Result:** One number: the work length. The result uses double precision.
- **Errors:** `#NUM!` when a count is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.LM_WORK_LEN(3,2) | 26.0000000000
```
- **Method:** Adds the sizes of the slope table, the residuals and the step tables.

### `LM_ROBUST_WORK_LEN`

**In plain words:** Tells you how many spare numbers the robust fit needs.

- **Call:** type `=OPTIMSMALL.LM_ROBUST_WORK_LEN(3,2)` in a cell. The name is `OPTIMSMALL.LM_ROBUST_WORK_LEN`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| m, n | numbers | count | Residuals and model values. | Whole numbers, 0 to 4294967295. |

- **Result:** One number: the work length. The result uses double precision.
- **Errors:** `#NUM!` when a count is not valid.
- **Example:** `=OPTIMSMALL.LM_ROBUST_WORK_LEN(3,2)`. The result depends on your cells.
- **Method:** Adds the sizes of the tables of the robust fit.

### `NELDER_MEAD_WORK_LEN`

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

- **Call:** type `=OPTIMSMALL.NELDER_MEAD_WORK_LEN(2)` in a cell. The name is `OPTIMSMALL.NELDER_MEAD_WORK_LEN`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | number | count | Number of inputs. | Whole number, 0 to 4294967295. |

- **Result:** One number: the work length. The result uses double precision.
- **Errors:** `#NUM!` when `n` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.NELDER_MEAD_WORK_LEN(2) | 15.0000000000
```
- **Method:** Adds the sizes of the simplex, its values, the centre and two trial points.

### `POWELL_WORK_LEN`

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

- **Call:** type `=OPTIMSMALL.POWELL_WORK_LEN(2)` in a cell. The name is `OPTIMSMALL.POWELL_WORK_LEN`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | number | count | Number of inputs. | Whole number, 0 to 4294967295. |

- **Result:** One number: the work length. The result uses double precision.
- **Errors:** `#NUM!` when `n` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.POWELL_WORK_LEN(2) | 10.0000000000
```
- **Method:** Adds the sizes of the direction table and trial points.

## Errors

| Cell | Cause | What to correct |
|---|---|---|
| `#NUM!` | The input is not valid or not finite: a size outside its limits, a range that is too short, or a value that is not a number. | Correct the size, the range or the value. |
| `#VALUE!` | Another error, for example a matrix that is not positive definite. | Check the matrix. |

In the Office add-in, hover over the error cell to see the kind, the input field and the reason. The XLL shows only the error code. An exception that the adapter does not know goes to Excel as it is.

## Number types

All arithmetic uses double precision (`f64`). There is no single precision form in a cell. A count above 2^53 shows as text with decimal digits, so that it keeps its value. Dimensions are whole numbers up to 4294967295; the XLL has smaller limits for some functions (see [the XLL page](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel-xll.md)).

## Accuracy

The test data holds 1,014 rows: 545 for `f64` and 469 for `f32`, with 120 rows that expect an error. The expected values come from an independent calculation with 70 digits. The Excel tests replay the `f64` rows through the add-in code and compare the bits with the Rust core. The largest difference from the Rust core is 0 bits. See the [validation report](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/validation-report.json).


## Release notes

Newest first. Only changes that a user of this page can see.

- **Unreleased:** the Office add-in and the XLL, built from a checkout, with the 13 functions that take no callback.
- **0.1.1:** the version of the Rust core that this page calls.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-optim-small/issues).


## Technical notes

### Status

The Office add-in is implemented and not published (no AppSource listing, no npm package). The package in `excel/` is private and has no runtime npm dependency. The XLL has [its own page](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel-xll.md).

### How it works

The manifest selects `excel/src/functions.html` as the shared runtime page. It loads Office.js and `register.js`. After `Office.onReady`, registration fetches `ricemath_optim_small_wasm.wasm`, loads it through `wasm/js/optim-small.js`, calls `setEngine`, installs the Office error factory and links every id to its TypeScript function. `excel/generated/functions.json` comes from the `@customfunction` and `@param` JSDoc in `excel/src/functions.ts`; `node excel/tools/addin.mjs functions-json --check` checks it.

### Build and sideload

These are owner steps (the gate does not sideload or publish). The build copies the module from `target/wasm/` if present, otherwise from the release target; check that an old `target/wasm/ricemath_optim_small_wasm.wasm` is the build you want. The manifest URLs `https://localhost:3000/` are sideload placeholders. An online `office-addin-manifest validate excel/manifest.xml` is a separate owner check.

### Lint and tests

Host tools are installed outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another prefix. Run `nice -n 10 tools/gate.sh`. The Excel steps are: `functions-json --check`, `tsc --strict --noEmit`, typescript-eslint and `prettier --check`, `check-manifest`, `node --experimental-strip-types --test excel/tests/*.test.ts` over the built wasm module, and `node excel/tools/addin.mjs build target/excel/dist`. A lint exception uses `// eslint-disable-next-line <rule> -- <reason>`. `excel/tests/docs.test.ts` runs the example, compares each output line, checks the TypeScript block, checks that every function id has a section, and checks that each example in a function section is a line of the output block. The gate must end with `GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
