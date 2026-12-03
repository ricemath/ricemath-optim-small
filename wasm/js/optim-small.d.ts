// Hand-written declarations of optim-small.js.

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NON_FINITE_VALUE: 2;
  ITERATION_LIMIT: 3;
  NOT_POSITIVE_DEFINITE: 4;
  NULL_POINTER: 5;
  PANIC: 6;
  UNKNOWN_ERROR: 7;
  BAD_CALL: 100;
}>;

export class OptimSmallError extends Error {
  constructor(status: number, code: string, input: string, reason: string, values?: number[]);
  /** Full status: the C code, or 100 for a malformed call. */
  status: number;
  /** Name of the error kind. */
  code: string;
  /** Detail field: the name of the failed input, empty if none. */
  input: string;
  reason: string;
  /** Raw result list; the best point after an iteration limit. */
  values: number[];
}

export interface Options {
  xtol_abs: number;
  xtol_rel: number;
  ftol_abs: number;
  ftol_rel: number;
  gtol: number;
  max_iter: number;
  max_evals: number;
}

export type Loss = 'linear' | 'softL1' | 'huber' | 'cauchy' | 'arctan' | number;
export type Numbers = ArrayLike<number>;
/** A count above 2^53 is a bigint. */
export type Count = number | bigint;
/** Callback that fills `out` (the residuals or the Jacobian, row-major). */
export type Fill = (x: number[], out: Float64Array) => void;

export interface Scalar {
  readonly x: number;
  readonly value: number;
  readonly bracket: readonly [number, number];
  readonly iterations: number;
  readonly evaluations: number;
  readonly stop: number;
}
export interface Bracket {
  readonly a: number;
  readonly b: number;
  readonly c: number;
  readonly fa: number;
  readonly fb: number;
  readonly fc: number;
  readonly evaluations: number;
}
export interface Minimum {
  readonly value: number;
  readonly iterations: number;
  readonly evaluations: number;
  readonly jacobians: number;
  readonly stop: number;
  readonly x: readonly number[];
}
export interface Derivative {
  readonly derivative: number;
  readonly evaluations: number;
}
export interface Gradient {
  readonly evaluations: number;
  readonly gradient: readonly number[];
}
export interface HessianResult {
  readonly evaluations: number;
  readonly hessian: readonly number[];
}
export interface JacobianResult {
  readonly evaluations: number;
  readonly jacobian: readonly number[];
}
export interface Rank1 {
  readonly factor: readonly number[];
  readonly v: readonly number[];
}

export interface Functions {
  golden(f: (x: number) => number, a: number, b: number, options: Options): Scalar;
  brentMin(f: (x: number) => number, a: number, b: number, options: Options): Scalar;
  bracketMin(f: (x: number) => number, a: number, b: number, options: Options): Bracket;
  choleskyFactor(n: number, a: Numbers): readonly number[];
  choleskySolve(n: number, l: Numbers, b: Numbers): readonly number[];
  covariance(m: number, n: number, cost: number, jac: Numbers): readonly number[];
  gradientFd(f: (x: number[]) => number, x: Numbers): Gradient;
  jacobianFd(f: Fill, x: Numbers, r0: Numbers): JacobianResult;
  nelderMead(f: (x: number[]) => number, options: Options, x: Numbers): Minimum;
  powell(f: (x: number[]) => number, options: Options, x: Numbers): Minimum;
  levenbergMarquardt(residual: Fill, jacobian: Fill, m: number, options: Options, x: Numbers): Minimum;
  levenbergMarquardtFd(residual: Fill, m: number, options: Options, x: Numbers): Minimum;
  nelderMeadWorkLen(n: number): Count;
  powellWorkLen(n: number): Count;
  lmWorkLen(m: number, n: number): Count;
  gradientRichardson(f: (x: number[]) => number, x: Numbers): Gradient;
  derivativeRichardson(f: (x: number) => number, x: number): Derivative;
  hessianFd(f: (x: number[]) => number, x: Numbers): HessianResult;
  choleskyLogdet(n: number, l: Numbers): number;
  choleskyInverse(n: number, l: Numbers): readonly number[];
  choleskyRank1Update(n: number, l: Numbers, v: Numbers): Rank1;
  covarianceUnscaled(m: number, n: number, jac: Numbers): readonly number[];
  standardErrors(n: number, cov: Numbers): readonly number[];
  correlation(n: number, cov: Numbers): readonly number[];
  levenbergMarquardtWeighted(residual: Fill, jacobian: Fill, m: number, weights: Numbers, options: Options, x: Numbers): Minimum;
  lmRobustWorkLen(m: number, n: number): Count;
  levenbergMarquardtRobust(residual: Fill, jacobian: Fill, m: number, loss: Loss, fScale: number, options: Options, x: Numbers): Minimum;
  nelderMeadBounded(f: (x: number[]) => number, options: Options, x: Numbers, lower: Numbers, upper: Numbers): Minimum;
  powellBounded(f: (x: number[]) => number, options: Options, x: Numbers, lower: Numbers, upper: Numbers): Minimum;
}

export interface Precision extends Functions {
  /** Raw call by function name; `args` is the flat f64 list of docs/wasm.md. Throws status 100 for an unknown name. */
  call(name: string, args: number[], callbacks?: { kind: 'S' | 'V' | 'R'; fn: Function }[]): number[];
}

export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

export function load(source: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
