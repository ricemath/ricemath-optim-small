import type { CurveName } from "../../wasm/js/optim-small.js";
import { call, column, dimension, engine, range } from "./engine.ts";

/**
 * Factors a symmetric positive definite matrix, preserving its upper triangle.
 * @customfunction CHOLESKY_FACTOR
 * @param a Matrix in caller units, row by row; at least n*n entries, lower triangle read.
 * @param n Dimensionless integer, 1..4294967295.
 * @returns Lower factor in square-root matrix units, with preserved upper entries, as a column.
 */
export function cholesky_factor(a: number[][], n: number): number[][] {
  return call((): number[][] =>
    column(engine().f64.choleskyFactor(dimension(n), range(a, n * n, "a"))),
  );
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
    column(engine().f64.choleskySolve(dimension(n), range(l, n * n, "l"), range(b, n, "b"))),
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
  return call((): number => engine().f64.choleskyLogdet(dimension(n), range(l, n * n, "l")));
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
    range(out, n * n, "out");
    return column(engine().f64.choleskyInverse(n, range(l, n * n, "l")));
  });
}

/**
 * Updates a lower factor for L L^T + v v^T and overwrites the vector.
 * @customfunction CHOLESKY_RANK1_UPDATE
 * @param l Lower factor in factor units, row by row; at least n*n entries, positive pivots.
 * @param n Dimensionless integer, 1..4294967295.
 * @param v Finite vector in factor units; at least n entries, row by row.
 * @returns One row: factor entries in factor units, then modified v entries in factor units.
 */
export function cholesky_rank1_update(l: number[][], n: number, v: number[][]): number[][] {
  return call((): number[][] => {
    const result = engine().f64.choleskyRank1Update(
      dimension(n),
      range(l, n * n, "l"),
      range(v, n, "v"),
    );
    return [[...result.factor, ...result.v]];
  });
}

/**
 * Computes the covariance scaled by twice the cost divided by m minus n.
 * @customfunction COVARIANCE
 * @param jac Jacobian in residual units per parameter unit; at least m*n row-major entries.
 * @param m Dimensionless residual count, integer n+1..4294967295.
 * @param n Dimensionless parameter count, integer 1..4294967295.
 * @param cost Half the squared residual norm, finite and nonnegative, in squared residual units.
 * @param cov Output-space range in parameter-product units; at least n*n entries, values ignored.
 * @param work Scratch-space range in caller units; at least n*n+n entries, values ignored.
 * @returns Covariance in parameter-product units, row by row as a column.
 */
export function covariance(
  jac: number[][],
  m: number,
  n: number,
  cost: number,
  cov: number[][],
  work: number[][],
): number[][] {
  return call((): number[][] => {
    dimension(m);
    dimension(n);
    range(cov, n * n, "cov");
    range(work, n * n + n, "work");
    return column(engine().f64.covariance(m, n, cost, range(jac, m * n, "jac")));
  });
}

/**
 * Computes the unscaled inverse normal matrix for known residual standard deviations.
 * @customfunction COVARIANCE_UNSCALED
 * @param jac Jacobian in residual units per parameter unit; at least m*n row-major entries.
 * @param m Dimensionless residual count, integer n..4294967295.
 * @param n Dimensionless parameter count, integer 1..4294967295.
 * @param cov Output-space range in inverse normal-matrix units; at least n*n entries, values ignored.
 * @param work Scratch-space range in caller units; at least n*n+n entries, values ignored.
 * @returns Unscaled covariance in inverse normal-matrix units, row by row as a column.
 */
export function covariance_unscaled(
  jac: number[][],
  m: number,
  n: number,
  cov: number[][],
  work: number[][],
): number[][] {
  return call((): number[][] => {
    dimension(m);
    dimension(n);
    range(cov, n * n, "cov");
    range(work, n * n + n, "work");
    return column(engine().f64.covarianceUnscaled(m, n, range(jac, m * n, "jac")));
  });
}

