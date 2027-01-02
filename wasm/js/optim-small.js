// JavaScript wrapper of the optim-small WebAssembly module (ES module, Node 22 and browsers).
// The wrapper computes nothing: every number comes from the module.

/** Status codes: the C error kinds and the wire status of a malformed call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NON_FINITE_VALUE: 2,
  ITERATION_LIMIT: 3,
  NOT_POSITIVE_DEFINITE: 4,
  NULL_POINTER: 5,
  PANIC: 6,
  UNKNOWN_ERROR: 7,
  BAD_CALL: 100,
});

/** Error of a call: `status` is the full code, `code` the kind name, `input` the detail field. */
export class OptimSmallError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason @param {number[]} values raw result list @param {number} [index] failed row of a batch call */
  constructor(status, code, input, reason, values = [], index = undefined) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'OptimSmallError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.values = values;
    this.index = index;
  }
}

import { forms } from './optim-small-forms.js';

const OPTION_FIELDS = ['xtol_abs', 'xtol_rel', 'ftol_abs', 'ftol_rel', 'gtol', 'max_iter', 'max_evals'];
const LOSS = Object.freeze({ linear: 0, softL1: 1, huber: 2, cauchy: 3, arctan: 4 });
const CURVE = Object.freeze({ logistic4: 0, logistic5: 1, michaelisMenten: 2 });
const PREFIX = 'rm_optimsmall_wasm_';

/**
 * @typedef {'S' | 'V' | 'R' | 'G' | 'M'} CallbackKind
 * @typedef {{ kind: CallbackKind, fn: Function }} HostCallback
 * @typedef {{ callbacks: HostCallback[], thrown: { error: unknown } | null }} CallState
 */

