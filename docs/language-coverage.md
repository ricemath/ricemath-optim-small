# Language coverage

Each language folder should offer the same functions as the C header. A function that a language
does not offer, and that is not yet written, is in `tools/language_gaps/LANGUAGE.txt`, one sorted
function name per line. A function that a language cannot offer, or that has another name there,
has a row in the table below with the reason.
The check `tools/check_language_functions.py` compares the header with each language.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

| language | function | reason |
| --- | --- | --- |
| ada | lm_robust_work_len | the name is Generic_Lm.Robust_Work_Len |
| ada | nelder_mead_work_len | the name is Generic_Nelder_Mead.Work_Len |
| ada | options_default | the name is Generic_Types.Default_Options |
| ada | powell_work_len | the name is Generic_Powell.Work_Len |
| excel | bfgs_fd | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | bracket_min | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | brent_min | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | derivative_richardson | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | golden | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | gradient_fd | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | gradient_richardson | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | hessian_fd | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | jacobian_fd | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | lbfgs | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | levenberg_marquardt | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | levenberg_marquardt_fd | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | levenberg_marquardt_robust | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | levenberg_marquardt_weighted | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | nelder_mead | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | nelder_mead_bounded | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | odr_fit_cov | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | odr_fit_fd | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | odr_fit_model | the name is OPTIMSMALL.ODR_LINE, OPTIMSMALL.ODR_POLYNOMIAL, OPTIMSMALL.ODR_EXPONENTIAL, OPTIMSMALL.ODR_POWER or OPTIMSMALL.ODR_CIRCLE, selected by model instead of a numeric model argument. |
| excel | odr_fixed | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel | options_default | Returns a native options record; a cell holds scalar values or rectangular ranges, not an options object. Worksheet fits select their options internally and accept no options-record argument. |
| excel | powell_bounded | Requires a caller-supplied callback; a cell cannot hold a callable model, objective or derivative. |
| excel-xll | bfgs | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | bfgs_fd | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | bfgs_fd_work_len | Workspace for a callback-only solver; worksheet cells cannot supply its C callback. Use the C API, as documented in docs/excel-xll.md. |
| excel-xll | bfgs_work_len | Workspace for a callback-only solver; worksheet cells cannot supply its C callback. Use the C API, as documented in docs/excel-xll.md. |
| excel-xll | bracket_min | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | brent_min | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | derivative_richardson | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | golden | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | gradient_fd | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | gradient_richardson | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | hessian_fd | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | jacobian_fd | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | lbfgs | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | lbfgs_work_len | Workspace for a callback-only solver; worksheet cells cannot supply its C callback. Use the C API, as documented in docs/excel-xll.md. |
| excel-xll | levenberg_marquardt | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | levenberg_marquardt_fd | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | levenberg_marquardt_robust | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | levenberg_marquardt_weighted | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | nelder_mead | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | nelder_mead_bounded | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | odr_fit | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | odr_fit_cov | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | odr_fit_fd | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | odr_fit_implicit | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | odr_fixed | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| excel-xll | powell_bounded | Requires a caller-supplied C callback for the objective, residuals or model; worksheet cells cannot carry function pointers. Use the C API. |
| matlab | odr_fit | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fit_cov | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fit_fd | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fit_implicit | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| matlab | odr_fixed | The model callback returns a vector and takes two arguments; the MEX gateway adapts only scalar and vector callbacks. Use odr_fit_model for fixed models. |
| ada | *_ratio | The number forms of this language come with their own task. |
| ada | *_i64 | The number forms of this language come with their own task. |
| cobol | *_ratio | The number forms of this language come with their own task. |
| cobol | *_i64 | The number forms of this language come with their own task. |
| csharp | *_ratio | The number forms of this language come with their own task. |
| csharp | *_i64 | The number forms of this language come with their own task. |
| excel | *_ratio | The number forms of this language come with their own task. |
| excel | *_i64 | The number forms of this language come with their own task. |
| excel-xll | *_ratio | The number forms of this language come with their own task. |
| excel-xll | *_i64 | The number forms of this language come with their own task. |
| fortran | *_ratio | The number forms of this language come with their own task. |
| fortran | *_i64 | The number forms of this language come with their own task. |
| go | *_ratio | The number forms of this language come with their own task. |
| go | *_i64 | The number forms of this language come with their own task. |
| java | *_ratio | The number forms of this language come with their own task. |
| java | *_i64 | The number forms of this language come with their own task. |
| matlab | *_ratio | The number forms of this language come with their own task. |
| matlab | *_i64 | The number forms of this language come with their own task. |
| perl | *_ratio | The number forms of this language come with their own task. |
| perl | *_i64 | The number forms of this language come with their own task. |
| r | *_ratio | The number forms of this language come with their own task. |
| r | *_i64 | The number forms of this language come with their own task. |
| wasm | *_ratio | The number forms of this language come with their own task. |
| wasm | *_i64 | The number forms of this language come with their own task. |
