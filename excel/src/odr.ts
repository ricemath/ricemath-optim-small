import { OptimSmallError, STATUS } from "../../wasm/js/optim-small.js";
import type { Options } from "../../wasm/js/optim-small.js";
import { call, column, engine } from "./engine.ts";

type Model = (x: number[], b: number[], out: Float64Array) => void;
type Deriv = (x: number[], b: number[], g: Float64Array, xd: Float64Array) => void;

const options: Options = {
  xtol_abs: 1e-14,
  xtol_rel: 1e-14,
  ftol_abs: 0,
  ftol_rel: 1e-15,
  gtol: 0,
  max_iter: 10000,
  max_evals: 100000,
};

function invalid(input: string, reason: string): OptimSmallError {
  return new OptimSmallError(STATUS.INVALID_INPUT, "InvalidInput", input, reason);
}

function exact(values: number[][], count: number, input: string): number[] {
  const flat = values.flat();
  if (flat.length !== count) throw invalid(input, `must have ${String(count)} numbers`);
  return flat;
}

/** The x range, n numbers, and the three ranges of the same size as it. */
function columns(
  x: number[][],
  y: number[][],
  sx: number[][],
  sy: number[][],
): { n: number; x: number[]; y: number[]; sx: number[]; sy: number[] } {
  const xs = x.flat();
  const n = xs.length;
  if (n < 1) throw invalid("x", "range is too short");
  return {
    n,
    x: xs,
    y: exact(y, n, "y"),
    sx: exact(sx, n, "sigma_x"),
    sy: exact(sy, n, "sigma_y"),
  };
}

/** Result as a column: the parameters, their standard errors, S, and the degrees of freedom. */
function table(r: {
  beta: readonly number[];
  cov: readonly number[];
  s: number;
  dof: number;
}): number[][] {
  const p = r.beta.length;
  const errors = r.beta.map((_: number, k: number): number => Math.sqrt(r.cov[k * p + k] ?? NaN));
  return column([...r.beta, ...errors, r.s, r.dof]);
}

function fit(
  d: { n: number; x: number[]; y: number[]; sx: number[]; sy: number[] },
  model: Model,
  deriv: Deriv,
  start: number[],
): number[][] {
  return table(engine().f64.odrFit(model, deriv, d.n, 1, 1, d.x, d.y, d.sx, d.sy, options, start));
}

/** Intercept and slope of the least-squares line of y on x: the start of a fit. */
function leastSquaresLine(x: number[], y: number[]): [number, number] {
  const n = x.length;
  const mx = x.reduce((a: number, v: number): number => a + v, 0) / n;
  const my = y.reduce((a: number, v: number): number => a + v, 0) / n;
  let sxx = 0;
  let sxy = 0;
  for (const [i, v] of x.entries()) {
    sxx += (v - mx) * (v - mx);
    sxy += (v - mx) * ((y[i] ?? NaN) - my);
  }
  if (!(sxx > 0)) throw invalid("x", "needs two different values");
  return [my - (sxy / sxx) * mx, sxy / sxx];
}

/**
 * Fits a straight line y = b0 + b1 x when both x and y have errors.
 * @customfunction ODR_LINE
 * @param x Measured x values in caller units, one for each point.
 * @param y Measured y values in caller units, one for each point.
 * @param sigma_x Standard deviations of x in the units of x, 0 or more, one for each point.
 * @param sigma_y Standard deviations of y in the units of y, 0 or more, one for each point.
 * @returns A column: b0 in y units, b1 in y per x, their two standard errors, S, and the degrees of freedom.
 */
export function odr_line(
  x: number[][],
  y: number[][],
  sigma_x: number[][],
  sigma_y: number[][],
): number[][] {
  return call((): number[][] => {
    const d = columns(x, y, sigma_x, sigma_y);
    const line: Model = (v, b, out): void => {
      out[0] = (b[0] ?? NaN) + (b[1] ?? NaN) * (v[0] ?? NaN);
    };
    const slope: Deriv = (v, b, g, xd): void => {
      g[0] = 1;
      g[1] = v[0] ?? NaN;
      xd[0] = b[1] ?? NaN;
    };
    return fit(d, line, slope, leastSquaresLine(d.x, d.y));
  });
}

/**
 * Fits a polynomial y = b0 + b1 x + ... + bk x^k, with k from 1 to 5, when both x and y have errors.
 * @customfunction ODR_POLYNOMIAL
 * @param degree Dimensionless whole number k, 1..5.
 * @param x Measured x values in caller units, one for each point.
 * @param y Measured y values in caller units, one for each point.
 * @param sigma_x Standard deviations of x in the units of x, 0 or more, one for each point.
 * @param sigma_y Standard deviations of y in the units of y, 0 or more, one for each point.
 * @returns A column: the k+1 coefficients in y per x^j, their standard errors, S, and the degrees of freedom.
 */
export function odr_polynomial(
  degree: number,
  x: number[][],
  y: number[][],
  sigma_x: number[][],
  sigma_y: number[][],
): number[][] {
  return call((): number[][] => {
    if (!Number.isInteger(degree) || degree < 1 || degree > 5)
      throw invalid("degree", "must be an integer in 1..5");
    const d = columns(x, y, sigma_x, sigma_y);
    const poly: Model = (v, b, out): void => {
      let sum = 0;
      for (let k = degree; k >= 0; k--) sum = sum * (v[0] ?? NaN) + (b[k] ?? NaN);
      out[0] = sum;
    };
    const slopes: Deriv = (v, b, g, xd): void => {
      const t = v[0] ?? NaN;
      let slope = 0;
      for (let k = degree; k >= 1; k--) slope = slope * t + k * (b[k] ?? NaN);
      for (let k = 0; k <= degree; k++) g[k] = t ** k;
      xd[0] = slope;
    };
    const start = new Array<number>(degree + 1).fill(0);
    const [b0, b1] = leastSquaresLine(d.x, d.y);
    start[0] = b0;
    start[1] = b1;
    return fit(d, poly, slopes, start);
  });
}

