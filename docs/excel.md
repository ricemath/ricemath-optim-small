# OPTIMSMALL, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)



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
import * as odr from "../src/odr.ts";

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
  ["=OPTIMSMALL.BFGS_WORK_LEN(2)", (): Cell => functions.bfgs_work_len(2)],
  ["=OPTIMSMALL.BFGS_FD_WORK_LEN(2)", (): Cell => functions.bfgs_fd_work_len(2)],
  ["=OPTIMSMALL.LBFGS_WORK_LEN(3,5)", (): Cell => functions.lbfgs_work_len(3, 5)],
  ["=OPTIMSMALL.CHOLESKY_LOGDET({2},0)", (): Cell => functions.cholesky_logdet([[2]], 0)],
  ["=OPTIMSMALL.CHOLESKY_FACTOR({-1},1)", (): Cell => functions.cholesky_factor([[-1]], 1)],
  [
    '=OPTIMSMALL.CURVE_VALUE("logistic4",{0.1;1.3;0.7;4},2.5)',
    (): Cell => functions.curve_value("logistic4", [[0.1], [1.3], [0.7], [4]], 2.5),
  ],
  [
    '=OPTIMSMALL.CURVE_INVERSE("logistic4",{0.1;1.3;0.7;4},0.7)',
    (): Cell => functions.curve_inverse("logistic4", [[0.1], [1.3], [0.7], [4]], 0.7),
  ],
  [
    '=OPTIMSMALL.CURVE_HALF_RESPONSE("michaelisMenten",{2;3})',
    (): Cell => functions.curve_half_response("michaelisMenten", [[2], [3]]),
  ],
  [
    '=OPTIMSMALL.CURVE_WORK_LEN("logistic4",10)',
    (): Cell => functions.curve_work_len("logistic4", 10),
  ],
  [
    '=OPTIMSMALL.CURVE_INVERSE("logistic4",{0.1;1.3;0.7;4},5)',
    (): Cell => functions.curve_inverse("logistic4", [[0.1], [1.3], [0.7], [4]], 5),
  ],
  [
    "=OPTIMSMALL.NNLS({1,0;1,1;1,2},{4;2;1})",
    (): Cell =>
      functions.nnls(
        [
          [1, 0],
          [1, 1],
          [1, 2],
        ],
        [[4], [2], [1]],
      ),
  ],
  ["=OPTIMSMALL.NNLS_WORK_LEN(3,2)", (): Cell => functions.nnls_work_len(3, 2)],
  [
    "=OPTIMSMALL.BOUNDED_LEAST_SQUARES({1,0;1,1;1,2},{4;2;1},{0;0},{1;1})",
    (): Cell =>
      functions.bounded_least_squares(
        [
          [1, 0],
          [1, 1],
          [1, 2],
        ],
        [[4], [2], [1]],
        [[0], [0]],
        [[1], [1]],
      ),
  ],
  ["=OPTIMSMALL.ODR_WORK_LEN(10,2,1,1)", (): Cell => functions.odr_work_len(10, 2, 1, 1)],
  [
    "=OPTIMSMALL.ODR_LINE({0;1;2;3;4},{1.1;2.9;5.2;6.8;9.1},{0.1;0.1;0.1;0.1;0.1},{0.2;0.2;0.2;0.2;0.2})",
    (): Cell =>
      odr.odr_line(
        [[0], [1], [2], [3], [4]],
        [[1.1], [2.9], [5.2], [6.8], [9.1]],
        [[0.1], [0.1], [0.1], [0.1], [0.1]],
        [[0.2], [0.2], [0.2], [0.2], [0.2]],
      ),
  ],
  [
    "=OPTIMSMALL.ODR_POLYNOMIAL(6,{0;1;2},{1;2;3},{0.1;0.1;0.1},{0.1;0.1;0.1})",
    (): Cell =>
      odr.odr_polynomial(
        6,
        [[0], [1], [2]],
        [[1], [2], [3]],
        [[0.1], [0.1], [0.1]],
        [[0.1], [0.1], [0.1]],
      ),
  ],
  [
    "=OPTIMSMALL.ODR_EXPONENTIAL({0;1;2;3},{1.1;2.6;7.2;19.8},{0.05;0.05;0.05;0.05},{0.2;0.2;0.2;0.2})",
    (): Cell =>
      odr.odr_exponential(
        [[0], [1], [2], [3]],
        [[1.1], [2.6], [7.2], [19.8]],
        [[0.05], [0.05], [0.05], [0.05]],
        [[0.2], [0.2], [0.2], [0.2]],
      ),
  ],
  [
    "=OPTIMSMALL.ODR_POWER({1;2;3;4},{1.1;3.9;9.2;15.8},{0.05;0.05;0.05;0.05},{0.2;0.2;0.2;0.2})",
    (): Cell =>
      odr.odr_power(
        [[1], [2], [3], [4]],
        [[1.1], [3.9], [9.2], [15.8]],
        [[0.05], [0.05], [0.05], [0.05]],
        [[0.2], [0.2], [0.2], [0.2]],
      ),
  ],
  [
    "=OPTIMSMALL.ODR_CIRCLE({1,0;0,1.02;-0.99,0;0,-1.01;0.71,0.7},{0.02,0.02;0.02,0.02;0.02,0.02;0.02,0.02;0.02,0.02})",
    (): Cell =>
      odr.odr_circle(
        [
          [1, 0],
          [0, 1.02],
          [-0.99, 0],
          [0, -1.01],
          [0.71, 0.7],
        ],
        [
          [0.02, 0.02],
          [0.02, 0.02],
          [0.02, 0.02],
          [0.02, 0.02],
          [0.02, 0.02],
        ],
      ),
  ],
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
=OPTIMSMALL.BFGS_WORK_LEN(2) | 18.0000000000
=OPTIMSMALL.BFGS_FD_WORK_LEN(2) | 20.0000000000
=OPTIMSMALL.LBFGS_WORK_LEN(3,5) | 58.0000000000
=OPTIMSMALL.CHOLESKY_LOGDET({2},0) | #NUM!: InvalidInput (n): must be an integer in 1..4294967295
=OPTIMSMALL.CHOLESKY_FACTOR({-1},1) | #VALUE!: not_positive_definite:
=OPTIMSMALL.CURVE_VALUE("logistic4",{0.1;1.3;0.7;4},2.5) | 2.32235646388
=OPTIMSMALL.CURVE_INVERSE("logistic4",{0.1;1.3;0.7;4},0.7) | 0.542620723603
=OPTIMSMALL.CURVE_HALF_RESPONSE("michaelisMenten",{2;3}) | 20.0855369232
=OPTIMSMALL.CURVE_WORK_LEN("logistic4",10) | 104.000000000
=OPTIMSMALL.CURVE_INVERSE("logistic4",{0.1;1.3;0.7;4},5) | #NUM!: invalid_input (y): the signal is outside the two plateaus
=OPTIMSMALL.NNLS({1,0;1,1;1,2},{4;2;1}) | 2.33333333333; 0.00000000000
=OPTIMSMALL.NNLS_WORK_LEN(3,2) | 20.0000000000
=OPTIMSMALL.BOUNDED_LEAST_SQUARES({1,0;1,1;1,2},{4;2;1},{0;0},{1;1}) | 1.00000000000; 0.200000000000
=OPTIMSMALL.ODR_WORK_LEN(10,2,1,1) | 41.0000000000
=OPTIMSMALL.ODR_LINE({0;1;2;3;4},{1.1;2.9;5.2;6.8;9.1},{0.1;0.1;0.1;0.1;0.1},{0.2;0.2;0.2;0.2;0.2}) | 1.03464645346; 1.99267677327; 0.218737089674; 0.0893090042406; 1.34330529890; 3.00000000000
=OPTIMSMALL.ODR_POLYNOMIAL(6,{0;1;2},{1;2;3},{0.1;0.1;0.1},{0.1;0.1;0.1}) | #NUM!: InvalidInput (degree): must be an integer in 1..5
=OPTIMSMALL.ODR_EXPONENTIAL({0;1;2;3},{1.1;2.6;7.2;19.8},{0.05;0.05;0.05;0.05},{0.2;0.2;0.2;0.2}) | 0.982147686606; 0.999227664737; 0.100661559486; 0.0427016570171; 0.433204218332; 2.00000000000
=OPTIMSMALL.ODR_POWER({1;2;3;4},{1.1;3.9;9.2;15.8},{0.05;0.05;0.05;0.05},{0.2;0.2;0.2;0.2}) | 1.03630943419; 1.96891825273; 0.111973226435; 0.0866133564872; 0.695629342346; 2.00000000000
=OPTIMSMALL.ODR_CIRCLE({1,0;0,1.02;-0.99,0;0,-1.01;0.71,0.7},{0.02,0.02;0.02,0.02;0.02,0.02;0.02,0.02;0.02,0.02}) | 0.00192045573994; 0.00200277235902; 1.00285592905; 0.0130753790615; 0.0131065056542; 0.00925455962323; 1.32257764931; 2.00000000000
```

## Functions

Click a name to go to its section. Results spill as one column in row order. The rank-one update and the curve functions with several values spill one row (`CURVE_START` and `CURVE_COVARIANCE` spill a column). A scalar uses one cell. Leave empty cells below for a spill. A range is read row by row. The wrapper limits a list to 16777216 values.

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
| [`BFGS_WORK_LEN`](#bfgs_work_len) | Tells you how many spare numbers `bfgs` needs. |
| [`BFGS_FD_WORK_LEN`](#bfgs_fd_work_len) | Tells you how many spare numbers `bfgs_fd` needs. |
| [`LBFGS_WORK_LEN`](#lbfgs_work_len) | Tells you how many spare numbers `lbfgs` needs. |
| [`CURVE_VALUE`](#curve_value) | Gives the signal of a calibration curve at a concentration. |
| [`CURVE_GRADIENT`](#curve_gradient) | Gives the signal and its slope for each parameter. |
| [`CURVE_START`](#curve_start) | Gives start values for a fit from your data. |
| [`CURVE_WORK_LEN`](#curve_work_len) | Tells you how many spare numbers a fit of `m` points needs. |
| [`CURVE_FIT`](#curve_fit) | Fits the curve to your points and gives the parameters. |
| [`CURVE_COVARIANCE`](#curve_covariance) | Tells you how uncertain the fitted parameters are. |
| [`CURVE_VALUE_U`](#curve_value_u) | Gives the signal at a concentration and its standard deviation. |
| [`CURVE_INVERSE`](#curve_inverse) | Gives the concentration for a measured signal. |
| [`CURVE_INVERSE_U`](#curve_inverse_u) | Gives the concentration for a signal and its standard deviation. |
| [`CURVE_HALF_RESPONSE`](#curve_half_response) | Gives the concentration at half the response of the curve. |
| [`CURVE_HALF_RESPONSE_U`](#curve_half_response_u) | Gives the half-response concentration and its standard deviation. |
| [`NNLS`](#nnls) | Finds the best amounts that cannot be negative, so that the matrix times the amounts is close to your measurements. |
| [`NNLS_WEIGHTED`](#nnls_weighted) | The same, when each measurement has its own standard deviation. |
| [`BOUNDED_LEAST_SQUARES`](#bounded_least_squares) | Finds the best amounts when each amount must stay between a lower and an upper bound. |
| [`NNLS_COVARIANCE`](#nnls_covariance) | Tells you how uncertain the free amounts of a `NNLS` fit are. |
| [`NNLS_WITH_SUM_CONSTRAINT`](#nnls_with_sum_constraint) | Finds the best non-negative amounts when they must add up to a given total. |
| [`NNLS_WORK_LEN`](#nnls_work_len) | Tells you how many spare numbers the `NNLS` functions need. |
| [`ODR_LINE`](#odr_line) | Fits a straight line to points that have errors in x and in y. |
| [`ODR_POLYNOMIAL`](#odr_polynomial) | Fits a polynomial of degree 1 to 5 to points that have errors in x and in y. |
| [`ODR_EXPONENTIAL`](#odr_exponential) | Fits `y = a exp(b x)` to points that have errors in x and in y. |
| [`ODR_POWER`](#odr_power) | Fits the power law `y = a x^b` to points that have errors in x and in y. |
| [`ODR_CIRCLE`](#odr_circle) | Fits a circle to points that have errors in both coordinates. |
| [`ODR_WORK_LEN`](#odr_work_len) | Tells you how many spare numbers the fits with errors in x and y need. |

Not in this language: bracket_min, golden, brent_min, nelder_mead, powell, bfgs, bfgs_fd, lbfgs, levenberg_marquardt, levenberg_marquardt_fd, gradient_fd, jacobian_fd. These need a callback, and a cell cannot hold one. Use the [JavaScript page](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md).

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

### `BFGS_WORK_LEN`

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

- **Call:** type `=OPTIMSMALL.BFGS_WORK_LEN(2)` in a cell. The name is `OPTIMSMALL.BFGS_WORK_LEN`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | number | count | Number of inputs. | Whole number, 0 to 4294967295. |

- **Result:** One number: the work length. The result uses double precision.
- **Errors:** `#NUM!` when `n` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.BFGS_WORK_LEN(2) | 18.0000000000
```
- **Method:** Gives n n + 7 n: the inverse Hessian table and seven lists of n.

### `BFGS_FD_WORK_LEN`

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

- **Call:** type `=OPTIMSMALL.BFGS_FD_WORK_LEN(2)` in a cell. The name is `OPTIMSMALL.BFGS_FD_WORK_LEN`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | number | count | Number of inputs. | Whole number, 0 to 4294967295. |

- **Result:** One number: the work length. The result uses double precision.
- **Errors:** `#NUM!` when `n` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.BFGS_FD_WORK_LEN(2) | 20.0000000000
```
- **Method:** Gives n n + 8 n.

### `LBFGS_WORK_LEN`

**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

- **Call:** type `=OPTIMSMALL.LBFGS_WORK_LEN(3,5)` in a cell. The name is `OPTIMSMALL.LBFGS_WORK_LEN`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | number | count | Number of inputs. | Whole number, 0 to 4294967295. |
| history | number | count | Number of kept step pairs. | Whole number, 0 to 4294967295. |

- **Result:** One number: the work length. The result uses double precision.
- **Errors:** `#NUM!` when `n` or `history` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.LBFGS_WORK_LEN(3,5) | 58.0000000000
```
- **Method:** Gives 2 m n + 2 m + 6 n for m kept pairs.

### `CURVE_VALUE`

**In plain words:** Gives the signal of a calibration curve at a concentration. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_VALUE(...)` in a cell, with the inputs `curve, p, x`. Ranges are read row by row.
- **Result:** One number: the signal.
- **Errors:** `#NUM!` when `p` or `x` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.CURVE_VALUE("logistic4",{0.1;1.3;0.7;4},2.5) | 2.32235646388
```
- **Method:** Evaluates the curve formula.

### `CURVE_GRADIENT`

**In plain words:** Gives the signal and its slope for each parameter. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_GRADIENT(...)` in a cell, with the inputs `curve, p, x`. Ranges are read row by row.
- **Result:** One row: the signal, then one slope for each parameter.
- **Errors:** `#NUM!` when `p` or `x` is not valid.
- **Method:** Differentiates the curve formula.