/**
 * Takes the square roots of covariance diagonal entries.
 * @customfunction STANDARD_ERRORS
 * @param cov Covariance in parameter-product units; at least n*n row-major entries, finite nonnegative diagonal.
 * @param n Dimensionless parameter count, integer 1..4294967295.
 * @param se Output-space range in parameter units; at least n entries, values ignored.
 * @returns Standard errors in parameter units, as a column.
 */
export function standard_errors(cov: number[][], n: number, se: number[][]): number[][] {
  return call((): number[][] => {
    dimension(n);
    range(se, n, "se");
    return column(engine().f64.standardErrors(n, range(cov, n * n, "cov")));
  });
}

/**
 * Normalizes covariance entries to correlations with unit diagonal.
 * @customfunction CORRELATION
 * @param cov Covariance in parameter-product units; at least n*n row-major entries, finite positive diagonal.
 * @param n Dimensionless parameter count, integer 1..4294967295.
 * @param corr Output-space range, dimensionless; at least n*n entries, values ignored.
 * @returns Dimensionless correlations, row by row as a column.
 */
export function correlation(cov: number[][], n: number, corr: number[][]): number[][] {
  return call((): number[][] => {
    dimension(n);
    range(corr, n * n, "corr");
    return column(engine().f64.correlation(n, range(cov, n * n, "cov")));
  });
}

function workspaceDimension(n: number): number {
  dimension(n === 0 ? 1 : n);
  return n;
}

function count(value: number | bigint): number | string {
  return typeof value === "bigint" ? value.toString() : value;
}

/**
 * Returns the workspace length for Levenberg-Marquardt.
 * @customfunction LM_WORK_LEN
 * @param m Dimensionless residual count, integer 0..4294967295.
 * @param n Dimensionless parameter count, integer 0..4294967295.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function lm_work_len(m: number, n: number): number | string {
  return call((): number | string =>
    count(engine().f64.lmWorkLen(workspaceDimension(m), workspaceDimension(n))),
  );
}

/**
 * Returns the workspace length for robust Levenberg-Marquardt.
 * @customfunction LM_ROBUST_WORK_LEN
 * @param m Dimensionless residual count, integer 0..4294967295.
 * @param n Dimensionless parameter count, integer 0..4294967295.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function lm_robust_work_len(m: number, n: number): number | string {
  return call((): number | string =>
    count(engine().f64.lmRobustWorkLen(workspaceDimension(m), workspaceDimension(n))),
  );
}

/**
 * Returns the workspace length for the Nelder-Mead simplex method.
 * @customfunction NELDER_MEAD_WORK_LEN
 * @param n Dimensionless parameter count, integer 0..4294967295; dimension arithmetic must fit usize.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function nelder_mead_work_len(n: number): number | string {
  return call((): number | string => count(engine().f64.nelderMeadWorkLen(workspaceDimension(n))));
}

/**
 * Returns the workspace length for Powell's direction-set method.
 * @customfunction POWELL_WORK_LEN
 * @param n Dimensionless parameter count, integer 0..4294967295; dimension arithmetic must fit usize.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function powell_work_len(n: number): number | string {
  return call((): number | string => count(engine().f64.powellWorkLen(workspaceDimension(n))));
}

/**
 * Returns the workspace length for BFGS with a gradient.
 * @customfunction BFGS_WORK_LEN
 * @param n Dimensionless parameter count, integer 0..4294967295; dimension arithmetic must fit usize.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function bfgs_work_len(n: number): number | string {
  return call((): number | string => count(engine().f64.bfgsWorkLen(workspaceDimension(n))));
}

/**
 * Returns the workspace length for BFGS with a difference gradient.
 * @customfunction BFGS_FD_WORK_LEN
 * @param n Dimensionless parameter count, integer 0..4294967295; dimension arithmetic must fit usize.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function bfgs_fd_work_len(n: number): number | string {
  return call((): number | string => count(engine().f64.bfgsFdWorkLen(workspaceDimension(n))));
}

/**
 * Returns the workspace length for limited-memory BFGS.
 * @customfunction LBFGS_WORK_LEN
 * @param n Dimensionless parameter count, integer 0..4294967295.
 * @param history Dimensionless count of kept step pairs, integer 0..4294967295.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function lbfgs_work_len(n: number, history: number): number | string {
  return call((): number | string =>
    count(engine().f64.lbfgsWorkLen(workspaceDimension(n), workspaceDimension(history))),
  );
}

const FIT_OPTIONS = {
  xtol_abs: 1e-13,
  xtol_rel: 1e-13,
  ftol_abs: 2 ** -52,
  ftol_rel: 2 ** -52,
  gtol: 0,
  max_iter: 2000,
  max_evals: 20000,
};

// The module checks the name at run time and answers with an error for an unknown one.
function name(curve: number | string): CurveName {
  return curve as CurveName;
}

function list(values: number[][]): number[] {
  return values.flat();
}

/**
 * Computes the value of a calibration curve at x.
 * @customfunction CURVE_VALUE
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param p Curve parameters in curve units; 4, 5 or 2 entries (see the curve).
 * @param x Concentration in the units the curve was fitted in.
 * @returns Signal in the signal units of the curve.
 */
