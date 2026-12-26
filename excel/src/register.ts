import { load } from "../../wasm/js/optim-small.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as odr from "./odr.ts";
declare const Office: { onReady(callback: () => Promise<void>): Promise<void> };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  CHOLESKY_FACTOR: functions.cholesky_factor,
  CHOLESKY_SOLVE: functions.cholesky_solve,
  CHOLESKY_LOGDET: functions.cholesky_logdet,
  CHOLESKY_INVERSE: functions.cholesky_inverse,
  CHOLESKY_RANK1_UPDATE: functions.cholesky_rank1_update,
  COVARIANCE: functions.covariance,
  COVARIANCE_UNSCALED: functions.covariance_unscaled,
  STANDARD_ERRORS: functions.standard_errors,
  CORRELATION: functions.correlation,
  LM_WORK_LEN: functions.lm_work_len,
  LM_ROBUST_WORK_LEN: functions.lm_robust_work_len,
  NELDER_MEAD_WORK_LEN: functions.nelder_mead_work_len,
  POWELL_WORK_LEN: functions.powell_work_len,
  BFGS_WORK_LEN: functions.bfgs_work_len,
  BFGS_FD_WORK_LEN: functions.bfgs_fd_work_len,
  LBFGS_WORK_LEN: functions.lbfgs_work_len,
  CURVE_VALUE: functions.curve_value,
  CURVE_GRADIENT: functions.curve_gradient,
  CURVE_START: functions.curve_start,
  CURVE_WORK_LEN: functions.curve_work_len,
  CURVE_FIT: functions.curve_fit,
  CURVE_COVARIANCE: functions.curve_covariance,
  CURVE_VALUE_U: functions.curve_value_u,
  CURVE_INVERSE: functions.curve_inverse,
  CURVE_INVERSE_U: functions.curve_inverse_u,
  CURVE_HALF_RESPONSE: functions.curve_half_response,
  CURVE_HALF_RESPONSE_U: functions.curve_half_response_u,
  NNLS: functions.nnls,
  NNLS_WEIGHTED: functions.nnls_weighted,
  BOUNDED_LEAST_SQUARES: functions.bounded_least_squares,
  NNLS_COVARIANCE: functions.nnls_covariance,
  NNLS_WITH_SUM_CONSTRAINT: functions.nnls_with_sum_constraint,
  NNLS_WORK_LEN: functions.nnls_work_len,
  ODR_WORK_LEN: functions.odr_work_len,
  ODR_LINE: odr.odr_line,
  ODR_POLYNOMIAL: odr.odr_polynomial,
  ODR_EXPONENTIAL: odr.odr_exponential,
  ODR_POWER: odr.odr_power,
  ODR_CIRCLE: odr.odr_circle,
};
void Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_optim_small_wasm.wasm", import.meta.url));
  if (!response.ok)
    throw new Error("Cannot load optimization module: " + response.status.toString());
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