// One row per function: member, function name, arguments as `name:kind`, result shape.
// Kinds: n number (default), S scalar callback, V vector objective callback, R callback that fills `out`,
// G callback that fills `out` with the gradient and returns the value,
// O options object, X list taking the rest, L list with a length prefix, K loss name or number,
// C curve name ('logistic4', 'logistic5', 'michaelisMenten') or number,
// M callback of a fit with errors in both axes: (x, beta, out) for the model, (x, beta, g, xd) for the derivatives,
// B list of booleans with a length prefix.
const TABLE = [
  ['golden', 'golden', 'f:S a b options:O', 'scalar'],
  ['brentMin', 'brent_min', 'f:S a b options:O', 'scalar'],
  ['bracketMin', 'bracket_min', 'f:S a b options:O', 'bracket'],
  ['choleskyFactor', 'cholesky_factor', 'n a:X', 'array'],
  ['choleskySolve', 'cholesky_solve', 'n l:L b:X', 'array'],
  ['covariance', 'covariance', 'm n cost jac:X', 'array'],
  ['gradientFd', 'gradient_fd', 'f:V x:X', 'gradient'],
  ['jacobianFd', 'jacobian_fd', 'f:R x:L r0:X', 'jacobian'],
  ['nelderMead', 'nelder_mead', 'f:V options:O x:X', 'minimum'],
  ['powell', 'powell', 'f:V options:O x:X', 'minimum'],
  ['levenbergMarquardt', 'levenberg_marquardt', 'residual:R jacobian:R m options:O x:X', 'minimum'],
  ['levenbergMarquardtFd', 'levenberg_marquardt_fd', 'residual:R m options:O x:X', 'minimum'],
  ['nelderMeadWorkLen', 'nelder_mead_work_len', 'n', 'count'],
  ['powellWorkLen', 'powell_work_len', 'n', 'count'],
  ['lmWorkLen', 'lm_work_len', 'm n', 'count'],
  ['gradientRichardson', 'gradient_richardson', 'f:V x:X', 'gradient'],
  ['derivativeRichardson', 'derivative_richardson', 'f:S x', 'derivative'],
  ['hessianFd', 'hessian_fd', 'f:V x:X', 'hessian'],
  ['choleskyLogdet', 'cholesky_logdet', 'n l:X', 'number'],
  ['choleskyInverse', 'cholesky_inverse', 'n l:X', 'array'],
  ['choleskyRank1Update', 'cholesky_rank1_update', 'n l:L v:X', 'rank1'],
  ['covarianceUnscaled', 'covariance_unscaled', 'm n jac:X', 'array'],
  ['standardErrors', 'standard_errors', 'n cov:X', 'array'],
  ['correlation', 'correlation', 'n cov:X', 'array'],
  ['levenbergMarquardtWeighted', 'levenberg_marquardt_weighted', 'residual:R jacobian:R m weights:L options:O x:X', 'minimum'],
  ['lmRobustWorkLen', 'lm_robust_work_len', 'm n', 'count'],
  ['levenbergMarquardtRobust', 'levenberg_marquardt_robust', 'residual:R jacobian:R m loss:K fScale options:O x:X', 'minimum'],
  ['nelderMeadBounded', 'nelder_mead_bounded', 'f:V options:O x:L lower:L upper:X', 'minimum'],
  ['powellBounded', 'powell_bounded', 'f:V options:O x:L lower:L upper:X', 'minimum'],
  ['curveValue', 'curve_value', 'curve:C p:L x', 'number'],
  ['curveGradient', 'curve_gradient', 'curve:C p:L x', 'withGradient'],
  ['curveStart', 'curve_start', 'curve:C x:L y:X', 'array'],
  ['curveWorkLen', 'curve_work_len', 'curve:C m', 'count'],
  ['curveFit', 'curve_fit', 'curve:C x:L y:L weights:L options:O p:X', 'minimum'],
  ['curveCovariance', 'curve_covariance', 'curve:C x:L weights:L cost p:X', 'array'],
  ['curveValueU', 'curve_value_u', 'curve:C p:L cov:L x', 'withSd'],
  ['curveInverse', 'curve_inverse', 'curve:C p:L y', 'number'],
  ['curveInverseU', 'curve_inverse_u', 'curve:C p:L cov:L y sigmaY', 'withSd'],
  ['curveHalfResponse', 'curve_half_response', 'curve:C p:X', 'number'],
  ['curveHalfResponseU', 'curve_half_response_u', 'curve:C p:L cov:X', 'withSd'],
  ['nnlsWorkLen', 'nnls_work_len', 'm n', 'count'],
  ['nnls', 'nnls', 'm n a:L b:X', 'nnls'],
  ['nnlsWeighted', 'nnls_weighted', 'm n a:L b:L sigma:X', 'nnls'],
  ['boundedLeastSquares', 'bounded_least_squares', 'm n a:L b:L lower:L upper:X', 'nnls'],
  ['nnlsCovariance', 'nnls_covariance', 'm n a:L x:L residualNorm', 'array'],
  ['nnlsWithSumConstraint', 'nnls_with_sum_constraint', 'm n a:L b:L total', 'nnls'],
  ['bfgs', 'bfgs', 'f:G options:O x:X', 'minimum'],
  ['bfgsFd', 'bfgs_fd', 'f:V options:O x:X', 'minimum'],
  ['lbfgs', 'lbfgs', 'f:G history options:O x:X', 'minimum'],
  ['bfgsWorkLen', 'bfgs_work_len', 'n', 'count'],
  ['bfgsFdWorkLen', 'bfgs_fd_work_len', 'n', 'count'],
  ['lbfgsWorkLen', 'lbfgs_work_len', 'n history', 'count'],
  ['odrFit', 'odr_fit', 'model:M deriv:M n m q x:L y:L sigmaX:L sigmaY:L options:O beta:X', 'odr'],
  ['odrFitCov', 'odr_fit_cov', 'model:M deriv:M n m q x:L y:L cov:L options:O beta:X', 'odr'],
  ['odrFitFd', 'odr_fit_fd', 'model:M n m q x:L y:L sigmaX:L sigmaY:L options:O beta:X', 'odr'],
  ['odrFitImplicit', 'odr_fit_implicit', 'model:M deriv:M n m q x:L y:L sigmaX:L sigmaY:L options:O beta:X', 'odr'],
  ['odrFixed', 'odr_fixed', 'model:M deriv:M n m q x:L y:L sigmaX:L sigmaY:L fixed:B lower:L upper:L options:O beta:X', 'odr'],
  ['odrWorkLen', 'odr_work_len', 'n p m q', 'count'],
  ['curveValueBatch', 'curve_value_batch', 'curve:C p:L x:X', 'array'],
  ['curveInverseBatch', 'curve_inverse_batch', 'curve:C p:L y:X', 'array'],
].map(([member, name, spec, result]) => ({
  member,
  name,
  result,
  params: spec.split(' ').map((t) => ({ name: t.split(':')[0], kind: t.split(':')[1] ?? 'n' })),
}));