export function curve_value(curve: number | string, p: number[][], x: number): number {
  return call((): number => engine().f64.curveValue(name(curve), list(p), x));
}

/**
 * Computes a calibration curve value and its derivatives with respect to the parameters.
 * @customfunction CURVE_GRADIENT
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param p Curve parameters in curve units; 4, 5 or 2 entries.
 * @param x Concentration in the units the curve was fitted in.
 * @returns One row: the signal, then its derivative for each parameter.
 */
export function curve_gradient(curve: number | string, p: number[][], x: number): number[][] {
  return call((): number[][] => {
    const result = engine().f64.curveGradient(name(curve), list(p), x);
    return [[result.value, ...result.gradient]];
  });
}

/**
 * Computes start values for a curve fit from the data.
 * @customfunction CURVE_START
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param x Concentrations, at least as many as parameters.
 * @param y Signals, one for each concentration.
 * @returns Start values for the parameters, as a column.
 */
export function curve_start(curve: number | string, x: number[][], y: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.curveStart(name(curve), list(x), list(y))));
}

/**
 * Returns the workspace length for a curve fit.
 * @customfunction CURVE_WORK_LEN
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param m Dimensionless number of data points, integer 0..4294967295.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function curve_work_len(curve: number | string, m: number): number | string {
  return call((): number | string =>
    count(engine().f64.curveWorkLen(name(curve), workspaceDimension(m))),
  );
}

/**
 * Fits a calibration curve to data from the start values of CURVE_START.
 * @customfunction CURVE_FIT
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param x Concentrations in the units of the curve.
 * @param y Signals, one for each concentration.
 * @param weights Positive weights, one for each concentration; use 1 for an unweighted fit.
 * @returns One row: half the weighted squared residual, iterations, evaluations, Jacobians, stop code, then the parameters.
 */
export function curve_fit(
  curve: number | string,
  x: number[][],
  y: number[][],
  weights: number[][],
): number[][] {
  return call((): number[][] => {
    const start = engine().f64.curveStart(name(curve), list(x), list(y));
    const fit = engine().f64.curveFit(
      name(curve),
      list(x),
      list(y),
      list(weights),
      FIT_OPTIONS,
      start,
    );
    return [[fit.value, fit.iterations, fit.evaluations, fit.jacobians, fit.stop, ...fit.x]];
  });
}

/**
 * Computes the covariance of the fitted curve parameters.
 * @customfunction CURVE_COVARIANCE
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param x Concentrations of the fit.
 * @param weights Weights of the fit.
 * @param cost Cost of the fit, the first entry of CURVE_FIT.
 * @param p Fitted parameters.
 * @returns Covariance in parameter-product units, row by row as a column.
 */