### `CURVE_START`

**In plain words:** Gives start values for a fit from your data. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_START(...)` in a cell, with the inputs `curve, x, y`. Ranges are read row by row.
- **Result:** One column: the start values of the parameters.
- **Errors:** `#NUM!` when the data have no curve, for example equal signals at both ends.
- **Method:** Reads the plateaus and the middle of the data.

### `CURVE_WORK_LEN`

**In plain words:** Tells you how many spare numbers a fit of `m` points needs. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_WORK_LEN(...)` in a cell, with the inputs `curve, m`. Ranges are read row by row.
- **Result:** One number: the work length.
- **Errors:** `#NUM!` when `m` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.CURVE_WORK_LEN("logistic4",10) | 104.000000000
```
- **Method:** Adds the sizes of the fit and covariance tables.

### `CURVE_FIT`

**In plain words:** Fits the curve to your points and gives the parameters. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_FIT(...)` in a cell, with the inputs `curve, x, y, weights`. Ranges are read row by row.
- **Result:** One row: half the weighted squared residual, iterations, evaluations, Jacobians, stop code, then the fitted parameters. The fit starts from `CURVE_START` and uses fixed tolerances (1e-13 on the step and on the cost, at most 2000 iterations).
- **Errors:** `#NUM!` when the data or the weights are not valid. Use 1 for each weight for an unweighted fit.
- **Method:** Levenberg-Marquardt with weights.

