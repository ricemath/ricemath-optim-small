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