export function curve_covariance(
  curve: number | string,
  x: number[][],
  weights: number[][],
  cost: number,
  p: number[][],
): number[][] {
  return call((): number[][] =>
    column(engine().f64.curveCovariance(name(curve), list(x), list(weights), cost, list(p))),
  );
}

/**
 * Computes the curve value at x and its standard deviation from the parameter covariance.
 * @customfunction CURVE_VALUE_U
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param p Curve parameters in curve units.
 * @param cov Covariance of the parameters, row by row.
 * @param x Concentration in the units of the curve.
 * @returns One row: signal, then its standard deviation.
 */
export function curve_value_u(
  curve: number | string,
  p: number[][],
  cov: number[][],
  x: number,
): number[][] {
  return call((): number[][] => {
    const result = engine().f64.curveValueU(name(curve), list(p), list(cov), x);
    return [[result.value, result.sd]];
  });
}

/**
 * Computes the concentration that gives a signal y.
 * @customfunction CURVE_INVERSE
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param p Curve parameters in curve units.
 * @param y Signal strictly between the plateaus of the curve.
 * @returns Concentration in the units of the curve.
 */
export function curve_inverse(curve: number | string, p: number[][], y: number): number {
  return call((): number => engine().f64.curveInverse(name(curve), list(p), y));
}

/**
 * Computes the concentration for a signal y and its standard deviation.
 * @customfunction CURVE_INVERSE_U
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param p Curve parameters in curve units.
 * @param cov Covariance of the parameters, row by row.
 * @param y Signal strictly between the plateaus of the curve.
 * @param sigma_y Standard deviation of the signal, in signal units.
 * @returns One row: concentration, then its standard deviation.
 */
export function curve_inverse_u(
  curve: number | string,
  p: number[][],
  cov: number[][],
  y: number,
  sigma_y: number,
): number[][] {
  return call((): number[][] => {
    const result = engine().f64.curveInverseU(name(curve), list(p), list(cov), y, sigma_y);
    return [[result.value, result.sd]];
  });
}

/**
 * Computes the concentration at half the response of the curve.
 * @customfunction CURVE_HALF_RESPONSE
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param p Curve parameters in curve units.
 * @returns Concentration in the units of the curve.
 */
export function curve_half_response(curve: number | string, p: number[][]): number {
  return call((): number => engine().f64.curveHalfResponse(name(curve), list(p)));
}

/**
 * Computes the concentration at half the response and its standard deviation.
 * @customfunction CURVE_HALF_RESPONSE_U
 * @param curve Curve name "logistic4", "logistic5" or "michaelisMenten", or its number 0, 1 or 2.
 * @param p Curve parameters in curve units.
 * @param cov Covariance of the parameters, row by row.
 * @returns One row: concentration, then its standard deviation.
 */
export function curve_half_response_u(
  curve: number | string,
  p: number[][],
  cov: number[][],
): number[][] {
  return call((): number[][] => {
    const result = engine().f64.curveHalfResponseU(name(curve), list(p), list(cov));
    return [[result.value, result.sd]];
  });
}

function shape(a: number[][]): { m: number; n: number; flat: number[] } {
  const n = a[0]?.length ?? 0;
  return { m: a.length, n, flat: a.flat() };
}

/**
 * Finds the non-negative unknowns x that make A x closest to b in least squares.
 * @customfunction NNLS
 * @param a Matrix range in units of b per unit of x; m rows, n columns, 1..64 columns, all numbers.
 * @param b Measurements in caller units, one for each row of a.
 * @returns Unknowns x, all 0 or more, as a column.
 */
export function nnls(a: number[][], b: number[][]): number[][] {
  return call((): number[][] => {
    const { m, n, flat } = shape(a);
    return column(engine().f64.nnls(m, n, flat, list(b)).x);
  });
}

/**
 * Like NNLS, with a standard deviation for each measurement.
 * @customfunction NNLS_WEIGHTED
 * @param a Matrix range in units of b per unit of x; m rows, n columns.
 * @param b Measurements in caller units, one for each row of a.
 * @param sigma Standard deviations in the units of b, one for each row, above 0.
 * @returns Unknowns x, all 0 or more, as a column.
 */
