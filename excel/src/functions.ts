import { OptimSmallError, STATUS } from "../../wasm/js/optim-small.js";
import { call, column, dimension, engine } from "./engine.ts";

/**
 * Factors a symmetric positive definite matrix, preserving its upper triangle.
 * @customfunction CHOLESKY_FACTOR
 * @param a Matrix in caller units, row by row; at least n*n entries, lower triangle read.
 * @param n Dimensionless integer, 1..4294967295.
 * @returns Lower factor in square-root matrix units, with preserved upper entries, as a column.
 */
export function cholesky_factor(a: number[][], n: number): number[][] {
  return call((): number[][] => column(engine().f64.choleskyFactor(dimension(n), a.flat())));
}

/**
 * Solves L L^T x = b using a lower Cholesky factor.
 * @customfunction CHOLESKY_SOLVE
 * @param l Lower factor in square-root matrix units, row by row; at least n*n entries.
 * @param n Dimensionless integer, 1..4294967295.
 * @param b Right-hand side in caller units; at least n entries, row by row.
 * @returns Solution in right-hand-side units divided by matrix units, as a column.
 */
export function cholesky_solve(l: number[][], n: number, b: number[][]): number[][] {
  return call((): number[][] =>
    column(engine().f64.choleskySolve(dimension(n), l.flat(), b.flat())),
  );
}

/**
 * Computes twice the sum of logarithms of the lower factor diagonal.
 * @customfunction CHOLESKY_LOGDET
 * @param l Lower factor, row by row; at least n*n entries and positive pivots.
 * @param n Dimensionless integer, 1..4294967295.
 * @returns Dimensionless logarithm of the determinant.
 */
export function cholesky_logdet(l: number[][], n: number): number {
  return call((): number => engine().f64.choleskyLogdet(dimension(n), l.flat()));
}

/**
 * Computes the inverse of L L^T as a row-major list.
 * @customfunction CHOLESKY_INVERSE
 * @param l Lower factor in square-root matrix units; at least n*n entries and positive pivots.
 * @param n Dimensionless integer, 1..4294967295.
 * @param out Output-space range in inverse matrix units; at least n*n entries, values ignored.
 * @returns Inverse in reciprocal matrix units, row by row as a column.
 */
export function cholesky_inverse(l: number[][], n: number, out: number[][]): number[][] {
  return call((): number[][] => {
    dimension(n);
    if (out.flat().length < n * n) {
      throw new OptimSmallError(
        STATUS.INVALID_INPUT,
        "InvalidInput",
        "out",
        "must have n*n entries",
      );
    }
    return column(engine().f64.choleskyInverse(n, l.flat()));
  });
}