/** Counts above 2^53 come as the bit pattern of a 64-bit integer, a value between 0 and 1.
 * @param {number} value
 * @returns {number | bigint}
 */
function count(value) {
  if (!(value > 0 && value < 1)) return value;
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}

/** @param {string} result @param {number[]} out @param {number[]} flat */
function decode(result, out, flat) {
  /** @param {number} from @param {number} [to] */
  const list = (from, to) => Object.freeze(out.slice(from, to));
  switch (result) {
    case 'scalar':
      return Object.freeze({ x: out[0], value: out[1], bracket: Object.freeze([out[2], out[3]]), iterations: out[4], evaluations: out[5], stop: out[6] });
    case 'bracket':
      return Object.freeze({ a: out[0], b: out[1], c: out[2], fa: out[3], fb: out[4], fc: out[5], evaluations: out[6] });
    case 'minimum':
      return Object.freeze({ value: out[0], iterations: out[1], evaluations: out[2], jacobians: out[3], stop: out[4], x: list(5) });
    case 'derivative': return Object.freeze({ derivative: out[0], evaluations: out[1] });
    case 'gradient':
    case 'hessian':
    case 'jacobian':
      return Object.freeze({ evaluations: out[0], [result]: list(1) });
    case 'rank1':
      return Object.freeze({ factor: list(0, flat[0] * flat[0]), v: list(flat[0] * flat[0]) });
    case 'count': return count(out[0]);
    case 'number': return out[0];
    case 'withSd': return Object.freeze({ value: out[0], sd: out[1] });
    case 'nnls':
      return Object.freeze({ residualNorm: out[0], iterations: out[1], freeCount: out[2], x: list(3, 3 + flat[1]), dual: list(3 + flat[1]) });
    case 'odr':
      return Object.freeze({
        s: out[0], scale: out[1], dof: out[2], iterations: out[3], evaluations: out[4], stop: out[5],
        beta: list(8, 8 + out[6]), delta: list(8 + out[6], 8 + out[6] + out[7]), cov: list(8 + out[6] + out[7]),
      });
    case 'withGradient': return Object.freeze({ value: out[0], gradient: list(1) });
    default:
      return list(0);
  }
}

/** File name of the module packaged next to this file (wasm/build-npm.sh copies it here). */
const WASM_FILE = 'optim-small.wasm';