### `CURVE_COVARIANCE`

**In plain words:** Tells you how uncertain the fitted parameters are. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_COVARIANCE(...)` in a cell, with the inputs `curve, x, weights, cost, p`. Ranges are read row by row.
- **Result:** One column: the covariance, row by row.
- **Errors:** `#NUM!` when there are not more points than parameters.
- **Method:** Scales the inverse normal matrix by the residual variance.

### `CURVE_VALUE_U`

**In plain words:** Gives the signal at a concentration and its standard deviation. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_VALUE_U(...)` in a cell, with the inputs `curve, p, cov, x`. Ranges are read row by row.
- **Result:** One row: the signal, then its standard deviation.
- **Errors:** `#NUM!` when an input is not valid.
- **Method:** First-order propagation of the covariance.

### `CURVE_INVERSE`

**In plain words:** Gives the concentration for a measured signal. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_INVERSE(...)` in a cell, with the inputs `curve, p, y`. Ranges are read row by row.
- **Result:** One number: the concentration.
- **Errors:** `#NUM!` when `y` is on or outside the plateaus (an example is in the checked output above).
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.CURVE_INVERSE("logistic4",{0.1;1.3;0.7;4},0.7) | 0.542620723603
```
- **Method:** Solves the curve formula for `x`.

### `CURVE_INVERSE_U`

**In plain words:** Gives the concentration for a signal and its standard deviation. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_INVERSE_U(...)` in a cell, with the inputs `curve, p, cov, y, sigma_y`. Ranges are read row by row.
- **Result:** One row: the concentration, then its standard deviation.
- **Errors:** `#NUM!` when an input is not valid.
- **Method:** First-order propagation of the covariance and of `sigma_y`.

