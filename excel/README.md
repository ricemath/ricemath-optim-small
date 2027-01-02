# Excel (Office.js)

The add-in exposes worksheet custom functions in the `OPTIMSMALL` namespace, using double
precision through the WebAssembly wrapper. See [the Excel guide](../docs/excel.md) for installation,
function arguments and examples. The metadata in `generated/functions.json` is generated from the
TypeScript JSDoc with `node excel/tools/addin.mjs functions-json`.

## C API coverage

[The language coverage table](../docs/language-coverage.md) records the exact C function names
and the technical reasons for exceptions.

Cells cannot hold callbacks. General minimizers, finite differences and user-defined ODR models
therefore use the JavaScript API rather than worksheet functions. This includes `bfgs_fd`,
`bracket_min`, `brent_min`, `derivative_richardson`, `golden`, `gradient_fd`, `gradient_richardson`,
`hessian_fd`, `jacobian_fd`, `lbfgs`, `levenberg_marquardt`, `levenberg_marquardt_fd`,
`levenberg_marquardt_robust`, `levenberg_marquardt_weighted`, `nelder_mead`, `nelder_mead_bounded`,
`odr_fit_cov`, `odr_fit_fd`, `odr_fixed` and `powell_bounded`.

`odr_fit_model` is offered by model-specific names: `OPTIMSMALL.ODR_LINE`,
`OPTIMSMALL.ODR_POLYNOMIAL`, `OPTIMSMALL.ODR_EXPONENTIAL`, `OPTIMSMALL.ODR_POWER` and
`OPTIMSMALL.ODR_CIRCLE`. Existing tests in `tests/odr.test.ts` replay the York, exponential and
circle data from `../tests/data/odr.tsv` and check polynomial and power-law fits.

`options_default` returns a native options record. Worksheet functions accept scalar values and
rectangular ranges, with no options-object input. Their fitting options are selected internally;
there is no cell representation of the native options object to return or pass to another fit.

## Checks

`tests/coverage.test.ts` checks these exceptions against the C signatures and the worksheet names.
The other `tests/*.test.ts` files replay native results and reference data, check registration and
validate the add-in. The Excel steps of `../tools/gate.sh` run them over the built wasm module,
along with TypeScript, ESLint, Prettier, generated metadata and manifest checks.

Batch calls pending: `rm_optimsmall_curve_inverse_batch`, `rm_optimsmall_curve_inverse_batch_f32`, `rm_optimsmall_curve_value_batch`, `rm_optimsmall_curve_value_batch_f32`: the other languages get the batch calls with a later task.
