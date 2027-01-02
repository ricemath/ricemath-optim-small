# Excel XLL add-in

The native add-in supports 64-bit Excel for Windows and uses the double-precision C library.
See [the installation and function guide](../docs/excel-xll.md) for all registered functions.

The cell adapters include these functions:

| Worksheet name | Result |
| --- | --- |
| `OPTIMSMALL.CURVE_VALUE(curve,p,np,x)` | Signal at concentration x. |
| `OPTIMSMALL.CURVE_GRADIENT(curve,p,np,x)` | Signal, then the parameter gradient. |
| `OPTIMSMALL.CURVE_VALUE_U(curve,p,np,cov,x)` | Signal, standard deviation and propagation note. |
| `OPTIMSMALL.CURVE_START(curve,x,y,m,np)` | Starting parameters from m observations. |
| `OPTIMSMALL.NNLS_COVARIANCE(a,m,n,x,residual_norm)` | Row-major covariance, zero for fixed parameters. |
| `OPTIMSMALL.VERSION()` | C library version text. |

Curve codes are 0 for logistic4, 1 for logistic5 and 2 for Michaelis-Menten.
The curve parameter count must match the selected model. Inputs are copied; cells do not change.
The `_U` form follows the existing uncertain adapters and returns three cells including a text note.

Worksheet cells cannot contain C callback pointers. The callback-based optimizers, differentiators
and generic ODR fits therefore use the C API. The BFGS and L-BFGS workspace helpers serve only those
callback-based solvers. Individual exceptions are recorded in
[language coverage](../docs/language-coverage.md).

`tests/reference.c` replays generated NNLS and calibration data through exported UDFs, compares
adapter results with the C ABI, checks version text and exercises invalid inputs. `tests/harness.c`
checks registration signatures; `tests/docs.c` checks every registered function against the guide.
The XLL steps of the project gate build these tests with mingw-w64, run static analysis and run
this harness under Wine.

Batch calls pending: `rm_optimsmall_curve_inverse_batch`, `rm_optimsmall_curve_inverse_batch_f32`, `rm_optimsmall_curve_value_batch`, `rm_optimsmall_curve_value_batch_f32`: the other languages get the batch calls with a later task.