### `CURVE_HALF_RESPONSE`

**In plain words:** Gives the concentration at half the response of the curve. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_HALF_RESPONSE(...)` in a cell, with the inputs `curve, p`. Ranges are read row by row.
- **Result:** One number: the concentration.
- **Errors:** `#NUM!` when `p` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.CURVE_HALF_RESPONSE("michaelisMenten",{2;3}) | 20.0855369232
```
- **Method:** Solves the curve formula at the middle signal.

### `CURVE_HALF_RESPONSE_U`

**In plain words:** Gives the half-response concentration and its standard deviation. `curve` is `"logistic4"`, `"logistic5"` or `"michaelisMenten"` (or 0, 1, 2). The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; `ln` is the natural logarithm.

- **Call:** type `=OPTIMSMALL.CURVE_HALF_RESPONSE_U(...)` in a cell, with the inputs `curve, p, cov`. Ranges are read row by row.
- **Result:** One row: the concentration, then its standard deviation.
- **Errors:** `#NUM!` when an input is not valid.
- **Method:** First-order propagation of the covariance.

### `NNLS`

**In plain words:** Finds the best amounts `x`, none below 0, so that `A x` is close to `b`. Use it for shares of components or mixing fractions. `a` is the matrix range with `m` rows and `n` columns (1 to 64 columns). `b` has one number for each row.

