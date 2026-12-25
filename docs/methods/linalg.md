# Method: linalg

Matrices are row-major `n` by `n`. `L` is lower triangular with a positive diagonal; A = L L^T.

## cholesky_factor

Starting equation: A = L L^T. Equating entry (i, j) for i >= j gives a_ij = sum over k < j of l_ik l_jk + l_ij l_jj for i > j, and a_jj = sum over k < j of l_jk^2 + l_jj^2. Solving for the new entry:
l_jj = sqrt(a_jj - sum l_jk^2), l_ij = (a_ij - sum l_ik l_jk) / l_jj.
The code does this column by column, in place in the lower triangle. A pivot value that is not greater than 0 (or is NaN) returns `NotPositiveDefinite` with the column. The upper triangle is not read. `n` must be at least 1 and the slice at least n n long.

## cholesky_solve

Solves A x = b with A = L L^T. Put y = L^T x, so L y = b: forward substitution y_i = (b_i - sum over k < i of l_ik y_k) / l_ii. Then L^T x = y: back substitution x_i = (y_i - sum over k > i of l_ki x_k) / l_ii. `b` is overwritten by x.

## cholesky_logdet

det A = det L det L^T = (product of l_ii)^2, so ln det A = 2 sum ln l_ii. The code sums ln l_ii (through `libm`) and doubles it. The diagonal must be positive.

## cholesky_inverse

Column j of A^-1 is x with A x = e_j. The code writes e_j into row j of `out`, calls the `cholesky_solve` steps on it, then swaps the entries across the diagonal so that row j and column j agree as the matrix A^-1.

## cholesky_rank1_update

Replaces L by the factor of L L^T + v v^T with a recurrence that uses `hypot`; `v` is used as work memory. Not yet derived in this section; the function is in the gap list.
