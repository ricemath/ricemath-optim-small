import { OptimSmallError, STATUS } from "../../wasm/js/optim-small.js";
import type { Module } from "../../wasm/js/optim-small.js";

export const ExcelErrorCode = { num: "#NUM!", na: "#N/A", value: "#VALUE!" } as const;
export type ExcelErrorCode = (typeof ExcelErrorCode)[keyof typeof ExcelErrorCode];
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Module | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);

export function setEngine(value: Module): void {
  current = value;
}

export function engine(): Module {
  if (!current) throw new Error("Excel engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof OptimSmallError)) throw error;
    const kind = error.status & 255;
    const code =
      kind === STATUS.INVALID_INPUT || kind === STATUS.NON_FINITE_VALUE
        ? ExcelErrorCode.num
        : ExcelErrorCode.value;
    throw errorFactory(code, error.message);
  }
}

export function dimension(n: number): number {
  if (!Number.isInteger(n) || n < 1 || n > 0xffffffff) {
    throw new OptimSmallError(
      STATUS.INVALID_INPUT,
      "InvalidInput",
      "n",
      "must be an integer in 1..4294967295",
    );
  }
  return n;
}

export function column(values: readonly number[]): number[][] {
  return values.map((value: number): number[] => [value]);
}

export function range(values: number[][], minimum: number, input: string): number[] {
  const flat = values.flat();
  if (flat.length < minimum) {
    throw new OptimSmallError(STATUS.INVALID_INPUT, "InvalidInput", input, "range is too short");
  }
  return flat;
}
