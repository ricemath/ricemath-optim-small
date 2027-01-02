// Hand-written declarations of optim-small.js.
import type { Forms } from './optim-small-forms.js';
export type { Exact, Forms } from './optim-small-forms.js';

export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NON_FINITE_VALUE: 2; ITERATION_LIMIT: 3; NOT_POSITIVE_DEFINITE: 4; NULL_POINTER: 5; PANIC: 6; UNKNOWN_ERROR: 7; BAD_CALL: 100 }>;

export class OptimSmallError extends Error {
  constructor(status: number, code: string, input: string, reason: string, values?: number[], index?: number);
  status: number; // the C code, or 100 for a malformed call
  code: string; // name of the error kind
  input: string; // detail field: the failed input, empty if none
  reason: string;
  values: number[]; // raw result list
  index: number | undefined; // failed row of a batch call, else undefined
}

export interface Options { xtol_abs: number; xtol_rel: number; ftol_abs: number; ftol_rel: number; gtol: number; max_iter: number; max_evals: number }

export type Loss = 'linear' | 'softL1' | 'huber' | 'cauchy' | 'arctan' | number;
export type Numbers = ArrayLike<number>;
export type Count = number | bigint; // above 2^53 a bigint
export type Fill = (x: number[], out: Float64Array) => void;

export interface Scalar { readonly x: number; readonly value: number; readonly bracket: readonly [number, number]; readonly iterations: number; readonly evaluations: number; readonly stop: number }
export interface Bracket { readonly a: number; readonly b: number; readonly c: number; readonly fa: number; readonly fb: number; readonly fc: number; readonly evaluations: number }
export interface Minimum { readonly value: number; readonly iterations: number; readonly evaluations: number; readonly jacobians: number; readonly stop: number; readonly x: readonly number[] }
export interface Derivative { readonly derivative: number; readonly evaluations: number }
export interface Gradient { readonly evaluations: number; readonly gradient: readonly number[] }
export interface HessianResult { readonly evaluations: number; readonly hessian: readonly number[] }
export interface JacobianResult { readonly evaluations: number; readonly jacobian: readonly number[] }
export type CurveName = 'logistic4' | 'logistic5' | 'michaelisMenten' | number;
export interface ValueGradient { readonly value: number; readonly gradient: readonly number[] }
/** Result of the NNLS functions: residual norm in the units of b, outer passes, unknowns not at a bound, x, and the dual w = A'(b - A x). */
export interface NnlsResult {
  readonly residualNorm: number;
  readonly iterations: number;
  readonly freeCount: number;
  readonly x: readonly number[];
  readonly dual: readonly number[];
}
/** Model of a fit with errors in x and y: writes the q values into `out`. Derivatives: writes `df/dbeta` (q by p) into `g` and `df/dx` (q by m) into `xd`. */
export type OdrModel = (x: number[], beta: number[], out: Float64Array) => void;
export type OdrDeriv = (x: number[], beta: number[], g: Float64Array, xd: Float64Array) => void;
export interface OdrResult {
  readonly s: number; readonly scale: number; readonly dof: number; readonly iterations: number; readonly evaluations: number; readonly stop: number;
  readonly beta: readonly number[]; readonly delta: readonly number[]; readonly cov: readonly number[];
}
export interface ValueSd { readonly value: number; readonly sd: number }
export interface Rank1{ readonly factor: readonly number[]; readonly v: readonly number[] }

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
  bfgs(f: (x: number[], g: Float64Array) => number, options: Options, x: Numbers): Minimum;
  bfgsFd(f: (x: number[]) => number, options: Options, x: Numbers): Minimum;
  lbfgs(f: (x: number[], g: Float64Array) => number, history: number, options: Options, x: Numbers): Minimum;
  bfgsWorkLen(n: number): Count;
  bfgsFdWorkLen(n: number): Count;
  lbfgsWorkLen(n: number, history: number): Count;
  odrFit(model: OdrModel, deriv: OdrDeriv, n: number, m: number, q: number, x: Numbers, y: Numbers, sigmaX: Numbers, sigmaY: Numbers, options: Options, beta: Numbers): OdrResult;
  odrFitCov(model: OdrModel, deriv: OdrDeriv, n: number, m: number, q: number, x: Numbers, y: Numbers, cov: Numbers, options: Options, beta: Numbers): OdrResult;
  odrFitFd(model: OdrModel, n: number, m: number, q: number, x: Numbers, y: Numbers, sigmaX: Numbers, sigmaY: Numbers, options: Options, beta: Numbers): OdrResult;
  odrFitImplicit(model: OdrModel, deriv: OdrDeriv, n: number, m: number, q: number, x: Numbers, y: Numbers, sigmaX: Numbers, sigmaY: Numbers, options: Options, beta: Numbers): OdrResult;
  odrFixed(model: OdrModel, deriv: OdrDeriv, n: number, m: number, q: number, x: Numbers, y: Numbers, sigmaX: Numbers, sigmaY: Numbers, fixed: ArrayLike<boolean>, lower: Numbers, upper: Numbers, options: Options, beta: Numbers): OdrResult;
  odrWorkLen(n: number, p: number, m: number, q: number): Count;
  curveValueBatch(curve: CurveName, p: Numbers, x: Numbers): readonly number[];
  curveInverseBatch(curve: CurveName, p: Numbers, y: Numbers): readonly number[];
  powellBounded(f: (x: number[]) => number, options: Options, x: Numbers, lower: Numbers, upper: Numbers): Minimum;
  curveValue(curve: CurveName, p: Numbers, x: number): number;
  curveGradient(curve: CurveName, p: Numbers, x: number): ValueGradient;
  curveStart(curve: CurveName, x: Numbers, y: Numbers): readonly number[];
  curveWorkLen(curve: CurveName, m: number): Count;
  curveFit(curve: CurveName, x: Numbers, y: Numbers, weights: Numbers, options: Options, p: Numbers): Minimum;
  curveCovariance(curve: CurveName, x: Numbers, weights: Numbers, cost: number, p: Numbers): readonly number[];
  curveValueU(curve: CurveName, p: Numbers, cov: Numbers, x: number): ValueSd;
  curveInverse(curve: CurveName, p: Numbers, y: number): number;
  curveInverseU(curve: CurveName, p: Numbers, cov: Numbers, y: number, sigmaY: number): ValueSd;
  curveHalfResponse(curve: CurveName, p: Numbers): number;
  curveHalfResponseU(curve: CurveName, p: Numbers, cov: Numbers): ValueSd;
  nnlsWorkLen(m: number, n: number): Count;
  nnls(m: number, n: number, a: Numbers, b: Numbers): NnlsResult;
  nnlsWeighted(m: number, n: number, a: Numbers, b: Numbers, sigma: Numbers): NnlsResult;
  boundedLeastSquares(m: number, n: number, a: Numbers, b: Numbers, lower: Numbers, upper: Numbers): NnlsResult;
  nnlsCovariance(m: number, n: number, a: Numbers, x: Numbers, residualNorm: number): readonly number[];
  nnlsWithSumConstraint(m: number, n: number, a: Numbers, b: Numbers, total: number): NnlsResult;
}

export interface Precision extends Functions {
  /** Raw call by function name; `args` is the flat f64 list of docs/wasm.md. Throws status 100 for an unknown name. */
  call(name: string, args: number[], callbacks?: { kind: 'S' | 'V' | 'R'; fn: Function }[]): number[];
}

export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision & Forms;
  readonly f32: Precision;
}

/** With no argument, loads the optim-small.wasm file packaged next to optim-small.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
