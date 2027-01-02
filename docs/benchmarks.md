# Batch calls and where SIMD helps

This page says which functions have a batch call, and for each one if a SIMD kernel could help.
It states no speed: no speed was measured for this page, and a SIMD kernel is not written.

## The choice

A batch call takes one slice for each input and writes into a result slice of the caller. A loop
over a table in a slow language costs more than the formula, so the call runs the loop in the
library. The element `i` of the result has the bits of the plain function for row `i`. An element
with an invalid input is NaN, and the call returns the first such row with the error of the plain
function.

The library has two plain `f64` functions that a user calls for each row of a table:

| Function | Batch call | Reads a table of | Writes |
|---|---|---|---|
| `curve_value` | `curve_value_batch` | concentrations | responses |
| `curve_inverse` | `curve_inverse_batch` | responses | concentrations |

The other public functions have no batch call. The optimisers (`golden`, `brent_min`,
`bracket_min`, `nelder_mead`, `powell`, `bfgs`, `lbfgs`, `levenberg_marquardt`, `odr_fit`, `nnls`
and the fits of curves) run one search for one problem and call a function of the user. The
linear algebra (`cholesky_factor`, `cholesky_solve`, `covariance`) and the derivatives
(`gradient_fd`, `jacobian_fd`) work on whole arrays. `curve_gradient`, `curve_value_u`,
`curve_inverse_u`, `curve_half_response` and `curve_half_response_u` return more than one number
or take a covariance matrix, and a table of them is not what a user asks for.

The batch calls exist for Rust (`ricemath_optim_small::batch`), for C
(`rm_optimsmall_curve_value_batch`, `rm_optimsmall_curve_inverse_batch`) and for Python
(`curve_value_batch`, `curve_inverse_batch`, any buffer of doubles). In C the detail record names
the bad row in `index`.

## SIMD decision

A function is a SIMD candidate when its main work is a fixed sequence of add, subtract, multiply,
divide and square root, or a sum over an array. It is not a candidate when it calls `exp`, `log`,
`pow`, `sin` or `cos`.

| Function | SIMD candidate | Reason |
|---|---|---|
| `curve_value_batch` | no | Each curve uses `exp` and `ln` (the logistic curves and their stable forms `exp_m1`, `softplus`). The work is not a fixed sequence of the basic operations. |
| `curve_inverse_batch` | no | The inverse uses `ln` and `exp` of each row, and the five-parameter curve uses `exp_m1`. |

Decision: write no SIMD kernel. The scalar function is the definition, and a kernel would need a
version of `exp` and `ln` that gives the same bits. Write no kernel before a measurement shows
that the loop is the cost and that the bits stay the same.