/** The start of a log-linear fit: ln y = ln a + b g(x). */
function logStart(d: { x: number[]; y: number[] }, power: boolean): number[] {
  if (!d.y.every((v: number): boolean => v > 0)) throw invalid("y", "must be above 0");
  if (power && !d.x.every((v: number): boolean => v > 0)) throw invalid("x", "must be above 0");
  const [a, b] = leastSquaresLine(
    power ? d.x.map((v: number): number => Math.log(v)) : d.x,
    d.y.map((v: number): number => Math.log(v)),
  );
  return [Math.exp(a), b];
}

/**
 * Fits an exponential y = a exp(b x) when both x and y have errors; all y must be above 0.
 * @customfunction ODR_EXPONENTIAL
 * @param x Measured x values in caller units, one for each point.
 * @param y Measured y values in caller units, above 0, one for each point.
 * @param sigma_x Standard deviations of x in the units of x, 0 or more, one for each point.
 * @param sigma_y Standard deviations of y in the units of y, 0 or more, one for each point.
 * @returns A column: a in y units, b in 1 per x, their two standard errors, S, and the degrees of freedom.
 */
export function odr_exponential(
  x: number[][],
  y: number[][],
  sigma_x: number[][],
  sigma_y: number[][],
): number[][] {
  return call((): number[][] => {
    const d = columns(x, y, sigma_x, sigma_y);
    const start = logStart(d, false);
    const model: Model = (v, b, out): void => {
      out[0] = (b[0] ?? NaN) * Math.exp((b[1] ?? NaN) * (v[0] ?? NaN));
    };
    const deriv: Deriv = (v, b, g, xd): void => {
      const t = v[0] ?? NaN;
      const e = Math.exp((b[1] ?? NaN) * t);
      g[0] = e;
      g[1] = (b[0] ?? NaN) * t * e;
      xd[0] = (b[0] ?? NaN) * (b[1] ?? NaN) * e;
    };
    return fit(d, model, deriv, start);
  });
}

/**
 * Fits a power law y = a x^b when both x and y have errors; all x and y must be above 0.
 * @customfunction ODR_POWER
 * @param x Measured x values in caller units, above 0, one for each point.
 * @param y Measured y values in caller units, above 0, one for each point.
 * @param sigma_x Standard deviations of x in the units of x, 0 or more, one for each point.
 * @param sigma_y Standard deviations of y in the units of y, 0 or more, one for each point.
 * @returns A column: a, b (dimensionless), their two standard errors, S, and the degrees of freedom.
 */
export function odr_power(
  x: number[][],
  y: number[][],
  sigma_x: number[][],
  sigma_y: number[][],
): number[][] {
  return call((): number[][] => {
    const d = columns(x, y, sigma_x, sigma_y);
    const start = logStart(d, true);
    const model: Model = (v, b, out): void => {
      out[0] = (b[0] ?? NaN) * (v[0] ?? NaN) ** (b[1] ?? NaN);
    };
    const deriv: Deriv = (v, b, g, xd): void => {
      const t = v[0] ?? NaN;
      const e = t ** (b[1] ?? NaN);
      g[0] = e;
      g[1] = (b[0] ?? NaN) * e * Math.log(t);
      xd[0] = (b[0] ?? NaN) * (b[1] ?? NaN) * (e / t);
    };
    return fit(d, model, deriv, start);
  });
}

/**
 * Fits a circle to points that have errors in both coordinates.
 * @customfunction ODR_CIRCLE
 * @param points Measured points in caller units: n rows, two columns (first and second coordinate), n at least 3.
 * @param sigma Standard deviations of the coordinates in the same units, 0 or more, same shape as points.
 * @returns A column: centre in the first coordinate, centre in the second, radius, their three standard errors, S, and the degrees of freedom.
 */
export function odr_circle(points: number[][], sigma: number[][]): number[][] {
  return call((): number[][] => {
    const x = points.flat();
    const n = x.length / 2;
    if (!Number.isInteger(n) || n < 3)
      throw invalid("points", "needs n rows of two numbers, n at least 3");
    const sx = exact(sigma, x.length, "sigma");
    const cx = x.filter((_: number, i: number): boolean => i % 2 === 0);
    const cy = x.filter((_: number, i: number): boolean => i % 2 === 1);
    const mean = (v: number[]): number => v.reduce((a: number, b: number): number => a + b, 0) / n;
    const [ox, oy] = [mean(cx), mean(cy)];
    const radius = mean(
      cx.map((v: number, i: number): number => Math.hypot(v - ox, (cy[i] ?? NaN) - oy)),
    );
    const model: Model = (v, b, out): void => {
      out[0] =
        ((v[0] ?? NaN) - (b[0] ?? NaN)) ** 2 +
        ((v[1] ?? NaN) - (b[1] ?? NaN)) ** 2 -
        (b[2] ?? NaN) ** 2;
    };
    const deriv: Deriv = (v, b, g, xd): void => {
      const u = (v[0] ?? NaN) - (b[0] ?? NaN);
      const w = (v[1] ?? NaN) - (b[1] ?? NaN);
      g[0] = -2 * u;
      g[1] = -2 * w;
      g[2] = -2 * (b[2] ?? NaN);
      xd[0] = 2 * u;
      xd[1] = 2 * w;
    };
    return table(
      engine().f64.odrFitImplicit(model, deriv, n, 2, 1, x, [], sx, [], options, [ox, oy, radius]),
    );
  });
}