/**
 * Reads the packaged module: from the file system under Node, with fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // Module names in variables: a browser bundle and the type check need no Node module.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = await import(fsName);
    const nodeUrl = await import(urlName);
    return /** @type {BufferSource} */ (await fs.readFile(nodeUrl.fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${String(response.status)}`);
  return response.arrayBuffer();
}

/**
 * Loads the module. With no argument, loads the .wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packaged();
  /** @type {CallState} */
  const state = { callbacks: [], thrown: null };
  const scratch = new Float64Array(1);
  const words = new Uint32Array(scratch.buffer);
  /** @type {WebAssembly.Memory} */
  let memory;
  const imports = {
    env: {
      // A frame address travels as the bit pattern of `x`; its low 32 bits are the address.
      /** @param {number} slot @param {number} x */
      rm_optimsmall_host_call(slot, x) {
        const callback = state.callbacks[slot];
        if (!callback || state.thrown) return NaN;
        try {
          if (callback.kind === 'S') return Number(callback.fn(x));
          scratch[0] = x;
          if (callback.kind === 'M') {
            // Frame of two inputs and two outputs: [la, lb, lo1, lo2, a.., b.., o1.., o2..].
            const sizes = Array.from(new Float64Array(memory.buffer, words[0], 4));
            const all = new Float64Array(memory.buffer, words[0] + 32, sizes[0] + sizes[1] + sizes[2] + sizes[3]);
            const a = Array.from(all.subarray(0, sizes[0]));
            const b = Array.from(all.subarray(sizes[0], sizes[0] + sizes[1]));
            const o1 = all.subarray(sizes[0] + sizes[1], sizes[0] + sizes[1] + sizes[2]);
            callback.fn(a, b, o1, all.subarray(sizes[0] + sizes[1] + sizes[2]));
            return 0;
          }
          const head = new Float64Array(memory.buffer, words[0], 2);
          const frame = new Float64Array(memory.buffer, words[0], 2 + head[0] + head[1]);
          const input = Array.from(frame.subarray(2, 2 + head[0]));
          if (callback.kind === 'V') return Number(callback.fn(input));
          if (callback.kind === 'G') return Number(callback.fn(input, frame.subarray(2 + head[0])));
          callback.fn(input, frame.subarray(2 + head[0]));
          return 0;
        } catch (error) {
          state.thrown = { error };
          return NaN;
        }
      },
    },
  };
  const module = source instanceof WebAssembly.Module
    ? source
    : await WebAssembly.compile(/** @type {BufferSource} */ (source));
  const instance = await WebAssembly.instantiate(module, imports);
  const exports = instance.exports;
  memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @returns {(...args: number[]) => number} */
  const api = (name) => /** @type {(...args: number[]) => number} */ (exports[PREFIX + name]);
  /** @param {number} ptr @param {number} max @returns {string} */
  const text = (ptr, max) => {
    if (ptr === 0) return '';
    const bytes = new Uint8Array(memory.buffer, ptr, Math.min(max, memory.buffer.byteLength - ptr));
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const functionNames = Object.freeze(Array.from({ length: api('function_count')() }, (_, i) => text(api('function_name')(i), 256)));
  const version = text(api('version')(), 64);
  /** @param {string} reason */
  const fail = (reason) => new OptimSmallError(STATUS.BAD_CALL, text(api('status_name')(STATUS.BAD_CALL), 64), '', reason);

  /**
   * @param {string} entry
   * @param {string} name
   * @param {number[]} args
   * @param {HostCallback[]} [callbacks]
   * @returns {number[]}
   */
  function run(entry, name, args, callbacks = []) {
    const id = functionNames.indexOf(name);
    if (id < 0) throw fail(`unknown function ${name}`);
    if (!Array.isArray(args) || !args.every((v) => typeof v === 'number')) throw fail('arguments must be an array of numbers');
    const ptr = api('args')(args.length);
    if (ptr !== 0) new Float64Array(memory.buffer, ptr, args.length).set(args);
    state.callbacks = callbacks;
    // The host callback assigns `thrown` during the export call. The assertion keeps that type.
    state.thrown = /** @type {CallState['thrown']} */ (null);
    let status;
    try {
      status = api(entry)(id);
    } finally {
      state.callbacks = [];
    }
    if (state.thrown) throw state.thrown.error;
    const length = api('result_len')();
    const values = length === 0 ? [] : Array.from(new Float64Array(memory.buffer, api('result_ptr')(), length));
    if (status === 0) return values;
    const base = api('error_ptr')();
    const view = new DataView(memory.buffer, base, 32);
    const index = (view.getUint32(4, true) & 4) === 0 ? undefined : Number(view.getBigUint64(24, true));
    throw new OptimSmallError(status, text(api('status_name')(status & 255), 64), text(base + 48, 32), text(base + 80, 128), values, index);
  }

  /**
   * @param {{ name: string, kind: string }} spec
   * @param {any} value
   * @param {number[]} flat
   * @param {HostCallback[]} callbacks
   * @returns {void}
   */
  function encode({ name, kind }, value, flat, callbacks) {
    if (kind === 'S' || kind === 'V' || kind === 'R' || kind === 'G' || kind === 'M') {
      if (typeof value !== 'function') throw fail(`${name} must be a function`);
      callbacks.push({ kind, fn: value });
      flat.push(callbacks.length - 1);
    } else if (kind === 'O') {
      for (const field of OPTION_FIELDS) {
        if (typeof value?.[field] !== 'number') throw fail(`${name}.${field} must be a number`);
        flat.push(value[field]);
      }
    } else if (kind === 'B') {
      if (value === null || typeof value !== 'object' || typeof value.length !== 'number') throw fail(`${name} must be a list`);
      flat.push(value.length);
      for (const item of Array.from(value)) flat.push(item ? 1 : 0);
    } else if (kind === 'X' || kind === 'L') {
      if (value === null || typeof value !== 'object' || typeof value.length !== 'number') throw fail(`${name} must be a list`);
      if (kind === 'L') flat.push(value.length);
      for (const item of Array.from(value)) flat.push(item);
    } else if (kind === 'C') {
      if (typeof value === 'string' && !Object.hasOwn(CURVE, value)) throw fail(`${name} is not a curve name`);
      flat.push(typeof value === 'string' ? CURVE[/** @type {keyof typeof CURVE} */ (value)] : value);
    } else if (kind === 'K') {
      flat.push(typeof value === 'string' && value in LOSS ? LOSS[/** @type {keyof typeof LOSS} */ (value)] : value);
    } else {
      flat.push(value);
    }
  }

  /** @param {string} entry */
  const precision = (entry) => {
    /** @type {Record<string, (...args: any[]) => any>} */
    const object = {
      /**
       * @param {string} name
       * @param {number[]} args
       * @param {HostCallback[]} [callbacks]
       * @returns {number[]}
       */
      call: (name, args, callbacks) => run(entry, name, args, callbacks),
    };
    for (const { member, name, params, result } of TABLE) {
      /** @param {...any} given */
      object[member] = (...given) => {
        if (given.length !== params.length) throw fail(`${member} takes ${params.length} arguments`);
        /** @type {number[]} */
        const flat = [];
        /** @type {HostCallback[]} */
        const callbacks = [];
        params.forEach((param, i) => encode(param, given[i], flat, callbacks));
        return decode(result, run(entry, name, flat, callbacks), flat);
      };
    }
    return Object.freeze(object);
  };

  const single = precision('call_f32');
  const plain = precision('call');
  // Rounds each real number to single precision. Whole numbers pass: counts stay exact and the module rounds them too.
  /** @param {any} v @returns {any} */
  const round = (v) => {
    if (typeof v === 'number') return Number.isInteger(v) ? v : Math.fround(v);
    if (Array.isArray(v) || ArrayBuffer.isView(v)) return Array.from(/** @type {ArrayLike<any>} */ (v), round);
    if (v !== null && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, round(x)]));
    return v;
  };
  /**
   * Turns the `bigint` or `{ num, den }` at the given positions into numbers. The bound is 2^53, as in the C library.
   * @param {any[]} args @param {number[]} at @returns {any[]}
   */
  const exact = (args, at) => args.map((v, i) => {
    if (!at.includes(i)) return v;
    /** @param {string} why */
    const refuse = (why) => new OptimSmallError(STATUS.INVALID_INPUT, 'INVALID_INPUT', `argument ${i + 1}`, why);
    /** @param {unknown} b */
    const whole = (b) => {
      if (typeof b !== 'bigint') throw refuse('must be a bigint or { num, den } with bigint parts');
      if (b < -(2n ** 63n) || b >= 2n ** 63n) throw refuse('is not in the range of a 64-bit integer');
      if (b > 2n ** 53n || b < -(2n ** 53n)) throw refuse('is above 2^53 and has no exact double');
      return Number(b);
    };
    if (typeof v === 'bigint') return whole(v);
    if (v === null || typeof v !== 'object') throw refuse('must be a bigint or { num, den } with bigint parts');
    const num = whole(v.num);
    const den = whole(v.den);
    if (den === 0) throw refuse('has a denominator of 0');
    return num / den;
  });
  const helpers = { round, exact };
  return { version, exports, functionNames, f64: Object.freeze({ ...plain, ...forms(plain, single, helpers) }), f32: single };
}