export function nnls_weighted(a: number[][], b: number[][], sigma: number[][]): number[][] {
  return call((): number[][] => {
    const { m, n, flat } = shape(a);
    return column(engine().f64.nnlsWeighted(m, n, flat, list(b), list(sigma)).x);
  });
}

/**
 * Finds the unknowns x between a lower and an upper bound that make A x closest to b.
 * @customfunction BOUNDED_LEAST_SQUARES
 * @param a Matrix range in units of b per unit of x; m rows, n columns.
 * @param b Measurements in caller units, one for each row of a.
 * @param lower Lower bounds in the units of x, one for each column of a.
 * @param upper Upper bounds in the units of x, one for each column of a, not below the lower bounds.
 * @returns Unknowns x, each between its bounds, as a column.
 */
export function bounded_least_squares(
  a: number[][],
  b: number[][],
  lower: number[][],
  upper: number[][],
): number[][] {
  return call((): number[][] => {
    const { m, n, flat } = shape(a);
    return column(
      engine().f64.boundedLeastSquares(m, n, flat, list(b), list(lower), list(upper)).x,
    );
  });
}

/**
 * Computes the covariance of the free unknowns of an NNLS fit, for the fixed set of free unknowns.
 * @customfunction NNLS_COVARIANCE
 * @param a Matrix range of the fit; m rows, n columns.
 * @param x Fitted unknowns from NNLS, one for each column of a.
 * @param residual_norm Residual norm of the fit in the units of b, 0 or more.
 * @returns Covariance in the squared units of x, row by row as a column; rows of unknowns at 0 are 0.
 */
export function nnls_covariance(a: number[][], x: number[][], residual_norm: number): number[][] {
  return call((): number[][] => {
    const { m, n, flat } = shape(a);
    return column(engine().f64.nnlsCovariance(m, n, flat, list(x), residual_norm));
  });
}

/**
 * Finds the non-negative unknowns x with a fixed sum that make A x closest to b.
 * @customfunction NNLS_WITH_SUM_CONSTRAINT
 * @param a Matrix range in units of b per unit of x; m rows, n columns.
 * @param b Measurements in caller units, one for each row of a.
 * @param total Required sum of x in the units of x, 0 or more.
 * @returns Unknowns x, all 0 or more, as a column; the sum holds to about 1e-6 relative.
 */
export function nnls_with_sum_constraint(a: number[][], b: number[][], total: number): number[][] {
  return call((): number[][] => {
    const { m, n, flat } = shape(a);
    return column(engine().f64.nnlsWithSumConstraint(m, n, flat, list(b), total).x);
  });
}

/**
 * Returns the workspace length of the NNLS functions.
 * @customfunction NNLS_WORK_LEN
 * @param m Dimensionless number of rows, integer 0..4294967295.
 * @param n Dimensionless number of columns, integer 0..4294967295.
 * @returns Dimensionless entry count, m*n + 2*m + 4*n, or decimal digit text above 2^53.
 */
export function nnls_work_len(m: number, n: number): number | string {
  return call((): number | string =>
    count(engine().f64.nnlsWorkLen(workspaceDimension(m), workspaceDimension(n))),
  );
}

/**
 * Returns the workspace length of the fits with errors in x and y.
 * @customfunction ODR_WORK_LEN
 * @param n Dimensionless number of points, integer 0..4294967295.
 * @param p Dimensionless number of parameters, integer 0..4294967295.
 * @param m Dimensionless number of x values of a point, integer 0..4294967295.
 * @param q Dimensionless number of y values of a point, integer 0..4294967295.
 * @returns Dimensionless entry count, or decimal digit text above 2^53.
 */
export function odr_work_len(n: number, p: number, m: number, q: number): number | string {
  return call((): number | string =>
    count(
      engine().f64.odrWorkLen(
        workspaceDimension(n),
        workspaceDimension(p),
        workspaceDimension(m),
        workspaceDimension(q),
      ),
    ),
  );
}