- **Call:** type `=OPTIMSMALL.NNLS(a, b)` in a cell. The plain call comes first: give the matrix range and the `b` range.
- **Result:** The amounts `x` in a column, `n` cells. They have the units of `b` per unit of the matrix.
- **Errors:** `#NUM!` when a value is not a number, a range is too short, `n` is above 64, or the free columns depend on each other.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.NNLS({1,0;1,1;1,2},{4;2;1}) | 2.33333333333; 0.00000000000
```
- **Method:** The active-set method with a Householder QR solve.

### `NNLS_WEIGHTED`

**In plain words:** Like `NNLS`, when each measurement has its own standard deviation `sigma` (a range with one number for each row, above 0, in the units of `b`).

- **Call:** type `=OPTIMSMALL.NNLS_WEIGHTED(a, b, sigma)` in a cell.
- **Result:** The amounts `x` in a column.
- **Errors:** `#NUM!` as for `NNLS`, or when a `sigma` is 0 or less.
- **Method:** Each row is divided by its `sigma`.

### `BOUNDED_LEAST_SQUARES`

**In plain words:** Finds the best amounts `x` with `lower <= x <= upper`. A bound can be a very large number for no bound.

- **Call:** type `=OPTIMSMALL.BOUNDED_LEAST_SQUARES(a, b, lower, upper)` in a cell. `lower` and `upper` have one number for each column of `a`.
- **Result:** The amounts `x` in a column.
- **Errors:** `#NUM!` as for `NNLS`, or when a lower bound is above its upper bound.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.BOUNDED_LEAST_SQUARES({1,0;1,1;1,2},{4;2;1},{0;0},{1;1}) | 1.00000000000; 0.200000000000
```
- **Method:** The active-set method with bounds.

### `NNLS_COVARIANCE`

**In plain words:** Tells you how uncertain the free amounts of a `NNLS` fit are, for the fixed set of free amounts.

- **Call:** type `=OPTIMSMALL.NNLS_COVARIANCE(a, x, residual_norm)` in a cell. `x` is the result of `NNLS`. `residual_norm` is in the units of `b`.
- **Result:** The `n` by `n` covariance table, row by row, in a column. Rows of amounts at 0 are 0.
- **Errors:** `#NUM!` when `m` is not larger than the number of free amounts, or an input is not valid.
- **Method:** The residual variance times the inverse of the normal matrix of the free columns. It is not valid near a bound.

