# Batch calls and SIMD

The selected table calls are `curve_value` and `curve_inverse`. Each maps one
concentration or response to one number with shared calibration parameters. Calling
`batch::curve_value_batch` or `batch::curve_inverse_batch` moves the row loop into
Rust. Both also accept `f32` through the existing generic scalar definitions.

| Function | Batch choice and reason | SIMD candidate and reason |
| --- | --- | --- |
| `curve_value` | Selected: evaluate a fitted calibration curve for a table of concentrations. | No: the logistic models use log and exp; Michaelis-Menten also uses exp to recover km from its logarithmic parameter. |
| `curve_inverse` | Selected: convert a table of measured responses to concentrations. | No: the inverse uses exp and, for logistic models, log, log1p and expm1. |

The solvers and finite differences invoke caller callbacks, perform iterative
searches, or consume whole arrays. Cholesky and covariance operations consume whole
matrices. Fit, start and covariance functions consume complete data sets. Work-length
functions return integer sizes. These are outside the selected scalar table calls.
The uncertainty forms return paired results and are outside this plain-value selection.
`curve_half_response` depends only on the shared fitted parameters, so it is called
once per fit rather than once per table row.

Batch output has exactly the input length. Each successful row has the scalar result's
bits: the implementation calls the scalar function directly, with no fused
multiply-add or reordered sum. Every invalid row receives NaN; later rows are still
evaluated. Rust returns the first zero-based index with its scalar error. A length
error has no row index and leaves output unchanged. Empty slices succeed without
validating the shared parameters. The C calls use the same names with the
`rm_optimsmall_` prefix (and `_f32` for single precision); error detail carries the
first row index. Python accepts buffers of doubles for the input and writable output.

Cholesky inner products, covariance accumulation and array sums may be SIMD
candidates because their inner work uses arithmetic and square roots. Their sum
order must remain unchanged to preserve bits. This task adds no SIMD kernel.
No timings were measured in this run, so this page makes no speed claim.