### `NNLS_WITH_SUM_CONSTRAINT`

**In plain words:** Finds the best non-negative amounts that add up to `total`.

- **Call:** type `=OPTIMSMALL.NNLS_WITH_SUM_CONSTRAINT(a, b, total)` in a cell. `total` is 0 or more.
- **Result:** The amounts `x` in a column. The sum holds to about 1e-6 relative.
- **Errors:** `#NUM!` as for `NNLS`, or when `total` is negative or not a number.
- **Method:** One heavy row is added to the problem.

### `NNLS_WORK_LEN`

**In plain words:** Tells you how many spare numbers the `NNLS` functions need.

- **Call:** type `=OPTIMSMALL.NNLS_WORK_LEN(m, n)` in a cell.
- **Result:** One number: `m * n + 2 * m + 4 * n`.
- **Errors:** `#NUM!` when `m` or `n` is not valid.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.NNLS_WORK_LEN(3,2) | 20.0000000000
```
- **Method:** Adds the sizes of the tables.

### `ODR_LINE`

**In plain words:** Fits `y = b0 + b1 x` to points when both x and y have errors. `x`, `y`, `sigma_x` and `sigma_y` are ranges with one number for each point. The start value is the ordinary least-squares line.

- **Call:** type `=OPTIMSMALL.ODR_LINE(x, y, sigma_x, sigma_y)` in a cell. The plain call comes first: give the ranges and nothing else.
- **Result:** A column that spills: the parameters, then the standard error of each parameter (from the errors you give; multiply by the square root of `S / dof` when the errors are only relative), then `S` (the sum of squares, no unit) and `dof` (the degrees of freedom, `n - p`).
- **Errors:** `#NUM!` when a range has the wrong size, a value is not a number, a standard deviation is below 0, a matrix of a point is singular, or the search does not converge.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.ODR_LINE({0;1;2;3;4},{1.1;2.9;5.2;6.8;9.1},{0.1;0.1;0.1;0.1;0.1},{0.2;0.2;0.2;0.2;0.2}) | 1.03464645346; 1.99267677327; 0.218737089674; 0.0893090042406; 1.34330529890; 3.00000000000
```
- **Method:** Orthogonal distance regression with the Rust function `odr_fit` (see the Rust page): a model with the slopes written in the add-in, tight tolerances (1e-14), at most 10000 steps.

### `ODR_POLYNOMIAL`

**In plain words:** Fits a polynomial `b0 + b1 x + ... + bk x^k` of degree `k` from 1 to 5 to points when both x and y have errors. `degree` comes first; the other ranges are as in `ODR_LINE`.

- **Call:** type `=OPTIMSMALL.ODR_POLYNOMIAL(degree, x, y, sigma_x, sigma_y)` in a cell. The plain call comes first: give the ranges and nothing else.
- **Result:** A column that spills: the parameters, then the standard error of each parameter (from the errors you give; multiply by the square root of `S / dof` when the errors are only relative), then `S` (the sum of squares, no unit) and `dof` (the degrees of freedom, `n - p`).
- **Errors:** `#NUM!` when `degree` is not a whole number from 1 to 5, or as for `ODR_LINE`.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.ODR_POLYNOMIAL(6,{0;1;2},{1;2;3},{0.1;0.1;0.1},{0.1;0.1;0.1}) | #NUM!: InvalidInput (degree): must be an integer in 1..5
```
- **Method:** Orthogonal distance regression with the Rust function `odr_fit` (see the Rust page): a model with the slopes written in the add-in, tight tolerances (1e-14), at most 10000 steps.

### `ODR_EXPONENTIAL`

**In plain words:** Fits `y = a exp(b x)` to points when both x and y have errors. All `y` must be above 0. The start value comes from a straight-line fit of `ln y`.

- **Call:** type `=OPTIMSMALL.ODR_EXPONENTIAL(x, y, sigma_x, sigma_y)` in a cell. The plain call comes first: give the ranges and nothing else.
- **Result:** A column that spills: the parameters, then the standard error of each parameter (from the errors you give; multiply by the square root of `S / dof` when the errors are only relative), then `S` (the sum of squares, no unit) and `dof` (the degrees of freedom, `n - p`).
- **Errors:** `#NUM!` when a `y` is 0 or less, or as for `ODR_LINE`.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.ODR_EXPONENTIAL({0;1;2;3},{1.1;2.6;7.2;19.8},{0.05;0.05;0.05;0.05},{0.2;0.2;0.2;0.2}) | 0.982147686606; 0.999227664737; 0.100661559486; 0.0427016570171; 0.433204218332; 2.00000000000
```
- **Method:** Orthogonal distance regression with the Rust function `odr_fit` (see the Rust page): a model with the slopes written in the add-in, tight tolerances (1e-14), at most 10000 steps.

### `ODR_POWER`

**In plain words:** Fits the power law `y = a x^b` to points when both x and y have errors. All `x` and `y` must be above 0. The start value comes from a straight-line fit of `ln y` against `ln x`.

- **Call:** type `=OPTIMSMALL.ODR_POWER(x, y, sigma_x, sigma_y)` in a cell. The plain call comes first: give the ranges and nothing else.
- **Result:** A column that spills: the parameters, then the standard error of each parameter (from the errors you give; multiply by the square root of `S / dof` when the errors are only relative), then `S` (the sum of squares, no unit) and `dof` (the degrees of freedom, `n - p`).
- **Errors:** `#NUM!` when an `x` or a `y` is 0 or less, or as for `ODR_LINE`.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.ODR_POWER({1;2;3;4},{1.1;3.9;9.2;15.8},{0.05;0.05;0.05;0.05},{0.2;0.2;0.2;0.2}) | 1.03630943419; 1.96891825273; 0.111973226435; 0.0866133564872; 0.695629342346; 2.00000000000
```
- **Method:** Orthogonal distance regression with the Rust function `odr_fit` (see the Rust page): a model with the slopes written in the add-in, tight tolerances (1e-14), at most 10000 steps.

### `ODR_CIRCLE`

**In plain words:** Fits a circle to points when both coordinates have errors. `points` is a range with `n` rows and two columns (at least 3 rows); `sigma` has the same shape. The start value is the centre of the points and their mean distance from it.

- **Call:** type `=OPTIMSMALL.ODR_CIRCLE(points, sigma)` in a cell. The plain call comes first: give the ranges and nothing else.
- **Result:** A column that spills: the centre in the first coordinate, the centre in the second, the radius, their three standard errors, then `S` and `dof` (`n - 3`).
- **Errors:** `#NUM!` when `points` does not have `n` rows of two numbers with `n` at least 3, `sigma` has another shape, or as for `ODR_LINE`.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.ODR_CIRCLE({1,0;0,1.02;-0.99,0;0,-1.01;0.71,0.7},{0.02,0.02;0.02,0.02;0.02,0.02;0.02,0.02;0.02,0.02}) | 0.00192045573994; 0.00200277235902; 1.00285592905; 0.0130753790615; 0.0131065056542; 0.00925455962323; 1.32257764931; 2.00000000000
```
- **Method:** Orthogonal distance regression with the Rust function `odr_fit_implicit`; start value and tolerances as for `ODR_LINE`.

### `ODR_WORK_LEN`

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need. The add-in makes the work list itself, so you rarely need this.

- **Call:** type `=OPTIMSMALL.ODR_WORK_LEN(n, p, m, q)` in a cell. The plain call comes first: give the ranges and nothing else.
- **Result:** The number of entries in the work list, a whole number.
- **Errors:** `#NUM!` when a value is not a whole number from 0 to 4294967295.
- **Example:** the formula and the cell result (checked by `excel/tests/docs.test.ts`):

```text
=OPTIMSMALL.ODR_WORK_LEN(10,2,1,1) | 41.0000000000
```
- **Method:** It adds the sizes of the lists.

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

Not in this language: odr_fit, odr_fit_cov, odr_fit_fd, odr_fit_implicit, odr_fixed. These need a callback for the model, and a cell cannot hold one. The add-in offers the fixed models of the six `ODR_` functions above: straight line, polynomial to degree 5, exponential, power law and circle. For your own model use the [JavaScript page](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md). `odr_work_len` is `ODR_WORK_LEN`.
